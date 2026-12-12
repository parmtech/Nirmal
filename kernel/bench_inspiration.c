// SPDX-License-Identifier: Apache-2.0
// Inspiration experiments: alchemy / light / photons / mind
// principles simulated and measured. Owner direction 2026-12-12.
//
// 1. Photon interference: two hash waves (double hashing) cancel
//    collisions like destructive interference. Lexicon lookup in a
//    4096-slot table vs single-hash linear probing.
// 2. Mind attention spotlight: recently used tasks get an attention
//    boost that decays; does it cut average wait for bursty work
//    vs plain weighted round-robin? Fairness (max lag) reported.
// 3. Alchemy transmutation stages: transform data in staged passes
//    (calcination->dissolution->coagulation) vs one fused pass over
//    a 64 KiB buffer; staged = three sweeps, fused = one.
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
static uint64_t rng_state = 42;
static uint32_t rnd(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)rng_state;
}

// --- 1. Interference (double) hashing ---
enum { SLOTS = 4096, KEYS = 530, LOOKUPS = 2000000 };
static uint32_t key_at[SLOTS];
static uint32_t hash1(uint32_t k) { return (k * 2654435761u) >> 20; }
static uint32_t hash2(uint32_t k) { return ((k * 2246822519u) >> 20) | 1; }
static long build_and_probe(int interference, uint32_t *keys) {
    memset(key_at, 0, sizeof key_at);
    long probes = 0;
    for (int i = 0; i < KEYS; ++i) {
        uint32_t slot = hash1(keys[i]) & (SLOTS - 1);
        uint32_t step = interference ? hash2(keys[i]) : 1;
        while (key_at[slot]) { slot = (slot + step) & (SLOTS - 1); probes++; }
        key_at[slot] = keys[i];
    }
    for (int i = 0; i < LOOKUPS; ++i) {
        uint32_t k = keys[i % KEYS];
        uint32_t slot = hash1(k) & (SLOTS - 1);
        uint32_t step = interference ? hash2(k) : 1;
        while (key_at[slot] != k) { slot = (slot + step) & (SLOTS - 1); probes++; }
    }
    return probes;
}

// --- 2. Attention spotlight scheduler ---
enum { TASKS = 8, TICKS = 200000 };
// Bursty workload: task 0 wants service in bursts, others steady.
// Attention: task that ran recently keeps boost, decays each tick.
// Metric: ticks task 0 waits during its burst vs WRR; max lag.
static void attention_run(int use_attention, long *burst_wait, int *max_lag) {
    int served[TASKS] = {0}, boost[TASKS] = {0}, last = 0, budget = 1;
    const int weight[TASKS] = {1, 2, 3, 4, 1, 2, 3, 4};
    *burst_wait = 0; *max_lag = 0;
    int since0 = 0;
    for (int t = 0; t < TICKS; ++t) {
        int burst = (t / 1000) % 2 == 0;  // task0 bursty half the time
        int pick;
        if (use_attention && burst && boost[0] > 0 && (t % 3 == 0)) {
            pick = 0;  // spotlight stays on the attended task
        } else if (budget > 1) {
            budget--; pick = last;
        } else {
            last = last >= TASKS - 1 ? 0 : last + 1;
            pick = last; budget = weight[pick];
        }
        served[pick]++;
        for (int i = 0; i < TASKS; ++i) if (boost[i] > 0) boost[i]--;
        boost[pick] = 8;
        if (burst) {
            if (pick == 0) { *burst_wait += since0; since0 = 0; }
            else since0++;
        }
        int mn = served[0], mx = served[0];
        for (int i = 1; i < TASKS; ++i) {
            if (served[i] < mn) mn = served[i];
            if (served[i] > mx) mx = served[i];
        }
        if (mx - mn > *max_lag) *max_lag = mx - mn;
    }
}

// --- 3. Alchemy staged vs fused transform ---
enum { BUF = 65536, PASSES = 2000 };
static uint8_t buf[BUF];
static long staged(void) {
    long sum = 0;
    for (int p = 0; p < PASSES; ++p) {
        for (int i = 0; i < BUF; ++i) buf[i] ^= 0x5a;          // calcination
        for (int i = 0; i < BUF; ++i) buf[i] = buf[i] * 3 + 1; // dissolution
        for (int i = 0; i < BUF; ++i) sum += buf[i];           // coagulation
    }
    return sum;
}
static long fused(void) {
    long sum = 0;
    for (int p = 0; p < PASSES; ++p)
        for (int i = 0; i < BUF; ++i) {
            buf[i] = (buf[i] ^ 0x5a) * 3 + 1;
            sum += buf[i];
        }
    return sum;
}

int main(void) {
    static uint32_t keys[KEYS];
    rng_state = 777;
    for (int i = 0; i < KEYS; ++i) keys[i] = rnd() | 1;
    double start = now_ns();
    long p1 = build_and_probe(0, keys);
    double t1 = (now_ns() - start) / LOOKUPS;
    start = now_ns();
    long p2 = build_and_probe(1, keys);
    double t2 = (now_ns() - start) / LOOKUPS;
    printf("single-wave hash %.2f ns/lookup probes=%ld\n", t1, p1);
    printf("interference hash %.2f ns/lookup probes=%ld\n", t2, p2);
    long wait_a, wait_b; int lag_a, lag_b;
    attention_run(0, &wait_a, &lag_a);
    attention_run(1, &wait_b, &lag_b);
    printf("wrr burst-wait=%ld max-lag=%d\n", wait_a, lag_a);
    printf("attention burst-wait=%ld max-lag=%d\n", wait_b, lag_b);
    memset(buf, 1, BUF);
    start = now_ns(); long s1 = staged(); double ts = now_ns() - start;
    memset(buf, 1, BUF);
    start = now_ns(); long s2 = fused(); double tf = now_ns() - start;
    printf("alchemy staged %.1f ms checksum=%ld\n", ts / 1e6, s1);
    printf("alchemy fused %.1f ms checksum=%ld\n", tf / 1e6, s2);
    return s1 != s2;
}
