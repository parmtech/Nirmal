// SPDX-License-Identifier: Apache-2.0
// Research-apply experiment: simulated annealing (the classical analog
// of quantum annealing) vs greedy LPT for 2-CPU task placement, plus a
// Grover-simulation operation count for lexicon search. Hosted only.
#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

enum { TASKS = 64, REPS = 9 };
static int weight[TASKS], affinity[TASKS]; // affinity: preferred CPU or -1
static uint64_t rng_state = 0x9e3779b97f4a7c15ULL;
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
// Cost: load imbalance + 3 per task placed away from its affinity CPU.
static int cost(const int *place) {
    int load[2] = {0, 0}, penalty = 0;
    for (int i = 0; i < TASKS; ++i) {
        load[place[i]] += weight[i];
        if (affinity[i] >= 0 && affinity[i] != place[i]) penalty += 3;
    }
    int diff = load[0] > load[1] ? load[0] - load[1] : load[1] - load[0];
    return diff + penalty;
}
static int greedy(int *place) {
    int order[TASKS];
    for (int i = 0; i < TASKS; ++i) order[i] = i;
    for (int i = 0; i < TASKS; ++i)
        for (int j = i + 1; j < TASKS; ++j)
            if (weight[order[j]] > weight[order[i]]) {
                int t = order[i]; order[i] = order[j]; order[j] = t;
            }
    int load[2] = {0, 0};
    for (int k = 0; k < TASKS; ++k) {
        int i = order[k];
        int cpu = load[0] <= load[1] ? 0 : 1;
        if (affinity[i] >= 0 && load[affinity[i]] <= load[affinity[i] ^ 1] + weight[i])
            cpu = affinity[i];
        place[i] = cpu;
        load[cpu] += weight[i];
    }
    return cost(place);
}
static int anneal(int *place, int steps) {
    for (int i = 0; i < TASKS; ++i) place[i] = (int)(rng() & 1);
    int cur = cost(place), best = cur;
    int best_place[TASKS];
    memcpy(best_place, place, sizeof best_place);
    for (int s = 0; s < steps; ++s) {
        double temp = 8.0 * (1.0 - (double)s / steps) + 0.01;
        int i = (int)(rng() % TASKS);
        place[i] ^= 1;
        int next = cost(place);
        double accept = exp(-(next - cur) / temp);
        if (next <= cur || (double)(rng() % 1000000) / 1000000.0 < accept) {
            cur = next;
            if (cur < best) { best = cur; memcpy(best_place, place, sizeof best_place); }
        } else {
            place[i] ^= 1;
        }
    }
    memcpy(place, best_place, sizeof best_place);
    return best;
}

int main(void) {
    for (int i = 0; i < TASKS; ++i) {
        weight[i] = 1 + (int)(rng() % 16);
        affinity[i] = (rng() % 3 == 0) ? (int)(rng() & 1) : -1;
    }
    int place[TASKS];
    double a = now_ns();
    int g = greedy(place);
    double greedy_ns = now_ns() - a;
    printf("greedy-lpt cost=%d time=%.0fns\n", g, greedy_ns);
    for (int steps = 1000; steps <= 100000; steps *= 10) {
        int best = 1 << 30;
        a = now_ns();
        for (int r = 0; r < REPS; ++r) {
            int c = anneal(place, steps);
            if (c < best) best = c;
        }
        printf("anneal steps=%d best-cost=%d time=%.0fns/run\n",
               steps, best, (now_ns() - a) / REPS);
    }
    // Grover simulation honesty check: simulating amplitude amplification
    // over n entries costs O(n) classical operations per iteration and
    // needs O(sqrt(n)) iterations, so total classical work is O(n^1.5),
    // worse than linear scan O(n) and binary search O(log n). Counted,
    // not claimed: for n=530, sqrt iterations x n updates vs scan.
    int n = 530, iters = 18; // floor(pi/4 * sqrt(530))
    printf("grover-sim n=%d iterations=%d classical-updates=%d linear-scan=%d binary=%d\n",
           n, iters, iters * n, n, 10);
    return 0;
}
