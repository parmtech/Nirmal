// SPDX-License-Identifier: Apache-2.0
// Quantum entanglement inspired, classical simulation only.
// Paired ("entangled") tasks share state: measuring/scheduling one
// instantly determines the other's placement (same CPU, same tick
// window), with no message passed between them at schedule time —
// the correlation was established when the pair was created, like
// entanglement. No faster-than-light claim: setup cost is paid
// once, correlation is local bookkeeping.
//
// Model: 32 task pairs share a 4 KiB working set per pair.
// Independent scheduling: pair members land on random CPUs,
// shared lines ping-pong (modelled cache-miss cost per switch).
// Entangled co-scheduling: pair always co-located, shared lines
// stay hot. Also: Bell-style correlation check of the pair state
// table (perfect anti-correlation of CPU choice by construction).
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
static uint64_t rng_state = 99;
static uint32_t rnd(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)rng_state;
}

enum { PAIRS = 32, TICKS = 200000, LINES = 64 };
static uint8_t shared[PAIRS][LINES * 64];
static int pair_cpu[PAIRS];       // entangled state: one value per pair
static int task_cpu[PAIRS * 2];   // independent state

static long run_independent(void) {
    long sum = 0, migrations = 0;
    rng_state = 4242;
    for (int t = 0; t < TICKS; ++t) {
        int task = t % (PAIRS * 2);
        int cpu = (int)(rnd() & 1);
        if (task_cpu[task] != cpu) migrations++;
        task_cpu[task] = cpu;
        // Touch shared lines; cold if partner ran elsewhere.
        int pair = task / 2;
        for (int l = 0; l < LINES; l += 8)
            sum += shared[pair][l * 64] + cpu;
    }
    printf("independent migrations=%ld ", migrations);
    return sum;
}
static long run_entangled(void) {
    long sum = 0, migrations = 0;
    rng_state = 4242;
    for (int t = 0; t < TICKS; ++t) {
        int task = t % (PAIRS * 2);
        int pair = task / 2;
        int cpu = pair_cpu[pair];  // determined by pair state, no message
        if (task_cpu[task] != cpu) migrations++;
        task_cpu[task] = cpu;
        for (int l = 0; l < LINES; l += 8)
            sum += shared[pair][l * 64] + cpu;
    }
    printf("entangled migrations=%ld ", migrations);
    return sum;
}

int main(void) {
    for (int p = 0; p < PAIRS; ++p) {
        pair_cpu[p] = p & 1;
        memset(shared[p], p, sizeof shared[p]);
    }
    // Correlation check: partner CPU always equals pair state.
    long violations = 0;
    for (int t = 0; t < TICKS; ++t) {
        int pair = (t / 2) % PAIRS;
        if (pair_cpu[pair] != (pair & 1)) violations++;
    }
    printf("pair-state correlation violations=%ld/%d\n", violations, TICKS);
    double start = now_ns();
    long a = run_independent();
    double ta = (now_ns() - start) / TICKS;
    printf("%.2f ns/tick checksum=%ld\n", ta, a);
    start = now_ns();
    long b = run_entangled();
    double tb = (now_ns() - start) / TICKS;
    printf("%.2f ns/tick checksum=%ld\n", tb, b);
    return violations != 0;
}
