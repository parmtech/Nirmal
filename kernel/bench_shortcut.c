// SPDX-License-Identifier: Apache-2.0
// Intent Shortcut Word dispatch vs string lexicon dispatch.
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
enum { OPS = 12, ITERS = 2000000 };
static const char *words[OPS] = {
    "run", "list", "new", "write", "read", "delete",
    "mkdir", "help", "exit", "info", "rename", "copy",
};
static uint8_t generation[256];
static inline uint32_t isw_make(int op, int flags, int slot) {
    uint32_t w = ((uint32_t)op << 28) | ((uint32_t)flags << 24) |
                 ((uint32_t)slot << 16) | ((uint32_t)generation[slot] << 8);
    uint32_t c = (w >> 24) ^ (w >> 16) ^ (w >> 8);
    return w | (c & 0xff);
}
static inline int isw_dispatch(uint32_t w) {
    uint32_t c = (w >> 24) ^ (w >> 16) ^ (w >> 8);
    if ((w & 0xff) != (c & 0xff)) return -1;          // corrupt
    int op = w >> 28, slot = (w >> 16) & 0xff;
    if (op >= OPS) return -1;                          // unknown
    if (((w >> 8) & 0xff) != generation[slot]) return -2;  // stale
    return op;
}
int main(void) {
    long sum = 0;
    double start = now_ns();
    for (int i = 0; i < ITERS; ++i) {
        const char *word = words[i % OPS];
        int op = -1;
        for (int k = 0; k < OPS; ++k)
            if (strcmp(word, words[k]) == 0) { op = k; break; }
        sum += op;
    }
    printf("string dispatch %.3f ns/op checksum=%ld\n",
           (now_ns() - start) / ITERS, sum);
    uint32_t shortcuts[OPS];
    for (int i = 0; i < OPS; ++i) shortcuts[i] = isw_make(i, 0, i);
    sum = 0;
    start = now_ns();
    for (int i = 0; i < ITERS; ++i) sum += isw_dispatch(shortcuts[i % OPS]);
    printf("ISW dispatch %.3f ns/op checksum=%ld\n",
           (now_ns() - start) / ITERS, sum);
    // Safety: corrupt and stale must reject.
    long rejected = 0;
    for (int i = 0; i < ITERS; ++i) {
        uint32_t bad = shortcuts[i % OPS] ^ (1u << (i % 32));
        if (isw_dispatch(bad) < 0) rejected++;
    }
    generation[3]++;
    int stale = isw_dispatch(shortcuts[3]);
    printf("corrupt rejected %ld/%d stale=%d\n", rejected, ITERS, stale);
    return 0;
}
