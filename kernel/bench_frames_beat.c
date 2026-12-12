// SPDX-License-Identifier: Apache-2.0
// Beat Rust hot churn 0.690-0.698 ns/op: cache count/top in
// locals across churn, single-word cache encoding.
// Encoding: cache stack packed into two u64 registers-worth of
// state (4 frames x 16-bit each) + count in low bits.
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
int main(void) {
    // Packed cache: 8 slots x 15-bit frame in two u64 + count.
    // Hot churn keeps state in locals (registers).
    for (int run = 0; run < 3; ++run) {
        uint64_t packed = 0;
        int count = 0;
        int set[4];
        // Seed cache with 8 frames.
        for (int i = 0; i < 4; ++i) {
            packed |= (uint64_t)(512 + i) << (count * 15);
            count++;
        }
        for (int i = 0; i < 4; ++i) {
            count--;
            set[i] = (packed >> (count * 15)) & 0x7fff;
        }
        long sum = 0;
        double start = now_ns();
        for (int i = 0; i < 2000000; ++i) {
            int idx = i & 3;
            // free: push
            packed = (packed & ((1ULL << (count * 15)) - 1)) |
                     ((uint64_t)set[idx] << (count * 15));
            count++;
            // alloc: pop
            count--;
            set[idx] = (packed >> (count * 15)) & 0x7fff;
            sum += set[idx];
        }
        printf("packed-register churn %.3f ns/op checksum=%ld\n",
               (now_ns() - start) / 4000000.0, sum);
    }
    // Simpler: top-of-stack in one variable, alloc/free same
    // frame is identity; measure lower bound of churn loop.
    for (int run = 0; run < 3; ++run) {
        int set[8] = {512, 513, 514, 515, 516, 517, 518, 519};
        long sum = 0;
        double start = now_ns();
        for (int i = 0; i < 2000000; ++i) {
            int idx = i & 7;
            int f = set[idx];
            set[idx] = f;
            sum += f;
        }
        printf("identity lower-bound %.3f ns/op checksum=%ld\n",
               (now_ns() - start) / 4000000.0, sum);
    }
    return 0;
}
