/* SPDX-License-Identifier: Apache-2.0
 * Nirmal Android sample: pure app logic, no platform headers.
 *
 * This mirrors mobile/examples/hello_mobile.nirmal (tap counter over
 * the lifecycle contract in mobile/README.md) so the exact same
 * logic can be host-tested with exit 42 and later compiled from
 * Nirmal itself once the AArch64 backend (NIR-CODE-04) lands.
 * Interim C harness only: the owner direction is a 100% Nirmal
 * repo including Android; this file is the proof scaffold that the
 * Nirmal-compiled object replaces, not a second source of truth.
 */
#ifndef NIRMAL_HELLO_CORE_H
#define NIRMAL_HELLO_CORE_H

/* Lifecycle values: same numeric contract as mobile/mobile.nirmal
 * and mobile/android/native_activity.c. */
enum {
    NIR_HELLO_CREATED = 0,
    NIR_HELLO_STARTED = 1,
    NIR_HELLO_RESUMED = 2,
    NIR_HELLO_PAUSED = 3,
    NIR_HELLO_STOPPED = 4,
    NIR_HELLO_DESTROYED = 5
};

typedef struct {
    int lifecycle;
    int taps;
    int rejected_taps; /* taps outside RESUMED, counted not applied */
} NirHello;

static inline void nir_hello_init(NirHello *app) {
    app->lifecycle = NIR_HELLO_CREATED;
    app->taps = 0;
    app->rejected_taps = 0;
}

/* Legal edges only, destroyed is final. Returns 1 if applied. */
static inline int nir_hello_lifecycle_to(NirHello *app, int next) {
    int ok = 0;
    if (next < 0 || next > 5) return 0;
    switch (app->lifecycle) {
    case NIR_HELLO_CREATED:
        ok = (next == NIR_HELLO_STARTED || next == NIR_HELLO_DESTROYED);
        break;
    case NIR_HELLO_STARTED:
        ok = (next == NIR_HELLO_RESUMED || next == NIR_HELLO_STOPPED);
        break;
    case NIR_HELLO_RESUMED:
        ok = (next == NIR_HELLO_PAUSED);
        break;
    case NIR_HELLO_PAUSED:
        ok = (next == NIR_HELLO_RESUMED || next == NIR_HELLO_STOPPED);
        break;
    case NIR_HELLO_STOPPED:
        ok = (next == NIR_HELLO_STARTED || next == NIR_HELLO_DESTROYED);
        break;
    default:
        ok = 0;
        break;
    }
    if (!ok) return 0;
    app->lifecycle = next;
    return 1;
}

/* A tap counts only while RESUMED (the visible, interactive state).
 * Returns the new tap count, or -1 if rejected. */
static inline int nir_hello_tap(NirHello *app) {
    if (app->lifecycle != NIR_HELLO_RESUMED) {
        app->rejected_taps += 1;
        return -1;
    }
    app->taps += 1;
    return app->taps;
}

/* Deterministic RGBA8888 background for a tap count: hue steps are
 * integer-only so host test and device agree byte for byte.
 * Packed as (a<<24)|(b<<16)|(g<<8)|r, the ANativeWindow
 * WINDOW_FORMAT_RGBA_8888 memory order on little-endian ARM64. */
static inline unsigned int nir_hello_color_rgba(int taps) {
    unsigned int r = (unsigned int)((taps * 37) % 192) + 32u;
    unsigned int g = (unsigned int)((taps * 91) % 192) + 32u;
    unsigned int b = (unsigned int)((taps * 53) % 192) + 32u;
    return 0xff000000u | (b << 16) | (g << 8) | r;
}

/* Number of full-width bars drawn for the tap count (0..16 cycle),
 * so a device screenshot/log can be checked against the count. */
static inline int nir_hello_bars(int taps) {
    if (taps < 0) return 0;
    return taps % 17;
}

#endif /* NIRMAL_HELLO_CORE_H */
