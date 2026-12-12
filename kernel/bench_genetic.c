// SPDX-License-Identifier: Apache-2.0
// Genetic/evolution placement vs annealing/ant-colony, same
// 64-task instance. Chromosome = placement bits, tournament
// selection, uniform crossover, bit-flip mutation, elitism.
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
static uint64_t rng_state;
static uint32_t rnd(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)rng_state;
}
enum { TASKS = 64, POP = 64 };
static int weight[TASKS], affinity[TASKS];
static int cost_of(uint64_t chrom) {
    int load[2] = {0, 0}, penalty = 0;
    for (int i = 0; i < TASKS; ++i) {
        int cpu = (int)((chrom >> i) & 1);
        load[cpu] += weight[i];
        if (affinity[i] >= 0 && affinity[i] != cpu) penalty += 3;
    }
    int d = load[0] - load[1];
    return (d < 0 ? -d : d) + penalty;
}
static int genetic(int generations) {
    static uint64_t pop[POP], next[POP];
    static int fit[POP];
    for (int i = 0; i < POP; ++i) {
        pop[i] = ((uint64_t)rnd() << 32) | rnd();
        fit[i] = cost_of(pop[i]);
    }
    int best = 1 << 30;
    for (int gen = 0; gen < generations; ++gen) {
        int elite = 0;
        for (int i = 0; i < POP; ++i) {
            if (fit[i] < fit[elite]) elite = i;
            if (fit[i] < best) best = fit[i];
        }
        next[0] = pop[elite];
        for (int i = 1; i < POP; ++i) {
            uint64_t parent[2];
            for (int p = 0; p < 2; ++p) {
                int a = rnd() % POP, b = rnd() % POP;
                parent[p] = pop[fit[a] <= fit[b] ? a : b];
            }
            uint64_t mask = ((uint64_t)rnd() << 32) | rnd();
            uint64_t child = (parent[0] & mask) | (parent[1] & ~mask);
            if (rnd() % 4 == 0) child ^= 1ULL << (rnd() % TASKS);
            next[i] = child;
        }
        memcpy(pop, next, sizeof pop);
        for (int i = 0; i < POP; ++i) fit[i] = cost_of(pop[i]);
    }
    return best;
}
int main(void) {
    rng_state = 0x9e3779b97f4a7c15ULL;
    for (int i = 0; i < TASKS; ++i) {
        weight[i] = 1 + (int)(rnd() % 16);
        affinity[i] = (rnd() % 3 == 0) ? (int)(rnd() & 1) : -1;
    }
    const int gens[] = {50, 200, 1000};
    for (unsigned k = 0; k < sizeof gens / sizeof gens[0]; ++k) {
        rng_state = 555 + k;
        double start = now_ns();
        int cost = genetic(gens[k]);
        printf("genetic pop=64 gens=%d cost=%d time=%.3f ms\n",
               gens[k], cost, (now_ns() - start) / 1e6);
    }
    return 0;
}
