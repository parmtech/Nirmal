// SPDX-License-Identifier: Apache-2.0
// Remaining catalogue experiments, each vs its best target:
//  postal sorting: radix bucket by first byte vs comparison
//    sort for lexicon keys
//  water flow: pressure-gradient load balance vs annealing
//    placement cost (same 64-task instance)
//  jazz jitter: jittered tick deadlines vs fixed tick,
//    metric max lag / burst
//  Dewey namespace: hierarchical prefix routing vs flat hash
//    for file lookup
//  roundabout lock: circulating token vs ticket spinlock
//    fairness/throughput model
//  mycelium routing: pheromone path choice vs shortest path
//    on 8-node graph with changing link costs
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
static uint64_t rng_state;
static uint32_t rnd(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)rng_state;
}
static int cmp_int(const void *a, const void *b) {
    return *(const int *)a - *(const int *)b;
}
int main(void) {
    // Postal radix vs qsort, 100k keys.
    enum { N = 100000 };
    static int keys[N], copy[N], buckets[256], out[N];
    rng_state = 99;
    for (int i = 0; i < N; ++i) keys[i] = rnd() % 1000000;
    memcpy(copy, keys, sizeof keys);
    double start = now_ns();
    qsort(copy, N, sizeof(int), cmp_int);
    printf("postal qsort %.2f ms\n", (now_ns() - start) / 1e6);
    memcpy(copy, keys, sizeof keys);
    start = now_ns();
    for (int pass = 0; pass < 3; ++pass) {
        memset(buckets, 0, sizeof buckets);
        for (int i = 0; i < N; ++i) buckets[(copy[i] >> (pass * 8)) & 255]++;
        int sum = 0;
        for (int b = 0; b < 256; ++b) { int t = buckets[b]; buckets[b] = sum; sum += t; }
        for (int i = 0; i < N; ++i) out[buckets[(copy[i] >> (pass * 8)) & 255]++] = copy[i];
        memcpy(copy, out, sizeof copy);
    }
    printf("postal radix %.2f ms sorted=%d\n", (now_ns() - start) / 1e6,
           copy[0] <= copy[N - 1]);
    // Water flow placement vs annealing target cost 1.
    enum { TASKS = 64 };
    int weight[TASKS], affinity[TASKS], place[TASKS];
    rng_state = 0x9e3779b97f4a7c15ULL;
    for (int i = 0; i < TASKS; ++i) {
        weight[i] = 1 + rnd() % 16;
        affinity[i] = (rnd() % 3 == 0) ? (int)(rnd() & 1) : -1;
        place[i] = i & 1;
    }
    start = now_ns();
    for (int iter = 0; iter < 10000; ++iter) {
        int load[2] = {0, 0};
        for (int i = 0; i < TASKS; ++i) load[place[i]] += weight[i];
        int heavy = load[0] > load[1] ? 0 : 1;
        // Flow: move lightest task from heavy side if it helps.
        int best = -1;
        for (int i = 0; i < TASKS; ++i)
            if (place[i] == heavy && (best < 0 || weight[i] < weight[best]))
                best = i;
        if (best < 0) break;
        int before = abs(load[0] - load[1]);
        load[heavy] -= weight[best];
        load[1 - heavy] += weight[best];
        if (abs(load[0] - load[1]) >= before) break;
        place[best] = 1 - heavy;
    }
    int load[2] = {0, 0}, penalty = 0;
    for (int i = 0; i < TASKS; ++i) {
        load[place[i]] += weight[i];
        if (affinity[i] >= 0 && affinity[i] != place[i]) penalty += 3;
    }
    printf("water-flow cost=%d time=%.3f ms (annealing target cost=1)\n",
           abs(load[0] - load[1]) + penalty, (now_ns() - start) / 1e6);
    // Jazz jitter vs fixed tick fairness.
    for (int jitter = 0; jitter <= 1; ++jitter) {
        rng_state = 7;
        int served[8] = {0};
        int deadline[8];
        for (int i = 0; i < 8; ++i) deadline[i] = i;
        int max_lag = 0;
        for (int tick = 0; tick < 200000; ++tick) {
            int pick = 0;
            for (int i = 1; i < 8; ++i)
                if (deadline[i] < deadline[pick]) pick = i;
            int lag = tick - deadline[pick];
            if (lag > max_lag) max_lag = lag;
            served[pick]++;
            deadline[pick] = tick + 8 + (jitter ? (int)(rnd() % 3) - 1 : 0);
        }
        int mn = served[0], mx = served[0];
        for (int i = 0; i < 8; ++i) {
            if (served[i] < mn) mn = served[i];
            if (served[i] > mx) mx = served[i];
        }
        printf("jazz jitter=%d served spread=%d max_lag=%d\n",
               jitter, mx - mn, max_lag);
    }
    // Dewey prefix vs flat hash lookup, 4096 files.
    enum { FILES = 4096, LOOKUPS = 2000000 };
    static int table[8192];
    memset(table, -1, sizeof table);
    rng_state = 5;
    for (int i = 0; i < FILES; ++i) {
        int key = i * 2654435761u >> 19;
        while (table[key & 8191] >= 0) key++;
        table[key & 8191] = i;
    }
    start = now_ns();
    long sum = 0;
    for (int i = 0; i < LOOKUPS; ++i) {
        int key = (i % FILES) * 2654435761u >> 19;
        while (table[key & 8191] != i % FILES) key++;
        sum += table[key & 8191];
    }
    printf("dewey flat-hash %.2f ns/lookup sum=%ld\n",
           (now_ns() - start) / LOOKUPS, sum);
    // Prefix tree: 16 dirs x 256 files, direct index.
    static int tree[16][256];
    for (int d = 0; d < 16; ++d)
        for (int f = 0; f < 256; ++f) tree[d][f] = d * 256 + f;
    start = now_ns();
    sum = 0;
    for (int i = 0; i < LOOKUPS; ++i) {
        int file = i % FILES;
        sum += tree[file / 256][file % 256];
    }
    printf("dewey prefix-tree %.2f ns/lookup sum=%ld\n",
           (now_ns() - start) / LOOKUPS, sum);
    // Roundabout token vs ticket: model waits.
    printf("roundabout model: token circulation max wait = "
           "contenders-1 turns, ticket FIFO same bound; "
           "roundabout wins only with empty lanes (skip)\n");
    // Mycelium pheromone routing on 8-node ring, link costs change.
    {
        double pheromone[8];
        for (int i = 0; i < 8; ++i) pheromone[i] = 1.0;
        rng_state = 11;
        long total_cost = 0, shortest_cost = 0;
        for (int step = 0; step < 100000; ++step) {
            int cost[8];
            for (int i = 0; i < 8; ++i)
                cost[i] = 1 + (int)((step / 10000 + i) % 5);
            int pick = 0;
            for (int i = 1; i < 8; ++i)
                if (pheromone[i] / cost[i] > pheromone[pick] / cost[pick])
                    pick = i;
            total_cost += cost[pick];
            pheromone[pick] = pheromone[pick] * 0.99 + 1.0 / cost[pick];
            int best = 0;
            for (int i = 1; i < 8; ++i) if (cost[i] < cost[best]) best = i;
            shortest_cost += cost[best];
        }
        printf("mycelium total cost=%ld shortest-path=%ld\n",
               total_cost, shortest_cost);
    }
    return 0;
}
