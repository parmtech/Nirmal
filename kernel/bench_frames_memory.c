// SPDX-License-Identifier: Apache-2.0
// Frame allocator: fast AND low memory. Owner direction
// 2026-12-12: less memory than others, faster too, try different
// principles including entanglement-style paired state.
// Variants, drain+release 32,256 frames, checksum-verified:
//  A i32 state free-list        128 KiB (current Nirmal)
//  B i16 state free-list         64 KiB
//  C bitmap + cached first word   4 KiB
//  D two-level bitmap summary     4 KiB + 64 B
//  E entangled pairs: one state byte per PAIR of frames,
//    partner state derived (pair free/used split encoded),
//    free-list over pairs          16 KiB state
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
static int32_t held[FRAMES];
static double median(double *s) {
    for (int i = 0; i < REPS; ++i)
        for (int j = i + 1; j < REPS; ++j)
            if (s[j] < s[i]) { double t = s[i]; s[i] = s[j]; s[j] = t; }
    return s[REPS / 2];
}

// A: i32 free-list
static int32_t a_state[LIMIT], a_head;
static long drain_a(void) {
    long sum = 0;
    for (int i = 0; i < FRAMES; ++i) {
        int f = a_head; a_head = a_state[f]; a_state[f] = -2;
        held[i] = f; sum += f;
    }
    for (int i = FRAMES - 1; i >= 0; --i) {
        a_state[held[i]] = a_head; a_head = held[i];
    }
    return sum;
}
// B: i16 free-list (frame index fits, -1 sentinel, -2 used)
static int16_t b_state[LIMIT];
static int32_t b_head;
static long drain_b(void) {
    long sum = 0;
    for (int i = 0; i < FRAMES; ++i) {
        int f = b_head; b_head = b_state[f]; b_state[f] = -2;
        held[i] = f; sum += f;
    }
    for (int i = FRAMES - 1; i >= 0; --i) {
        b_state[held[i]] = (int16_t)b_head; b_head = held[i];
    }
    return sum;
}
// C: bitmap + cached first-free word
static uint64_t c_bits[LIMIT / 64];
static int c_hint;
static long drain_c(void) {
    long sum = 0;
    for (int i = 0; i < FRAMES; ++i) {
        int w = c_hint;
        while (c_bits[w] == ~0ULL) w++;
        int b = __builtin_ctzll(~c_bits[w]);
        c_bits[w] |= 1ULL << b;
        c_hint = w;
        held[i] = w * 64 + b; sum += held[i];
    }
    for (int i = FRAMES - 1; i >= 0; --i) {
        int f = held[i];
        c_bits[f / 64] &= ~(1ULL << (f % 64));
        if (f / 64 < c_hint) c_hint = f / 64;
    }
    return sum;
}
// D: two-level bitmap: summary word per 64 bitmap words
static uint64_t d_bits[LIMIT / 64], d_summary[LIMIT / 4096];
static long drain_d(void) {
    long sum = 0;
    for (int i = 0; i < FRAMES; ++i) {
        int sw = 0;
        while (d_summary[sw] == ~0ULL) sw++;
        int w = sw * 64 + __builtin_ctzll(~d_summary[sw]);
        int b = __builtin_ctzll(~d_bits[w]);
        d_bits[w] |= 1ULL << b;
        if (d_bits[w] == ~0ULL) d_summary[sw] |= 1ULL << (w % 64);
        held[i] = w * 64 + b; sum += held[i];
    }
    for (int i = FRAMES - 1; i >= 0; --i) {
        int f = held[i], w = f / 64;
        d_bits[w] &= ~(1ULL << (f % 64));
        d_summary[w / 64] &= ~(1ULL << (w % 64));
    }
    return sum;
}
// E: entangled pairs. One int16 next-pair link + one byte pair
// state (0 both free,1 first used,2 second used,3 both used)
// per pair: 16384 pairs * (2+1) padded in separate arrays =
// 32 KiB links + 16 KiB state. Partner derived from pair state.
static int16_t e_link[LIMIT / 2];
static uint8_t e_pair[LIMIT / 2];
static int32_t e_head;  // pair with a free member
static long drain_e(void) {
    long sum = 0;
    for (int i = 0; i < FRAMES; ++i) {
        int p = e_head;
        int member = (e_pair[p] == 0) ? 0 : 1;
        e_pair[p] |= (uint8_t)(1 << member);
        if (e_pair[p] == 3) e_head = e_link[p];
        held[i] = p * 2 + member; sum += held[i];
    }
    for (int i = FRAMES - 1; i >= 0; --i) {
        int f = held[i], p = f / 2;
        if (e_pair[p] == 3) { e_link[p] = (int16_t)e_head; e_head = p; }
        e_pair[p] &= (uint8_t)~(1 << (f & 1));
    }
    return sum;
}

static void bench(const char *name, long (*fn)(void), const char *mem) {
    double samples[REPS];
    long sum = 0;
    for (int r = 0; r < REPS; ++r) {
        double start = now_ns();
        sum = fn();
        samples[r] = (now_ns() - start) / (2.0 * FRAMES);
    }
    printf("%s median %.3f ns/op state=%s checksum=%ld\n",
           name, median(samples), mem, sum);
}
int main(void) {
    a_head = -1;
    for (int f = FIRST; f < LIMIT; ++f) { a_state[f] = a_head; a_head = f; }
    b_head = -1;
    for (int f = FIRST; f < LIMIT; ++f) { b_state[f] = (int16_t)b_head; b_head = f; }
    for (int w = 0; w < FIRST / 64; ++w) c_bits[w] = ~0ULL;
    c_hint = FIRST / 64;
    for (int w = 0; w < FIRST / 64; ++w) d_bits[w] = ~0ULL;
    d_summary[0] = (1ULL << (FIRST / 64)) - 1;
    e_head = -1;
    for (int p = FIRST / 2; p < LIMIT / 2; ++p) {
        e_link[p] = (int16_t)e_head; e_head = p; e_pair[p] = 0;
    }
    bench("A i32-freelist", drain_a, "128KiB");
    bench("B i16-freelist", drain_b, "64KiB");
    bench("C bitmap+hint", drain_c, "4KiB");
    bench("D two-level-bitmap", drain_d, "4KiB+64B");
    bench("E entangled-pairs", drain_e, "48KiB");
    return 0;
}
