// SPDX-License-Identifier: Apache-2.0
// Dedicated tick entry vs generic step(1) dispatch cost.
// Same scheduler object, same workload as bench.c; checksums equal.
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <time.h>

extern int32_t nirmal_export_add(int32_t);
extern int32_t nirmal_export_step(int32_t);
extern int32_t nirmal_export_sched_tick(int32_t);

enum { TICKS = 200000, REPS = 9 };
static int32_t trace[TICKS];
static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}
static double bench(int32_t (*fn)(int32_t), long *checksum) {
    double samples[REPS];
    for (int rep = 0; rep < REPS; ++rep) {
        double start = now_ns();
        for (int i = 0; i < TICKS; ++i) trace[i] = fn(1);
        samples[rep] = (now_ns() - start) / TICKS;
        long sum = 0;
        for (int i = 0; i < TICKS; ++i) sum = sum * 131 + trace[i];
        *checksum = sum;
    }
    for (int i = 0; i < REPS; ++i)
        for (int j = i + 1; j < REPS; ++j)
            if (samples[j] < samples[i]) {
                double t = samples[i]; samples[i] = samples[j]; samples[j] = t;
            }
    return samples[REPS / 2];
}

int main(void) {
    const int weights[8] = {1, 2, 3, 4, 1, 2, 3, 4};
    for (int i = 0; i < 8; ++i)
        if (nirmal_export_add(weights[i]) != i + 1) return 1;
    if (nirmal_export_step(0) != 1) return 1;
    long ca, cb;
    // Interleave to share machine noise; state advances identically
    // because both entries perform the same tick.
    double tick = bench(nirmal_export_sched_tick, &cb);
    double step = bench(nirmal_export_step, &ca);
    printf("step(1) median %.3f ns/tick checksum=%ld\n", step, ca);
    printf("sched_tick median %.3f ns/tick checksum=%ld\n", tick, cb);
    return ca != cb;
}
