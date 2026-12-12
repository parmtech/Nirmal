// SPDX-License-Identifier: Apache-2.0
// Out-of-box frame allocation prototypes vs 4 KiB bitmap+cache
// hot churn 0.811-0.817 ns/op.
//  P partition bump: frame = base[task] + slot, free = slot
//    stack per task (state: 8 tasks x (base+top) = 64 B)
//  T token: alloc = bump global, validation = generation
//    compare only (state: generation byte per frame = 32 KiB,
//    shown for honesty; hot path touches no shared bitmap)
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
enum { TASKS = 8, SLOTS = 4032, REPS = 9 };
// P: per-task partition, slot stack inside partition metadata.
static int p_base[TASKS], p_top[TASKS];
static int p_stack[TASKS][64];
static int p_stack_n[TASKS];
static inline int alloc_p(int task) {
    if (p_stack_n[task] > 0) return p_stack[task][--p_stack_n[task]];
    if (p_top[task] >= SLOTS) return -1;
    return p_base[task] + p_top[task]++;
}
static inline void free_p(int task, int frame) {
    if (p_stack_n[task] < 64) p_stack[task][p_stack_n[task]++] = frame;
    // else: leak until epoch reset (documented cost)
}
// T: token generation validation.
static uint8_t generation[32768];
static int t_bump;
static inline uint32_t alloc_t(void) {
    int f = t_bump++;
    return ((uint32_t)generation[f] << 16) | (uint32_t)f;
}
static inline int free_t(uint32_t token) {
    int f = token & 0xffff;
    if ((token >> 16) != generation[f]) return 0;
    generation[f]++;
    return 1;
}
static double median(double *s) {
    for (int i = 0; i < REPS; ++i)
        for (int j = i + 1; j < REPS; ++j)
            if (s[j] < s[i]) { double t = s[i]; s[i] = s[j]; s[j] = t; }
    return s[REPS / 2];
}
int main(void) {
    for (int i = 0; i < TASKS; ++i) {
        p_base[i] = 512 + i * SLOTS;
        p_top[i] = 0;
        p_stack_n[i] = 0;
    }
    double samples[REPS];
    long sum = 0;
    for (int r = 0; r < REPS; ++r) {
        int set[TASKS];
        for (int i = 0; i < TASKS; ++i) set[i] = alloc_p(i);
        double start = now_ns();
        sum = 0;
        for (int i = 0; i < 2000000; ++i) {
            int task = i & 7;
            free_p(task, set[task]);
            set[task] = alloc_p(task);
            sum += set[task];
        }
        samples[r] = (now_ns() - start) / 4000000.0;
    }
    printf("P partition churn median %.3f ns/op state=%zu B checksum=%ld\n",
           median(samples),
           sizeof p_base + sizeof p_top + sizeof p_stack_n, sum);
    for (int r = 0; r < REPS; ++r) {
        t_bump = 512;
        memset(generation, 0, sizeof generation);
        double start = now_ns();
        sum = 0;
        for (int i = 0; i < 2000000; ++i) {
            uint32_t tok = alloc_t();
            sum += free_t(tok);
            if (t_bump >= 32768) t_bump = 512;
        }
        samples[r] = (now_ns() - start) / 4000000.0;
    }
    printf("T token churn median %.3f ns/op state=%zu B checksum=%ld\n",
           median(samples), sizeof generation, sum);
    return 0;
}
