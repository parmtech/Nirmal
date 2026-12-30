/* SPDX-License-Identifier: Apache-2.0
 * Nirmal mobile: Android ARM64 NativeActivity shim (foundation).
 *
 * Freestanding: no libc calls, no allocation. The Android runtime
 * loads lib/arm64-v8a/libnirmal_mobile.so and calls
 * ANativeActivity_onCreate. Lifecycle / input / sensor callbacks
 * only enqueue bounded events; the Nirmal side (mobile.nirmal,
 * same numeric contract) drains them. Plain cells, single UI
 * thread assumed; the caller serializes, exactly like
 * lib/freestanding. Overflow drops the new event and counts it,
 * never overwrites queued input.
 *
 * NOT device-proven: no Android SDK/NDK, emulator or device was
 * available when this landed. See mobile/README.md blockers.
 */

/* Numeric contract shared with mobile/mobile.nirmal. */
enum {
    NIR_LIFECYCLE_CREATED = 0,
    NIR_LIFECYCLE_STARTED = 1,
    NIR_LIFECYCLE_RESUMED = 2,
    NIR_LIFECYCLE_PAUSED = 3,
    NIR_LIFECYCLE_STOPPED = 4,
    NIR_LIFECYCLE_DESTROYED = 5
};
enum {
    NIR_EVENT_LIFECYCLE = 1,
    NIR_EVENT_TOUCH_DOWN = 2,
    NIR_EVENT_TOUCH_MOVE = 3,
    NIR_EVENT_TOUCH_UP = 4,
    NIR_EVENT_KEY = 5,
    NIR_EVENT_SENSOR = 6
};
enum {
    NIR_SENSOR_ACCELEROMETER = 0,
    NIR_SENSOR_GYROSCOPE = 1,
    NIR_SENSOR_MAGNETOMETER = 2,
    NIR_SENSOR_LIGHT = 3,
    NIR_SENSOR_PROXIMITY = 4,
    NIR_SENSOR_PRESSURE = 5
};

#define NIR_QUEUE_CAPACITY 32
#define NIR_SENSOR_MILLI_LIMIT 2000000

typedef struct {
    int kind;
    int a;
    int b;
    int c;
} NirEvent;

static NirEvent nir_queue[NIR_QUEUE_CAPACITY];
static int nir_head;
static int nir_count;
static int nir_dropped;
static int nir_lifecycle;
static long long nir_last_sensor_ms;

static int nir_sensor_valid(int kind, int x_milli, int y_milli, int z_milli) {
    if (kind < 0 || kind > 5) return 0;
    if (x_milli > NIR_SENSOR_MILLI_LIMIT || x_milli < -NIR_SENSOR_MILLI_LIMIT) return 0;
    if (y_milli > NIR_SENSOR_MILLI_LIMIT || y_milli < -NIR_SENSOR_MILLI_LIMIT) return 0;
    if (z_milli > NIR_SENSOR_MILLI_LIMIT || z_milli < -NIR_SENSOR_MILLI_LIMIT) return 0;
    return 1;
}

int nirmal_mobile_push(int kind, int a, int b, int c) {
    int tail;
    if (kind < 1 || kind > 6) return 0;
    if (nir_count >= NIR_QUEUE_CAPACITY) {
        if (nir_dropped < 2147483647) nir_dropped += 1;
        return 0;
    }
    tail = nir_head + nir_count;
    if (tail >= NIR_QUEUE_CAPACITY) tail -= NIR_QUEUE_CAPACITY;
    nir_queue[tail].kind = kind;
    nir_queue[tail].a = a;
    nir_queue[tail].b = b;
    nir_queue[tail].c = c;
    nir_count += 1;
    return 1;
}

int nirmal_mobile_count(void) { return nir_count; }
int nirmal_mobile_dropped(void) { return nir_dropped; }
int nirmal_mobile_lifecycle(void) { return nir_lifecycle; }

/* Peek field 0=kind 1=a 2=b 3=c of the head event; -1 if empty. */
int nirmal_mobile_peek(int field) {
    if (nir_count <= 0 || field < 0 || field > 3) return -1;
    if (field == 0) return nir_queue[nir_head].kind;
    if (field == 1) return nir_queue[nir_head].a;
    if (field == 2) return nir_queue[nir_head].b;
    return nir_queue[nir_head].c;
}

int nirmal_mobile_drop_head(void) {
    if (nir_count <= 0) return 0;
    nir_head += 1;
    if (nir_head >= NIR_QUEUE_CAPACITY) nir_head = 0;
    nir_count -= 1;
    return 1;
}

void nirmal_mobile_reset(void) {
    nir_head = 0;
    nir_count = 0;
    nir_dropped = 0;
    nir_lifecycle = NIR_LIFECYCLE_CREATED;
    nir_last_sensor_ms = -1;
}

/* Legal lifecycle edges only; anything else is rejected and the
 * current state is kept. Mirrors mobile.nirmal transition table. */
int nirmal_mobile_lifecycle_to(int next) {
    int ok = 0;
    if (next < 0 || next > 5) return 0;
    if (nir_lifecycle == NIR_LIFECYCLE_CREATED &&
        (next == NIR_LIFECYCLE_STARTED || next == NIR_LIFECYCLE_DESTROYED)) ok = 1;
    if (nir_lifecycle == NIR_LIFECYCLE_STARTED &&
        (next == NIR_LIFECYCLE_RESUMED || next == NIR_LIFECYCLE_STOPPED)) ok = 1;
    if (nir_lifecycle == NIR_LIFECYCLE_RESUMED && next == NIR_LIFECYCLE_PAUSED) ok = 1;
    if (nir_lifecycle == NIR_LIFECYCLE_PAUSED &&
        (next == NIR_LIFECYCLE_RESUMED || next == NIR_LIFECYCLE_STOPPED)) ok = 1;
    if (nir_lifecycle == NIR_LIFECYCLE_STOPPED &&
        (next == NIR_LIFECYCLE_STARTED || next == NIR_LIFECYCLE_DESTROYED)) ok = 1;
    if (!ok) return 0;
    if (!nirmal_mobile_push(NIR_EVENT_LIFECYCLE, next, 0, 0)) return 0;
    nir_lifecycle = next;
    return 1;
}

int nirmal_mobile_touch(int phase, int x_px, int y_px) {
    if (phase < NIR_EVENT_TOUCH_DOWN || phase > NIR_EVENT_TOUCH_UP) return 0;
    if (x_px < 0 || y_px < 0) return 0;
    return nirmal_mobile_push(phase, x_px, y_px, 0);
}

/* Sensor values arrive as milli-units (value * 1000) so the whole
 * contract stays integer. Timestamps must not go backwards. */
int nirmal_mobile_sensor(int kind, int x_milli, int y_milli, int z_milli,
                         long long at_ms) {
    if (!nir_sensor_valid(kind, x_milli, y_milli, z_milli)) return 0;
    if (at_ms < 0 || at_ms < nir_last_sensor_ms) return 0;
    if (!nirmal_mobile_push(NIR_EVENT_SENSOR, kind, x_milli, y_milli)) return 0;
    nir_last_sensor_ms = at_ms;
    (void)z_milli; /* z travels in the full binding; queue keeps x/y */
    return 1;
}

/* ---- Android NativeActivity entry (opaque platform structs) ---- */
/* Layout follows the public NDK android/native_activity.h callback
 * table order. We only write function pointers into it; every
 * other field stays opaque so no NDK headers are needed to build
 * the foundation object. Re-verify against the real NDK header
 * before any device claim. */
typedef struct ANativeActivity ANativeActivity;
typedef struct {
    void (*onStart)(ANativeActivity *);
    void (*onResume)(ANativeActivity *);
    void *(*onSaveInstanceState)(ANativeActivity *, unsigned long *);
    void (*onPause)(ANativeActivity *);
    void (*onStop)(ANativeActivity *);
    void (*onDestroy)(ANativeActivity *);
    void (*onWindowFocusChanged)(ANativeActivity *, int);
    void (*onNativeWindowCreated)(ANativeActivity *, void *);
    void (*onNativeWindowResized)(ANativeActivity *, void *);
    void (*onNativeWindowRedrawNeeded)(ANativeActivity *, void *);
    void (*onNativeWindowDestroyed)(ANativeActivity *, void *);
    void (*onInputQueueCreated)(ANativeActivity *, void *);
    void (*onInputQueueDestroyed)(ANativeActivity *, void *);
    void (*onContentRectChanged)(ANativeActivity *, const void *);
    void (*onConfigurationChanged)(ANativeActivity *);
    void (*onLowMemory)(ANativeActivity *);
} NirActivityCallbacks;

struct ANativeActivity {
    NirActivityCallbacks *callbacks;
    void *vm;
    void *env;
    void *clazz;
    const char *internalDataPath;
    const char *externalDataPath;
    int sdkVersion;
    void *instance;
    void *assetManager;
    const char *obbPath;
};

static void nir_on_start(ANativeActivity *a) {
    (void)a; nirmal_mobile_lifecycle_to(NIR_LIFECYCLE_STARTED);
}
static void nir_on_resume(ANativeActivity *a) {
    (void)a; nirmal_mobile_lifecycle_to(NIR_LIFECYCLE_RESUMED);
}
static void nir_on_pause(ANativeActivity *a) {
    (void)a; nirmal_mobile_lifecycle_to(NIR_LIFECYCLE_PAUSED);
}
static void nir_on_stop(ANativeActivity *a) {
    (void)a; nirmal_mobile_lifecycle_to(NIR_LIFECYCLE_STOPPED);
}
static void nir_on_destroy(ANativeActivity *a) {
    (void)a; nirmal_mobile_lifecycle_to(NIR_LIFECYCLE_DESTROYED);
}

void ANativeActivity_onCreate(ANativeActivity *activity, void *saved_state,
                              unsigned long saved_state_size) {
    (void)saved_state;
    (void)saved_state_size;
    nirmal_mobile_reset();
    if (activity != 0 && activity->callbacks != 0) {
        activity->callbacks->onStart = nir_on_start;
        activity->callbacks->onResume = nir_on_resume;
        activity->callbacks->onPause = nir_on_pause;
        activity->callbacks->onStop = nir_on_stop;
        activity->callbacks->onDestroy = nir_on_destroy;
    }
}
