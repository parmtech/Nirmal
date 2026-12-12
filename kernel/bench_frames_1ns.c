// SPDX-License-Identifier: Apache-2.0
// Owner bar 2026-12-12: frame allocator under 1 ns/op and at
// most 4 KiB state. Design: ONE bitmap 1024 x u32 = 4096 B
// total. Reserved frames 0..511 occupy words 0..15, never
// offered, so cache stack (14 entries) + count + hint live
// INSIDE those words: zero extra state. Hot path = cache
// pop/push; bitmap touched only on refill/drain (ctz scan).
// Validation note: 1 bit/frame cannot encode offered/free/used
// for arbitrary sparse offers (needs ~6.24 KiB information-
// theoretically); kernel validation must consult the memory
// map for offered-ness, bitmap for free/used. This bench
// measures the hot path of that design.
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}
enum { FIRST = 512, LIMIT = 32768, FRAMES = LIMIT - FIRST, REPS = 9 };
static uint32_t bits[1024];          // exactly 4096 B total state
#define CACHE_N bits[0]
#define HINT bits[1]
#define CACHE(i) bits[2 + (i)]       // 14 cache slots in reserved words
enum { CACHE_MAX = 14 };
static int32_t held[FRAMES];

static inline __attribute__((always_inline)) int alloc_frame(void) {
    if (CACHE_N > 0) return (int)CACHE(--CACHE_N);
    int w = (int)HINT;
    while (w < 1024 && CACHE_N < CACHE_MAX) {
        if (bits[w] == 0) { w++; continue; }
        int b = __builtin_ctz(bits[w]);
        bits[w] &= ~(1u << b);
        CACHE(CACHE_N++) = (uint32_t)(w * 32 + b);
        if (bits[w] == 0) w++;
    }
    HINT = (uint32_t)w;
    return CACHE_N > 0 ? (int)CACHE(--CACHE_N) : -1;
}
static inline __attribute__((always_inline)) void free_frame(int f) {
    if (CACHE_N < CACHE_MAX) { CACHE(CACHE_N++) = (uint32_t)f; return; }
    bits[f / 32] |= 1u << (f % 32);
    if (f / 32 < (int)HINT) HINT = (uint32_t)(f / 32);
}
static long drain(void) {
    long sum = 0;
    for (int i = 0; i < FRAMES; ++i) { held[i] = alloc_frame(); sum += held[i]; }
    for (int i = FRAMES - 1; i >= 0; --i) free_frame(held[i]);
    return sum;
}
static long churn(void) {
    // Hot path: alloc/free same working set of 8 frames.
    long sum = 0;
    int32_t set[8];
    for (int i = 0; i < 8; ++i) set[i] = alloc_frame();
    for (int i = 0; i < 2000000; ++i) {
        int idx = i & 7;
        free_frame(set[idx]);
        set[idx] = alloc_frame();
        sum += set[idx];
    }
    for (int i = 0; i < 8; ++i) free_frame(set[i]);
    return sum;
}
static double median(double *s) {
    for (int i = 0; i < REPS; ++i)
        for (int j = i + 1; j < REPS; ++j)
            if (s[j] < s[i]) { double t = s[i]; s[i] = s[j]; s[j] = t; }
    return s[REPS / 2];
}
int main(void) {
    for (int f = FIRST; f < LIMIT; ++f) bits[f / 32] |= 1u << (f % 32);
    CACHE_N = 0; HINT = FIRST / 32;
    double samples[REPS];
    long sum = 0;
    for (int r = 0; r < REPS; ++r) {
        double start = now_ns();
        sum = drain();
        samples[r] = (now_ns() - start) / (2.0 * FRAMES);
    }
    printf("drain median %.3f ns/op state=%zu B checksum=%ld\n",
           median(samples), sizeof bits, sum);
    for (int r = 0; r < REPS; ++r) {
        double start = now_ns();
        sum = churn();
        samples[r] = (now_ns() - start) / 4000000.0;
    }
    printf("hot churn median %.3f ns/op state=%zu B checksum=%ld\n",
           median(samples), sizeof bits, sum);
    return 0;
}
