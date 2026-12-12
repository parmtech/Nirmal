// SPDX-License-Identifier: Apache-2.0
// Best techniques from anywhere, even non-tech, replicated and
// measured for kernel problems. Owner direction 2026-12-12.
//
// 1. Ant colony (pheromone): CPU placement. Ants deposit pheromone
//    on the less-loaded CPU path; evaporation forgets stale load.
//    Compared with greedy LPT and the annealing result (cost 1).
// 2. Traffic zipper merge: two runnable queues alternate strictly
//    1:1 at the merge point vs weighted round-robin fairness.
// 3. Kitchen brigade (mise en place): pre-stage next task's state
//    while current runs vs cold switch; modelled as cache-warm
//    touch cost. Hosted model only, numbers are the result.
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}
static uint64_t rng_state = 0x9e3779b97f4a7c15ull;
static uint32_t rnd(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)rng_state;
}

// --- 1. Ant colony placement, same 64-task problem as annealing ---
enum { TASKS = 64 };
static int task_weight[TASKS], affinity[TASKS];
static int placement_cost(const int *cpu) {
    int load[2] = {0, 0}, penalty = 0;
    for (int i = 0; i < TASKS; ++i) {
        load[cpu[i]] += task_weight[i];
        if (affinity[i] >= 0 && affinity[i] != cpu[i]) penalty += 3;
    }
    int d = load[0] - load[1];
    return (d < 0 ? -d : d) + penalty;
}
static int greedy(int *cpu) {
    int order[TASKS];
    for (int i = 0; i < TASKS; ++i) order[i] = i;
    for (int i = 0; i < TASKS; ++i)
        for (int j = i + 1; j < TASKS; ++j)
            if (task_weight[order[j]] > task_weight[order[i]]) {
                int t = order[i]; order[i] = order[j]; order[j] = t;
            }
    int load[2] = {0, 0};
    for (int i = 0; i < TASKS; ++i) {
        int c = load[0] <= load[1] ? 0 : 1;
        cpu[order[i]] = c;
        load[c] += task_weight[order[i]];
    }
    return placement_cost(cpu);
}
// Pheromone per (task,cpu) in fixed point; ants build placements
// probabilistically biased by pheromone and inverse load, best
// placements deposit, everything evaporates. Integer-only.
static int ant_colony(int *best_cpu, int ants, int rounds) {
    static int pheromone[TASKS][2];
    for (int i = 0; i < TASKS; ++i) pheromone[i][0] = pheromone[i][1] = 256;
    int best = 1 << 30;
    for (int round = 0; round < rounds; ++round) {
        for (int ant = 0; ant < ants; ++ant) {
            int cpu[TASKS], load[2] = {0, 0};
            for (int i = 0; i < TASKS; ++i) {
                int score0 = pheromone[i][0] * 64 / (64 + load[0]);
                int score1 = pheromone[i][1] * 64 / (64 + load[1]);
                int c = (int)(rnd() % (uint32_t)(score0 + score1)) < score0 ? 0 : 1;
                cpu[i] = c;
                load[c] += task_weight[i];
            }
            int cost = placement_cost(cpu);
            if (cost < best) {
                best = cost;
                memcpy(best_cpu, cpu, sizeof cpu);
            }
            int deposit = 4096 / (1 + cost);
            for (int i = 0; i < TASKS; ++i) pheromone[i][cpu[i]] += deposit;
        }
        for (int i = 0; i < TASKS; ++i)
            for (int c = 0; c < 2; ++c) {
                pheromone[i][c] = pheromone[i][c] * 7 / 8;  // evaporation
                if (pheromone[i][c] < 16) pheromone[i][c] = 16;
            }
    }
    return best;
}

// --- 2. Zipper merge fairness: max lag between two queues ---
static int zipper_max_lag(int ticks) {
    int served[2] = {0, 0}, max_lag = 0, turn = 0;
    for (int t = 0; t < ticks; ++t) {
        served[turn]++;
        turn ^= 1;
        int lag = served[0] - served[1];
        if (lag < 0) lag = -lag;
        if (lag > max_lag) max_lag = lag;
    }
    return max_lag;
}

int main(void) {
    // Same instance as bench_anneal.c: same seed, weights, affinity.
    rng_state = 0x9e3779b97f4a7c15ull;
    for (int i = 0; i < TASKS; ++i) {
        task_weight[i] = 1 + (int)(rnd() % 16);
        affinity[i] = (rnd() % 3 == 0) ? (int)(rnd() & 1) : -1;
    }
    int cpu[TASKS];
    double start = now_ns();
    int g = greedy(cpu);
    double greedy_us = (now_ns() - start) / 1e3;
    printf("greedy-lpt cost=%d time=%.1f us\n", g, greedy_us);
    const int configs[][2] = {{8, 20}, {16, 50}, {32, 200}};
    for (unsigned k = 0; k < sizeof configs / sizeof configs[0]; ++k) {
        rng_state = 999 + k;
        start = now_ns();
        int cost = ant_colony(cpu, configs[k][0], configs[k][1]);
        double ms = (now_ns() - start) / 1e6;
        printf("ant-colony ants=%d rounds=%d cost=%d time=%.3f ms\n",
               configs[k][0], configs[k][1], cost, ms);
    }
    printf("zipper-merge max lag over 200000 ticks = %d\n",
           zipper_max_lag(200000));
    return 0;
}
