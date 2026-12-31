/* SPDX-License-Identifier: Apache-2.0
 * Host acceptance for hello_core.h. Exit 42 only if exact
 * (repo style); any mismatch exits 1 with the failing check. */
#include <stdio.h>
#include "hello_core.h"

static int failures;

static void check(const char *name, long got, long want) {
    if (got != want) {
        printf("FAIL %s: got %ld want %ld\n", name, got, want);
        failures += 1;
    }
}

int main(void) {
    NirHello app;
    nir_hello_init(&app);
    check("init lifecycle", app.lifecycle, NIR_HELLO_CREATED);
    check("tap before resume rejected", nir_hello_tap(&app), -1);
    check("rejected counted", app.rejected_taps, 1);
    check("created->resumed illegal",
          nir_hello_lifecycle_to(&app, NIR_HELLO_RESUMED), 0);
    check("created->started", nir_hello_lifecycle_to(&app, NIR_HELLO_STARTED), 1);
    check("started->resumed", nir_hello_lifecycle_to(&app, NIR_HELLO_RESUMED), 1);
    check("tap 1", nir_hello_tap(&app), 1);
    check("tap 2", nir_hello_tap(&app), 2);
    check("tap 3", nir_hello_tap(&app), 3);
    check("resumed->paused", nir_hello_lifecycle_to(&app, NIR_HELLO_PAUSED), 1);
    check("tap while paused rejected", nir_hello_tap(&app), -1);
    check("taps kept", app.taps, 3);
    check("paused->resumed", nir_hello_lifecycle_to(&app, NIR_HELLO_RESUMED), 1);
    check("tap 4", nir_hello_tap(&app), 4);
    check("resumed->stopped illegal",
          nir_hello_lifecycle_to(&app, NIR_HELLO_STOPPED), 0);
    check("resumed->paused", nir_hello_lifecycle_to(&app, NIR_HELLO_PAUSED), 1);
    check("paused->stopped", nir_hello_lifecycle_to(&app, NIR_HELLO_STOPPED), 1);
    check("stopped->destroyed",
          nir_hello_lifecycle_to(&app, NIR_HELLO_DESTROYED), 1);
    check("destroyed final", nir_hello_lifecycle_to(&app, NIR_HELLO_CREATED), 0);
    check("out of range", nir_hello_lifecycle_to(&app, 6), 0);
    /* Colour/bars are exact integers, host and device must agree. */
    check("color taps0", (long)nir_hello_color_rgba(0), (long)0xff202020u);
    check("color taps1", (long)nir_hello_color_rgba(1),
          (long)(0xff000000u | (85u << 16) | (123u << 8) | 69u));
    check("bars 0", nir_hello_bars(0), 0);
    check("bars 16", nir_hello_bars(16), 16);
    check("bars 17 wraps", nir_hello_bars(17), 0);
    check("bars negative", nir_hello_bars(-3), 0);
    if (failures != 0) {
        printf("hello core: %d failure(s)\n", failures);
        return 1;
    }
    printf("hello core: all checks pass\n");
    return 42;
}
