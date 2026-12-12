// SPDX-License-Identifier: Apache-2.0
// Brain-speed approaches tested on kernel-shaped work:
// next-task/next-service prediction. Brain principles:
//  1 predictive: predict next, prepare early, correct on error
//  2 sparse: only active entries touched (event-driven)
//  3 associative: content-addressed lookup, no scan
//  4 hierarchical: coarse prediction first, refine rarely
// Workload: sequence of services with learnable pattern +
// noise. Metric: prediction accuracy and ns/step.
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
enum { SERVICES = 9, STEPS = 2000000 };
// Learnable transition pattern with 20% noise.
static int next_service(int cur) {
    static const int trans[SERVICES] = {4, 5, 1, 7, 1, 4, 8, 4, 5};
    if (rnd() % 5 == 0) return 1 + rnd() % SERVICES;
    return trans[cur - 1];
}
int main(void) {
    // A reactive: no prediction, prepare after seeing service.
    // Cost model: prepare = touch 64B line of service state.
    static uint8_t state[SERVICES][64];
    memset(state, 1, sizeof state);
    rng_state = 42;
    int cur = 1;
    long sum = 0;
    double start = now_ns();
    for (int i = 0; i < STEPS; ++i) {
        cur = next_service(cur);
        sum += state[cur - 1][0];
        state[cur - 1][0]++;
    }
    printf("A reactive %.3f ns/step checksum=%ld\n",
           (now_ns() - start) / STEPS, sum);
    // B predictive: 2-bit saturating predictor per current
    // service (brain-like: strengthen used paths, weaken wrong).
    static int pred[SERVICES], conf[SERVICES];
    for (int i = 0; i < SERVICES; ++i) { pred[i] = 1; conf[i] = 0; }
    rng_state = 42;
    cur = 1;
    long correct = 0;
    sum = 0;
    start = now_ns();
    for (int i = 0; i < STEPS; ++i) {
        int guess = pred[cur - 1];
        __builtin_prefetch(state[guess - 1], 1, 1);
        int actual = next_service(cur);
        if (guess == actual) {
            correct++;
            if (conf[cur - 1] < 3) conf[cur - 1]++;
        } else {
            if (conf[cur - 1] > 0) conf[cur - 1]--;
            else pred[cur - 1] = actual;
        }
        sum += state[actual - 1][0];
        state[actual - 1][0]++;
        cur = actual;
    }
    printf("B predictive %.3f ns/step accuracy=%.1f%% checksum=%ld\n",
           (now_ns() - start) / STEPS, 100.0 * correct / STEPS, sum);
    // C sparse event-driven: only wake on change; repeated
    // same service is free (brain: neurons fire on change).
    rng_state = 42;
    cur = 1;
    long events = 0;
    sum = 0;
    start = now_ns();
    for (int i = 0; i < STEPS; ++i) {
        int actual = next_service(cur);
        if (actual != cur) {
            events++;
            sum += state[actual - 1][0];
            state[actual - 1][0]++;
        }
        cur = actual;
    }
    printf("C sparse-event %.3f ns/step events=%ld/%d checksum=%ld\n",
           (now_ns() - start) / STEPS, events, STEPS, sum);
    // D associative: hash from (prev,cur) pair to next, wider
    // context than B (brain: pattern completion).
    static int8_t assoc[81];
    memset(assoc, 0, sizeof assoc);
    rng_state = 42;
    int prev = 1;
    cur = 1;
    correct = 0;
    sum = 0;
    start = now_ns();
    for (int i = 0; i < STEPS; ++i) {
        int key = (prev - 1) * 9 + (cur - 1);
        int guess = assoc[key] ? assoc[key] : cur;
        int actual = next_service(cur);
        if (guess == actual) correct++;
        assoc[key] = (int8_t)actual;
        sum += state[actual - 1][0];
        state[actual - 1][0]++;
        prev = cur;
        cur = actual;
    }
    printf("D associative %.3f ns/step accuracy=%.1f%% checksum=%ld\n",
           (now_ns() - start) / STEPS, 100.0 * correct / STEPS, sum);
    return 0;
}
