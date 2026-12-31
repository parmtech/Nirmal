/* SPDX-License-Identifier: Apache-2.0
 * Nirmal Android payload shell: NativeActivity platform glue ONLY.
 *
 * Unlike the priority-B sample (mobile/android/sample/, PR #495),
 * whose app logic was a C mirror (hello_core.h), this shell holds
 * no app logic: lifecycle, event queue, touch/key acceptance,
 * sensor/display/frame validation, redraw, Back-to-finish and
 * cleanup are all decided by libnirmal_mobile.so, machine code
 * compiled from the real mobile sources (mobile.nirmal +
 * hello.nirmal + shell.nirmal) by
 * compiler/cross/frontend_aarch64.nirmal + payload_driver.nirmal
 * (NIR-CODE-04). This file only forwards Android callbacks into
 * the nirmal_mobile, nirmal_hello and nirmal_shell exports
 * (start/pause/stop/destroy/redraw callbacks adapt
 * the relocated nirmal_mobile_callback_table entries), renders
 * the payload's reported tap state, and logs every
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
 * Names are the export map in payload_driver.nirmal; bool
 * results are i32 0/1. */
int nirmal_mobile_queue_capacity(void);
int nirmal_mobile_event_count(void);
int nirmal_mobile_dropped_count(void);
int nirmal_mobile_lifecycle_state(void);
int nirmal_mobile_reset(void);
int nirmal_mobile_push_event(int kind, int a, int b, int c);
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
int nirmal_hello_taps(void);
int nirmal_hello_rejected_taps(void);
int nirmal_hello_color_rgba(int taps);
int nirmal_hello_bars(int taps);
int nirmal_shell_on_create(void);
int nirmal_shell_lifecycle_to(int next);
int nirmal_shell_window_created(int w, int h);
int nirmal_shell_window_destroyed(void);
int nirmal_shell_input_created(void);
int nirmal_shell_input_destroyed(void);
int nirmal_shell_frame_valid(int format, int bits, int w, int h,
                             int stride);
int nirmal_shell_frame_posted(void);
int nirmal_shell_motion(int phase, int x, int y);
int nirmal_shell_key(int code, int action);
int nirmal_shell_cleanup_count(void);
/* Relocated by the loader (R_AARCH64_RELATIVE): slot order is
 * ANativeActivityCallbacks; see CALLBACK_TABLE in the frontend. */
typedef int (*NirCallback)(int);
extern NirCallback const nirmal_mobile_callback_table[];

#define LOGI(...) \
    __android_log_print(ANDROID_LOG_INFO, "NirmalPayload", __VA_ARGS__)

typedef struct {
    ANativeActivity *activity;
    ANativeWindow *window;
    AInputQueue *input;
} NirPayloadShell;

static NirPayloadShell g_shell;

/* Presentation only: colour/bars are a rendering of the payload's
 * event count, not app state. */
static void nir_payload_draw(void) {
    ANativeWindow_Buffer buffer;
    int taps;
    int bars;
    uint32_t color;
    int x;
    int y;
    if (g_shell.window == NULL) return;
    if (ANativeWindow_lock(g_shell.window, &buffer, NULL) != 0) {
        LOGI("window lock failed");
        return;
    }
    if (!nirmal_shell_frame_valid(buffer.format,
                                  buffer.bits != NULL,
                                  buffer.width, buffer.height,
                                  buffer.stride)) {
        LOGI("frame rejected format=%d %dx%d stride=%d",
             buffer.format, buffer.width, buffer.height,
             buffer.stride);
        ANativeWindow_unlockAndPost(g_shell.window);
        return;
    }
    taps = nirmal_hello_taps();
    bars = nirmal_hello_bars(taps);
    color = (uint32_t)nirmal_hello_color_rgba(taps);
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
    nirmal_shell_frame_posted();
    LOGI("drew taps=%d bars=%d events=%d state=%d dropped=%d %dx%d",
         taps, bars, nirmal_mobile_event_count(),
         nirmal_mobile_lifecycle_state(), nirmal_mobile_dropped_count(),
         buffer.width, buffer.height);
}

static void nir_payload_lifecycle(int next, const char *name) {
    int applied = nirmal_shell_lifecycle_to(next);
    LOGI("lifecycle %s applied=%d state=%d events=%d", name, applied,
         nirmal_mobile_lifecycle_state(), nirmal_mobile_event_count());
}

/* Android owns pointers. The payload currently takes an unused i32
 * and returns i32, so never install those entries as Android callbacks. */
static void on_start(ANativeActivity *a) { (void)a; nirmal_mobile_callback_table[0](0); }
static void on_pause(ANativeActivity *a) { (void)a; nirmal_mobile_callback_table[3](0); }
static void on_stop(ANativeActivity *a) { (void)a; nirmal_mobile_callback_table[4](0); }
static void on_destroy(ANativeActivity *a) {
    (void)a;
    nirmal_mobile_callback_table[5](0);
    g_shell = (NirPayloadShell){0};
}
static void on_redraw(ANativeActivity *a, ANativeWindow *window) {
    if (a == g_shell.activity && window == g_shell.window) {
        nirmal_mobile_callback_table[9](0);
        nir_payload_draw();
    }
}

static void on_resume(ANativeActivity *activity) {
    (void)activity;
    nir_payload_lifecycle(2, "resumed");
    nir_payload_draw();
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
    LOGI("window created %dx%d bounds_valid=%d shell=%d", w, h,
         nirmal_mobile_bounds_valid(0, 0, w, h, w, h),
         nirmal_shell_window_created(w, h));
    nir_payload_draw();
}

static void on_window_destroyed(ANativeActivity *activity,
                                ANativeWindow *window) {
    (void)activity;
    (void)window;
    g_shell.window = NULL;
    LOGI("window destroyed shell=%d cleanup=%d",
         nirmal_shell_window_destroyed(),
         nirmal_shell_cleanup_count());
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
                int decision = nirmal_shell_motion(phase, x, y);
                LOGI("touch phase=%d x=%d y=%d decision=%d taps=%d "
                     "rejected=%d events=%d dropped=%d",
                     phase, x, y, decision, nirmal_hello_taps(),
                     nirmal_hello_rejected_taps(),
                     nirmal_mobile_event_count(),
                     nirmal_mobile_dropped_count());
                handled = decision != 0;
                if (decision == 2) nir_payload_draw();
            }
        } else if (AInputEvent_getType(event) ==
                   AINPUT_EVENT_TYPE_KEY) {
            int code = AKeyEvent_getKeyCode(event);
            int action = AKeyEvent_getAction(event);
            int decision = nirmal_shell_key(code, action);
            LOGI("key code=%d action=%d decision=%d", code, action,
                 decision);
            handled = decision != 0;
            if (decision == 3 && g_shell.activity != NULL) {
                ANativeActivity_finish(g_shell.activity);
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
    LOGI("input queue created shell=%d",
         nirmal_shell_input_created());
}

static void on_input_destroyed(ANativeActivity *activity,
                               AInputQueue *queue) {
    (void)activity;
    AInputQueue_detachLooper(queue);
    g_shell.input = NULL;
    LOGI("input queue destroyed shell=%d cleanup=%d",
         nirmal_shell_input_destroyed(),
         nirmal_shell_cleanup_count());
}

void ANativeActivity_onCreate(ANativeActivity *activity,
                              void *saved_state,
                              size_t saved_state_size) {
    (void)saved_state;
    (void)saved_state_size;
    g_shell.activity = activity;
    g_shell.window = NULL;
    g_shell.input = NULL;
    activity->callbacks->onStart = on_start;
    activity->callbacks->onResume = on_resume;
    activity->callbacks->onPause = on_pause;
    activity->callbacks->onStop = on_stop;
    activity->callbacks->onDestroy = on_destroy;
    activity->callbacks->onNativeWindowCreated = on_window_created;
    activity->callbacks->onNativeWindowResized = on_redraw;
    activity->callbacks->onNativeWindowRedrawNeeded = on_redraw;
    activity->callbacks->onNativeWindowDestroyed = on_window_destroyed;
    activity->callbacks->onInputQueueCreated = on_input_created;
    activity->callbacks->onInputQueueDestroyed = on_input_destroyed;
    int created = nirmal_shell_on_create();
    LOGI("onCreate sdk=%d shell=%d capacity=%d state=%d events=%d",
         activity->sdkVersion, created,
         nirmal_mobile_queue_capacity(),
         nirmal_mobile_lifecycle_state(),
         nirmal_mobile_event_count());
}
