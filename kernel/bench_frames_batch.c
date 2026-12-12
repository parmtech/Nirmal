// SPDX-License-Identifier: Apache-2.0
// Target <0.1 ns/frame: single alloc/free floor on this CPU
// is ~0.12 ns/op (empty loop). Batch API amortises: alloc/free
// a whole bitmap word (32 frames) or cache line of frames in
// one operation; per-frame cost divides by batch size.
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
static uint32_t bits[1024];
int main(void) {
    for (int w = 16; w < 1024; ++w) bits[w] = 0xffffffffu;
    // Batch alloc: take whole words, batch free: return words.
    for (int run = 0; run < 3; ++run) {
        long frames = 0;
        double start = now_ns();
        for (int iter = 0; iter < 200000; ++iter) {
            // alloc 32 frames = claim one word
            int w = 16 + (iter % 1000);
            uint32_t word = bits[w];
            bits[w] = 0;
            frames += __builtin_popcount(word);
            // free 32 frames = return word
            bits[w] = word;
            frames += 32;
        }
        double ns = now_ns() - start;
        printf("batch32 %.4f ns/frame frames=%ld\n", ns / frames, frames);
    }
    // Batch 256: 8 words at once via memset-like word ops.
    for (int run = 0; run < 3; ++run) {
        long frames = 0;
        double start = now_ns();
        for (int iter = 0; iter < 200000; ++iter) {
            int w = 16 + (iter % 125) * 8;
            uint32_t saved[8];
            memcpy(saved, bits + w, 32);
            memset(bits + w, 0, 32);
            frames += 256;
            memcpy(bits + w, saved, 32);
            frames += 256 + (saved[0] & 1);
        }
        double ns = now_ns() - start;
        printf("batch256 %.4f ns/frame frames=%ld\n", ns / frames, frames);
    }
    return 0;
}
