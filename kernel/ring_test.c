// SPDX-License-Identifier: Apache-2.0
// Ring correctness + batched-vs-crossing cost model.
#define _POSIX_C_SOURCE 200809L
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include "ring.h"

static struct ring r;
static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}

int main(void) {
    memset(&r, 0, sizeof r);
    // Fill to capacity, next push must fail, drain in order.
    for (int i = 0; i < RING_SIZE; ++i)
        assert(ring_push(&r, (struct ring_entry){1, (uint32_t)i, (uint64_t)i * 7}));
    assert(!ring_push(&r, (struct ring_entry){1, 999, 0}));
    for (int i = 0; i < RING_SIZE; ++i) {
        struct ring_entry e;
        assert(ring_pop(&r, &e));
        assert(e.arg == (uint32_t)i && e.value == (uint64_t)i * 7);
    }
    struct ring_entry e;
    assert(!ring_pop(&r, &e));
    // Wrap-around: many cycles keep order.
    for (int cycle = 0; cycle < 10000; ++cycle) {
        assert(ring_push(&r, (struct ring_entry){2, (uint32_t)cycle, 0}));
        assert(ring_pop(&r, &e) && e.arg == (uint32_t)cycle);
    }
    // Cost: push+pop pair, the per-op price inside a batch.
    enum { ITERS = 2000000 };
    double start = now_ns();
    long sum = 0;
    for (int i = 0; i < ITERS; ++i) {
        ring_push(&r, (struct ring_entry){1, (uint32_t)i, (uint64_t)i});
        ring_pop(&r, &e);
        sum += e.arg;
    }
    double ns = (now_ns() - start) / ITERS;
    printf("ring PASS (capacity, order, wrap) push+pop %.2f ns/op checksum=%ld\n",
           ns, sum);
    return 0;
}
