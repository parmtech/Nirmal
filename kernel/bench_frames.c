// SPDX-License-Identifier: Apache-2.0
// Frame allocator experiment: Nirmal free-list vs C bitmap-scan baseline.
// Same frame range (512..32767), same operations, checksum-verified.
// Optional tool; run after kernel/smoke.sh --build-only.
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

extern int32_t nirmal_entry(void);
extern int32_t nirmal_export_offer(int32_t);
extern int32_t nirmal_export_release(int32_t);
extern int32_t nirmal_export_count(int32_t);

enum { FIRST = 512, LIMIT = 32768, FRAMES = LIMIT - FIRST, REPS = 9 };
static uint64_t bits[LIMIT / 64];
static int32_t held[FRAMES];

static int32_t bitmap_alloc(void) {
    for (int w = FIRST / 64; w < LIMIT / 64; ++w) {
        if (bits[w] == ~0ULL) continue;
        int b = __builtin_ctzll(~bits[w]);
        bits[w] |= 1ULL << b;
        return w * 64 + b;
    }
    return -1;
}
static int bitmap_free(int32_t frame) {
    uint64_t mask = 1ULL << (frame % 64);
    if (!(bits[frame / 64] & mask)) return 0;
    bits[frame / 64] &= ~mask;
    return 1;
}

static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}
static int cmp_double(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

// Drain every frame, then release in reverse; returns checksum.
static long drain_nirmal(void) {
    long sum = 0;
    for (int i = 0; i < FRAMES; ++i) { held[i] = nirmal_entry(); sum += held[i]; }
    if (nirmal_entry() != -1) exit(1);
    for (int i = FRAMES - 1; i >= 0; --i)
        if (!nirmal_export_release(held[i])) exit(1);
    return sum;
}
static long drain_bitmap(void) {
    long sum = 0;
    for (int i = 0; i < FRAMES; ++i) { held[i] = bitmap_alloc(); sum += held[i]; }
    if (bitmap_alloc() != -1) exit(1);
    for (int i = FRAMES - 1; i >= 0; --i)
        if (!bitmap_free(held[i])) exit(1);
    return sum;
}

int main(void) {
    for (int32_t f = FIRST; f < LIMIT; ++f)
        if (!nirmal_export_offer(f)) return 1;
    if (nirmal_export_count(0) != FRAMES) return 1;
    // Bitmap starts with reserved frames marked used.
    for (int f = 0; f < FIRST; ++f) bits[f / 64] |= 1ULL << (f % 64);

    double nirmal[REPS], bitmap[REPS];
    long want = (long)(FIRST + LIMIT - 1) * FRAMES / 2;
    for (int r = 0; r < REPS; ++r) {
        double a = now_ns();
        if (drain_nirmal() != want) return 1;
        nirmal[r] = (now_ns() - a) / (2.0 * FRAMES);
        a = now_ns();
        if (drain_bitmap() != want) return 1;
        bitmap[r] = (now_ns() - a) / (2.0 * FRAMES);
    }
    qsort(nirmal, REPS, sizeof(double), cmp_double);
    qsort(bitmap, REPS, sizeof(double), cmp_double);
    printf("frames=%d drain+release median ns/op: nirmal-free-list %.2f bitmap-scan %.2f\n",
           FRAMES, nirmal[REPS / 2], bitmap[REPS / 2]);
    return nirmal_export_count(0) != FRAMES;
}
