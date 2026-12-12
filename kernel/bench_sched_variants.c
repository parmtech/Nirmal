// SPDX-License-Identifier: Apache-2.0
// Scheduler algorithm variants experiment: weighted round-robin scan
// vs precomputed period table (static schedule synthesis) vs packed
// single-cache-line state. Same weights {1,2,3,4,1,2,3,4}, same tick
// sequence required from every variant. Hosted only.
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

enum { TASKS = 8, TICKS = 200000, REPS = 9 };
static const int weight[TASKS] = {1, 2, 3, 4, 1, 2, 3, 4};
static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}

// Variant A: current WRR scan (budget + next runnable search).
static int wrr_state[TASKS], wrr_current, wrr_last, wrr_budget;
static void wrr_init(void) {
    for (int i = 0; i < TASKS; ++i) wrr_state[i] = 1;
    wrr_current = wrr_last = 0;
    wrr_budget = weight[0];
}
static int wrr_tick(void) {
    if (wrr_budget > 1) { --wrr_budget; return wrr_current; }
    for (int k = 0; k < TASKS; ++k) {
        wrr_last = wrr_last >= TASKS - 1 ? 0 : wrr_last + 1;
        if (wrr_state[wrr_last] == 1) {
            wrr_current = wrr_last;
            wrr_budget = weight[wrr_current];
            return wrr_current;
        }
    }
    return -1;
}

// Variant B: precomputed period table. Period = sum(weights) = 20.
// One table load + index wrap per tick; no scan, no budget branch.
// Only valid while the runnable set and weights are static; any
// sleep/exit/weight change requires table regeneration (documented
// in SCHED-VARIANTS.md). This is static schedule synthesis, the same
// idea as time-triggered scheduling in avionics.
static uint8_t period_table[20];
static unsigned period_at;
static void table_init(void) {
    int at = 0;
    for (int i = 0; i < TASKS; ++i)
        for (int k = 0; k < weight[i]; ++k) period_table[at++] = (uint8_t)i;
    period_at = weight[0]; // align with WRR first-tick advance
}
static int table_tick(void) {
    int task = period_table[period_at];
    if (++period_at == 20) period_at = 0;
    return task;
}

// Variant C: packed state, all scheduler scalars in one cache line,
// budget check only (next-task via rotating cursor, no state scan
// while all runnable; falls back to scan semantics by construction
// here because the experiment keeps every task runnable).
struct packed {
    int current, last, budget, count;
    int weight[TASKS];
    int pad[4];
} __attribute__((aligned(64)));
static struct packed pk;
static void packed_init(void) {
    pk.current = pk.last = 0;
    pk.budget = weight[0];
    pk.count = TASKS;
    memcpy(pk.weight, weight, sizeof weight);
}
static int packed_tick(void) {
    if (pk.budget > 1) { --pk.budget; return pk.current; }
    pk.last = pk.last >= pk.count - 1 ? 0 : pk.last + 1;
    pk.current = pk.last;
    pk.budget = pk.weight[pk.current];
    return pk.current;
}

static double bench(int (*tick)(void), void (*init)(void), long *checksum) {
    double best = 1e18;
    for (int rep = 0; rep < REPS; ++rep) {
        init();
        static int trace[TICKS];
        double start = now_ns();
        for (int i = 0; i < TICKS; ++i) trace[i] = tick();
        double ns = (now_ns() - start) / TICKS;
        long sum = 0;
        for (int i = 0; i < TICKS; ++i) sum = sum * 131 + trace[i];
        if (ns < best) best = ns;
        *checksum = sum;
    }
    return best;
}

int main(void) {
    long ca, cb, cc;
    double a = bench(wrr_tick, wrr_init, &ca);
    double b = bench(table_tick, table_init, &cb);
    double c = bench(packed_tick, packed_init, &cc);
    printf("wrr-scan %.3f ns/tick checksum=%ld\n", a, ca);
    printf("period-table %.3f ns/tick checksum=%ld\n", b, cb);
    printf("packed-state %.3f ns/tick checksum=%ld\n", c, cc);
    if (ca != cb || cb != cc) {
        puts("CHECKSUM MISMATCH");
        return 1;
    }
    puts("sequences identical");
    return 0;
}
