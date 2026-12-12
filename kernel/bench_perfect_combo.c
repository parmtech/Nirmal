// SPDX-License-Identifier: Apache-2.0
// Perfect combination search: one iteration = scheduler tick +
// frame alloc/free + lexicon probe + ring push/pop + predictor
// guess/learn. Grid over part choices, measured end to end.
// Parts: tick scan vs period table; frames bitmap+cache vs
// free-list; lexicon linear vs binary; ring vs direct call;
// predictor on vs off.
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
enum { ITERS = 200000, TASKS = 8 };
static int weight[TASKS] = {1, 2, 3, 4, 1, 2, 3, 4};
static int used[TASKS], current, left;
static inline int tick_scan(void) {
    if (--left > 0) return current;
    current = (current + 1) % TASKS;
    left = weight[current];
    used[current]++;
    return current;
}
static int period[20], period_idx;
static inline int tick_period(void) {
    int t = period[period_idx];
    period_idx = (period_idx + 1) % 20;
    used[t]++;
    return t;
}
// Frames bitmap+cache (4 KiB design, hot path).
static uint32_t bits[1024];
static inline int frame_alloc(void) {
    if (bits[0] > 0) return (int)bits[2 + --bits[0]];
    return -1;
}
static inline void frame_free(int f) {
    if (bits[0] < 14) bits[2 + bits[0]++] = (uint32_t)f;
}
// Lexicon linear vs binary over 69 entries (sorted keys).
static int lex_keys[69];
static inline int lex_linear(int key) {
    for (int i = 0; i < 69; ++i) if (lex_keys[i] == key) return i;
    return -1;
}
static inline int lex_binary(int key) {
    int lo = 0, hi = 68;
    while (lo <= hi) {
        int mid = (lo + hi) / 2;
        if (lex_keys[mid] == key) return mid;
        if (lex_keys[mid] < key) lo = mid + 1; else hi = mid - 1;
    }
    return -1;
}
// Ring push/pop.
static uint64_t ring_buf[256];
static unsigned ring_head, ring_tail;
static inline void ring_push(uint64_t v) {
    ring_buf[ring_tail & 255] = v;
    __atomic_store_n(&ring_tail, ring_tail + 1, __ATOMIC_RELEASE);
}
static inline uint64_t ring_pop(void) {
    uint64_t v = ring_buf[ring_head & 255];
    __atomic_store_n(&ring_head, ring_head + 1, __ATOMIC_RELEASE);
    return v;
}
// Predictor.
static int pred[TASKS], conf[TASKS];
static inline int predict(int cur) { return pred[cur]; }
static inline void learn(int cur, int actual) {
    if (pred[cur] == actual) { if (conf[cur] < 3) conf[cur]++; }
    else if (conf[cur] > 0) conf[cur]--;
    else pred[cur] = actual;
}

static void setup(void) {
    memset(used, 0, sizeof used);
    current = 0; left = weight[0];
    int idx = 0;
    for (int t = 0; t < TASKS; ++t)
        for (int k = 0; k < weight[t]; ++k) period[idx++] = t;
    period_idx = weight[0];
    memset(bits, 0, sizeof bits);
    for (int i = 0; i < 14; ++i) bits[2 + i] = 512 + i;
    bits[0] = 14;
    for (int i = 0; i < 69; ++i) lex_keys[i] = i * 3;
    ring_head = ring_tail = 0;
    memset(pred, 0, sizeof pred);
    memset(conf, 0, sizeof conf);
}
static void run(const char *name, int use_period, int use_binary,
                int use_ring, int use_pred) {
    setup();
    long sum = 0;
    double start = now_ns();
    for (int i = 0; i < ITERS; ++i) {
        int task = use_period ? tick_period() : tick_scan();
        if (use_pred) { sum += predict(task); learn(task, (task + 1) % TASKS); }
        int f = frame_alloc();
        frame_free(f);
        sum += use_binary ? lex_binary((i % 69) * 3) : lex_linear((i % 69) * 3);
        if (use_ring) { ring_push(task); sum += ring_pop(); }
        sum += task + f;
    }
    printf("%s %.3f ns/iter checksum=%ld\n",
           name, (now_ns() - start) / ITERS, sum);
}
int main(void) {
    run("scan+linear+direct+nopred", 0, 0, 0, 0);
    run("period+linear+direct+nopred", 1, 0, 0, 0);
    run("scan+binary+direct+nopred", 0, 1, 0, 0);
    run("scan+linear+ring+nopred", 0, 0, 1, 0);
    run("scan+linear+direct+pred", 0, 0, 0, 1);
    run("period+binary+ring+pred", 1, 1, 1, 1);
    run("scan+linear+ring+pred", 0, 0, 1, 1);
    return 0;
}
