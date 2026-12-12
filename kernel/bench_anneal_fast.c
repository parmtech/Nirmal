// SPDX-License-Identifier: Apache-2.0
// Quantum-annealing simulation, resource-efficient form: incremental
// O(1) delta cost per step instead of O(tasks) full cost recompute.
// Same placement problem as bench_anneal.c; quality must match, time
// and work per step are the experiment. Hosted only.
#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

enum { TASKS = 64, REPS = 9, STEPS = 100000 };
static int weight[TASKS], affinity[TASKS];
static uint64_t rng_state;
static uint64_t rng(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return rng_state;
}
static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}
static int full_cost(const int *place) {
    int load[2] = {0, 0}, penalty = 0;
    for (int i = 0; i < TASKS; ++i) {
        load[place[i]] += weight[i];
        if (affinity[i] >= 0 && affinity[i] != place[i]) penalty += 3;
    }
    int diff = load[0] > load[1] ? load[0] - load[1] : load[1] - load[0];
    return diff + penalty;
}
// Naive: full cost recompute every step, O(tasks).
static int anneal_naive(int *place) {
    for (int i = 0; i < TASKS; ++i) place[i] = (int)(rng() & 1);
    int cur = full_cost(place), best = cur, best_place[TASKS];
    memcpy(best_place, place, sizeof best_place);
    for (int s = 0; s < STEPS; ++s) {
        double temp = 8.0 * (1.0 - (double)s / STEPS) + 0.01;
        int i = (int)(rng() % TASKS);
        place[i] ^= 1;
        int next = full_cost(place);
        if (next <= cur ||
            (double)(rng() % 1000000) / 1000000.0 < exp(-(next - cur) / temp)) {
            cur = next;
            if (cur < best) { best = cur; memcpy(best_place, place, sizeof best_place); }
        } else place[i] ^= 1;
    }
    memcpy(place, best_place, sizeof best_place);
    return best;
}
// Incremental: maintained loads + penalty, O(1) delta per step.
// State is three integers; no allocation, no table walks.
static int anneal_fast(int *place) {
    int load[2] = {0, 0}, penalty = 0;
    for (int i = 0; i < TASKS; ++i) {
        place[i] = (int)(rng() & 1);
        load[place[i]] += weight[i];
        if (affinity[i] >= 0 && affinity[i] != place[i]) penalty += 3;
    }
    #define COST() (abs(load[0] - load[1]) + penalty)
    int cur = COST(), best = cur, best_place[TASKS];
    memcpy(best_place, place, sizeof best_place);
    for (int s = 0; s < STEPS; ++s) {
        double temp = 8.0 * (1.0 - (double)s / STEPS) + 0.01;
        int i = (int)(rng() % TASKS);
        int from = place[i], to = from ^ 1;
        int dpen = 0;
        if (affinity[i] >= 0) dpen = (affinity[i] == to) ? -3 : 3;
        load[from] -= weight[i];
        load[to] += weight[i];
        penalty += dpen;
        int next = COST();
        if (next <= cur ||
            (double)(rng() % 1000000) / 1000000.0 < exp(-(next - cur) / temp)) {
            place[i] = to;
            cur = next;
            if (cur < best) { best = cur; memcpy(best_place, place, sizeof best_place); }
        } else {
            load[to] -= weight[i];
            load[from] += weight[i];
            penalty -= dpen;
        }
    }
    memcpy(place, best_place, sizeof best_place);
    if (full_cost(place) != best) exit(1); // delta bookkeeping must be exact
    return best;
    #undef COST
}

// Table form: acceptance probability from a 512-entry integer table
// (exp(-x) for x in [0,16) step 1/32), no libm in the loop, three
// integers of state. Hardware-friendly: one load + integer compare.
static uint32_t accept_table[512];
static int anneal_table(int *place) {
    for (int i = 0; i < 512; ++i)
        accept_table[i] = (uint32_t)(exp(-i / 32.0) * 4294967296.0 > 4294967295.0
                                     ? 4294967295.0 : exp(-i / 32.0) * 4294967296.0);
    int load[2] = {0, 0}, penalty = 0;
    for (int i = 0; i < TASKS; ++i) {
        place[i] = (int)(rng() & 1);
        load[place[i]] += weight[i];
        if (affinity[i] >= 0 && affinity[i] != place[i]) penalty += 3;
    }
    int cur = abs(load[0] - load[1]) + penalty, best = cur, best_place[TASKS];
    memcpy(best_place, place, sizeof best_place);
    for (int s = 0; s < STEPS; ++s) {
        // temp = 8*(1-s/STEPS)+0.01 as fixed point: inv_temp_x32
        int i = (int)(rng() % TASKS);
        int from = place[i], to = from ^ 1;
        int dpen = affinity[i] >= 0 ? (affinity[i] == to ? -3 : 3) : 0;
        load[from] -= weight[i]; load[to] += weight[i]; penalty += dpen;
        int next = abs(load[0] - load[1]) + penalty;
        int delta = next - cur;
        int accept = delta <= 0;
        if (!accept) {
            // index = delta/temp*32, temp in (0.01, 8.01]
            long denom = 8L * (STEPS - s) + STEPS / 100; // temp*STEPS approx
            long idx = (long)delta * 32 * STEPS / (denom > 0 ? denom : 1);
            if (idx > 511) idx = 511;
            accept = (uint32_t)rng() < accept_table[idx];
        }
        if (accept) {
            place[i] = to; cur = next;
            if (cur < best) { best = cur; memcpy(best_place, place, sizeof best_place); }
        } else {
            load[to] -= weight[i]; load[from] += weight[i]; penalty -= dpen;
        }
    }
    memcpy(place, best_place, sizeof best_place);
    if (full_cost(place) != best) exit(1);
    return best;
}

int main(void) {
    rng_state = 0x9e3779b97f4a7c15ULL;
    for (int i = 0; i < TASKS; ++i) {
        weight[i] = 1 + (int)(rng() % 16);
        affinity[i] = (rng() % 3 == 0) ? (int)(rng() & 1) : -1;
    }
    int place[TASKS];
    for (int which = 0; which < 3; ++which) {
        int best = 1 << 30;
        double a = now_ns();
        for (int r = 0; r < REPS; ++r) {
            rng_state = 0x1234567ULL + (uint64_t)r; // same seeds both forms
            int c = which == 2 ? anneal_table(place)
                    : which ? anneal_fast(place) : anneal_naive(place);
            if (c < best) best = c;
        }
        printf("%s steps=%d best-cost=%d time=%.0fns/run\n",
               which == 2 ? "anneal-table" : which ? "anneal-incremental" : "anneal-naive",
               STEPS, best, (now_ns() - a) / REPS);
    }
    return 0;
}
