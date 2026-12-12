// SPDX-License-Identifier: Apache-2.0
// Kitchen brigade / mise en place: pre-stage next task's working
// set while current runs (prefetch), vs cold switch touching it
// all at switch time. Model: 64 tasks, each 16 KiB working set
// scattered in a 1 MiB arena; switch = touch next task's lines.
// Mise en place prefetches next task during current task's slice.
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
enum { TASKS = 64, WS = 16384, SWITCHES = 200000 };
static uint8_t arena[TASKS * WS];
static long touch(int task) {
    long s = 0;
    uint8_t *base = arena + task * WS;
    for (int i = 0; i < WS; i += 64) s += base[i];
    return s;
}
static void prestage(int task) {
    uint8_t *base = arena + task * WS;
    for (int i = 0; i < WS; i += 64)
        __builtin_prefetch(base + i, 0, 1);
}
int main(void) {
    memset(arena, 3, sizeof arena);
    long sum = 0;
    double start = now_ns();
    for (int sw = 0; sw < SWITCHES; ++sw) {
        int task = (sw * 37) % TASKS;  // scattered order
        sum += touch(task);
    }
    double cold = (now_ns() - start) / SWITCHES;
    start = now_ns();
    for (int sw = 0; sw < SWITCHES; ++sw) {
        int task = (sw * 37) % TASKS;
        int next = ((sw + 1) * 37) % TASKS;
        prestage(next);  // mise en place during current slice
        sum += touch(task);
    }
    double warm = (now_ns() - start) / SWITCHES;
    printf("cold-switch %.1f ns/switch mise-en-place %.1f ns/switch checksum=%ld\n",
           cold, warm, sum);
    return 0;
}
