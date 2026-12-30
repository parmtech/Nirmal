/* SPDX-License-Identifier: Apache-2.0
 * Nirmal Android sample: real NativeActivity app (no Java/Kotlin).
 *
 * Built with the Android NDK clang for aarch64-linux-android26 and
 * the real NDK headers (<android/native_activity.h> etc.), which
 * also re-verifies the callback-table layout that
 * mobile/android/native_activity.c wrote from the public contract
 * without headers. The app logic is hello_core.h (tap counter,
 * same numeric contract as mobile/examples/hello_mobile.nirmal);
 * this file is only the platform shell: lifecycle callbacks,
 * software rendering into the ANativeWindow buffer, and touch
 * input through AInputQueue + ALooper. Every state change is
 * logged with tag "NirmalHello" so a device run can be proven
 * from logcat alone:
 *   adb logcat -s NirmalHello
 *
 * Interim C harness: owner direction is a 100% Nirmal repo
 * including Android. When the AArch64 backend (NIR-CODE-04) lands,
 * the Nirmal-compiled object replaces this shell's logic; the
 * manifest/packaging/signing path proven here stays.
 */
#include <android/input.h>
#include <android/log.h>
#include <android/looper.h>
#include <android/native_activity.h>
#include <android/native_window.h>
#include <stddef.h>
#include <stdint.h>

#include "hello_core.h"

#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, "NirmalHello", __VA_ARGS__)

typedef struct {
    NirHello app;
    ANativeWindow *window;
    AInputQueue *input;
} NirHelloShell;

static NirHelloShell g_shell;

/* Fill the window with the tap-count colour and draw one white bar
 * segment per tap (0..16 cycle) along the bottom edge, so the
 * visible state can be checked against the logcat tap count. */
static void nir_hello_draw(void) {
    ANativeWindow_Buffer buffer;
    uint32_t color;
    int bars;
    int x;
    int y;
    if (g_shell.window == NULL) return;
    if (ANativeWindow_lock(g_shell.window, &buffer, NULL) != 0) {
        LOGI("window lock failed");
        return;
    }
    color = nir_hello_color_rgba(g_shell.app.taps);
    bars = nir_hello_bars(g_shell.app.taps);
    for (y = 0; y < buffer.height; y++) {
        uint32_t *row = (uint32_t *)((char *)buffer.bits +
                                     (size_t)y * (size_t)buffer.stride * 4u);
        int in_bar_band = (y >= buffer.height - buffer.height / 16);
        for (x = 0; x < buffer.width; x++) {
            int segment = (buffer.width > 0) ? (x * 17) / buffer.width : 0;
            row[x] = (in_bar_band && segment < bars) ? 0xffffffffu : color;
        }
    }
    ANativeWindow_unlockAndPost(g_shell.window);
    LOGI("drew taps=%d bars=%d %dx%d", g_shell.app.taps, bars,
         buffer.width, buffer.height);
}

static void nir_hello_to(int next, const char *name) {
    int applied = nir_hello_lifecycle_to(&g_shell.app, next);
    LOGI("lifecycle %s applied=%d state=%d taps=%d", name, applied,
         g_shell.app.lifecycle, g_shell.app.taps);
}

static void on_start(ANativeActivity *activity) {
    (void)activity;
    nir_hello_to(NIR_HELLO_STARTED, "started");
}

static void on_resume(ANativeActivity *activity) {
    (void)activity;
    nir_hello_to(NIR_HELLO_RESUMED, "resumed");
    nir_hello_draw();
}

static void on_pause(ANativeActivity *activity) {
    (void)activity;
    nir_hello_to(NIR_HELLO_PAUSED, "paused");
}

static void on_stop(ANativeActivity *activity) {
    (void)activity;
    nir_hello_to(NIR_HELLO_STOPPED, "stopped");
}

static void on_destroy(ANativeActivity *activity) {
    (void)activity;
    nir_hello_to(NIR_HELLO_DESTROYED, "destroyed");
}

static void on_window_created(ANativeActivity *activity,
                              ANativeWindow *window) {
    (void)activity;
    g_shell.window = window;
    ANativeWindow_setBuffersGeometry(window, 0, 0,
                                     WINDOW_FORMAT_RGBA_8888);
    LOGI("window created %dx%d", ANativeWindow_getWidth(window),
         ANativeWindow_getHeight(window));
    nir_hello_draw();
}

static void on_window_destroyed(ANativeActivity *activity,
                                ANativeWindow *window) {
    (void)activity;
    (void)window;
    g_shell.window = NULL;
    LOGI("window destroyed");
}

static int on_input_ready(int fd, int events, void *data) {
    AInputEvent *event = NULL;
    (void)fd;
    (void)events;
    (void)data;
    while (AInputQueue_getEvent(g_shell.input, &event) >= 0) {
        int handled = 0;
        if (AInputQueue_preDispatchEvent(g_shell.input, event)) {
            continue;
        }
        if (AInputEvent_getType(event) == AINPUT_EVENT_TYPE_MOTION &&
            (AMotionEvent_getAction(event) & AMOTION_EVENT_ACTION_MASK) ==
                AMOTION_EVENT_ACTION_DOWN) {
            int taps = nir_hello_tap(&g_shell.app);
            LOGI("tap down x=%.0f y=%.0f taps=%d rejected=%d",
                 (double)AMotionEvent_getX(event, 0),
                 (double)AMotionEvent_getY(event, 0), taps,
                 g_shell.app.rejected_taps);
            handled = 1;
            nir_hello_draw();
        }
        AInputQueue_finishEvent(g_shell.input, event, handled);
    }
    return 1; /* keep the looper callback registered */
}

static void on_input_created(ANativeActivity *activity,
                             AInputQueue *queue) {
    (void)activity;
    g_shell.input = queue;
    AInputQueue_attachLooper(
        queue, ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS),
        ALOOPER_POLL_CALLBACK, on_input_ready, NULL);
    LOGI("input queue created");
}

static void on_input_destroyed(ANativeActivity *activity,
                               AInputQueue *queue) {
    (void)activity;
    AInputQueue_detachLooper(queue);
    g_shell.input = NULL;
    LOGI("input queue destroyed");
}

void ANativeActivity_onCreate(ANativeActivity *activity,
                              void *saved_state,
                              size_t saved_state_size) {
    (void)saved_state;
    (void)saved_state_size;
    nir_hello_init(&g_shell.app);
    g_shell.window = NULL;
    g_shell.input = NULL;
    activity->callbacks->onStart = on_start;
    activity->callbacks->onResume = on_resume;
    activity->callbacks->onPause = on_pause;
    activity->callbacks->onStop = on_stop;
    activity->callbacks->onDestroy = on_destroy;
    activity->callbacks->onNativeWindowCreated = on_window_created;
    activity->callbacks->onNativeWindowDestroyed = on_window_destroyed;
    activity->callbacks->onInputQueueCreated = on_input_created;
    activity->callbacks->onInputQueueDestroyed = on_input_destroyed;
    LOGI("onCreate sdk=%d state=%d", activity->sdkVersion,
         g_shell.app.lifecycle);
}
