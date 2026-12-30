/* SPDX-License-Identifier: Apache-2.0
 * Nirmal Android payload shell: NativeActivity platform glue ONLY.
 *
 * Unlike the priority-B sample (mobile/android/sample/, PR #495),
 * whose app logic was a C mirror (hello_core.h), this shell holds
 * no app logic: lifecycle, event queue, touch acceptance, sensor
 * and display validation are all decided by libnirmal_mobile.so,
 * machine code compiled from mobile/mobile.nirmal by
 * compiler/cross/nirmal_frontend.py + aarch64_codegen.py
 * (NIR-CODE-04). This file only forwards Android callbacks into
 * the nirmal_mobile_* exports, renders the payload's reported
 * state (colour + bars from the event count), and logs every
 * transition with tag "NirmalPayload" for logcat proof:
 *   adb logcat -s NirmalPayload
 *
 * Interim C glue under the owner 100%-Nirmal direction: the
 * payload is already Nirmal-compiled; replacing this shell needs
 * external-symbol (libandroid/liblog) support in the AArch64
 * backend, which is a later NIR-CODE-04 slice. No Java/Kotlin.
 */
#include <android/input.h>
#include <android/log.h>
#include <android/looper.h>
#include <android/native_activity.h>
#include <android/native_window.h>
#include <stddef.h>
#include <stdint.h>

/* Exports of libnirmal_mobile.so, compiled from mobile.nirmal.
 * Names are the MOBILE_EXPORTS map in nirmal_frontend.py; bool
 * results are i32 0/1. */
int nirmal_mobile_queue_capacity(void);
int nirmal_mobile_event_count(void);
int nirmal_mobile_dropped_count(void);
int nirmal_mobile_lifecycle_state(void);
int nirmal_mobile_reset(void);
int nirmal_mobile_push_event(int kind, int a, int b);
int nirmal_mobile_peek(int field);
int nirmal_mobile_pop_head(void);
int nirmal_mobile_lifecycle_to(int next);
int nirmal_mobile_touch(int phase, int x, int y);
int nirmal_mobile_sensor_valid(int kind, int x, int y, int z);
int nirmal_mobile_push_sensor(int kind, int x, int y, int z);
int nirmal_mobile_screen_valid(int w, int h, int dpi);
int nirmal_mobile_dp(int px, int dpi);
int nirmal_mobile_bounds_valid(int x, int y, int w, int h,
                               int dw, int dh);

#define LOGI(...) \
    __android_log_print(ANDROID_LOG_INFO, "NirmalPayload", __VA_ARGS__)

typedef struct {
    ANativeWindow *window;
    AInputQueue *input;
} NirPayloadShell;

static NirPayloadShell g_shell;

/* Presentation only: colour/bars are a rendering of the payload's
 * event count, not app state. */
static void nir_payload_draw(void) {
    ANativeWindow_Buffer buffer;
    int events;
    int bars;
    uint32_t color;
    int x;
    int y;
    if (g_shell.window == NULL) return;
    if (ANativeWindow_lock(g_shell.window, &buffer, NULL) != 0) {
        LOGI("window lock failed");
        return;
    }
    events = nirmal_mobile_event_count();
    bars = events % 17;
    color = 0xff000000u | ((uint32_t)(events * 37 % 200 + 40) << 16) |
            ((uint32_t)(events * 91 % 200 + 40) << 8) |
            (uint32_t)(events * 53 % 200 + 40);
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
    LOGI("drew events=%d state=%d dropped=%d %dx%d", events,
         nirmal_mobile_lifecycle_state(), nirmal_mobile_dropped_count(),
         buffer.width, buffer.height);
}

static void nir_payload_lifecycle(int next, const char *name) {
    int applied = nirmal_mobile_lifecycle_to(next);
    LOGI("lifecycle %s applied=%d state=%d events=%d", name, applied,
         nirmal_mobile_lifecycle_state(), nirmal_mobile_event_count());
}

static void on_start(ANativeActivity *activity) {
    (void)activity;
    nir_payload_lifecycle(1, "started");
}

static void on_resume(ANativeActivity *activity) {
    (void)activity;
    nir_payload_lifecycle(2, "resumed");
    nir_payload_draw();
}

static void on_pause(ANativeActivity *activity) {
    (void)activity;
    nir_payload_lifecycle(3, "paused");
}

static void on_stop(ANativeActivity *activity) {
    (void)activity;
    nir_payload_lifecycle(4, "stopped");
}

static void on_destroy(ANativeActivity *activity) {
    (void)activity;
    nir_payload_lifecycle(5, "destroyed");
}

static void on_window_created(ANativeActivity *activity,
                              ANativeWindow *window) {
    int w;
    int h;
    (void)activity;
    g_shell.window = window;
    ANativeWindow_setBuffersGeometry(window, 0, 0,
                                     WINDOW_FORMAT_RGBA_8888);
    w = ANativeWindow_getWidth(window);
    h = ANativeWindow_getHeight(window);
    /* The payload validates the display geometry; density is not
     * guessed here, so screen_valid/dp stay exercised by the
     * acceptance tests until the shell reads real density. */
    LOGI("window created %dx%d bounds_valid=%d", w, h,
         nirmal_mobile_bounds_valid(0, 0, w, h, w, h));
    nir_payload_draw();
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
        if (AInputEvent_getType(event) == AINPUT_EVENT_TYPE_MOTION) {
            int32_t action = AMotionEvent_getAction(event) &
                             AMOTION_EVENT_ACTION_MASK;
            int phase = (action == AMOTION_EVENT_ACTION_DOWN) ? 2 :
                        (action == AMOTION_EVENT_ACTION_MOVE) ? 3 :
                        (action == AMOTION_EVENT_ACTION_UP) ? 4 : 0;
            if (phase != 0) {
                int x = (int)AMotionEvent_getX(event, 0);
                int y = (int)AMotionEvent_getY(event, 0);
                int accepted = nirmal_mobile_touch(phase, x, y);
                LOGI("touch phase=%d x=%d y=%d accepted=%d events=%d "
                     "dropped=%d",
                     phase, x, y, accepted,
                     nirmal_mobile_event_count(),
                     nirmal_mobile_dropped_count());
                handled = accepted;
                if (phase == 2) nir_payload_draw();
            }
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
    LOGI("onCreate sdk=%d reset=%d capacity=%d state=%d events=%d",
         activity->sdkVersion, nirmal_mobile_reset(),
         nirmal_mobile_queue_capacity(),
         nirmal_mobile_lifecycle_state(),
         nirmal_mobile_event_count());
}
