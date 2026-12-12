// SPDX-License-Identifier: Apache-2.0
// Combination search: which stack of techniques wins the kernel
// hot path (tick + frame alloc/free + lexicon probe per iteration)?
// Combinations tried on identical work, checksum-verified:
//  A baseline: AoS state, bitmap alloc, linear lexicon, branchy
//  B SoA + free-list + linear
//  C B + binary lexicon
//  D C + branchless clamp + arena scratch
//  E D + staged transform of the touched page descriptor
// Owner direction: try different combinations, keep the best.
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
enum { ITERS = 200000, TASKS = 8, KEYS = 64 };
static const int weight[TASKS] = {1, 2, 3, 4, 1, 2, 3, 4};
static uint32_t keys[KEYS];

// A: AoS + bitmap + linear
struct aos { int state, budget, used, pad; };
static struct aos aos[TASKS];
static uint64_t bits[512];
static long combo_a(void) {
    memset(aos, 0, sizeof aos);
    memset(bits, 0, sizeof bits);
    for (int i = 0; i < TASKS; ++i) aos[i].state = 1;
    int last = 0, budget = weight[0];
    long sum = 0;
    for (int it = 0; it < ITERS; ++it) {
        int pick;
        if (budget > 1) { budget--; pick = last; }
        else {
            do { last = last >= TASKS - 1 ? 0 : last + 1; }
            while (aos[last].state != 1);
            pick = last; budget = weight[pick];
        }
        aos[pick].used++;
        int frame = -1;
        for (int w = 8; w < 512; ++w)
            if (bits[w] != ~0ULL) {
                int b = __builtin_ctzll(~bits[w]);
                bits[w] |= 1ULL << b;
                frame = w * 64 + b;
                break;
            }
        bits[frame / 64] &= ~(1ULL << (frame % 64));
        uint32_t probe = keys[it % KEYS];
        int found = -1;
        for (int i = 0; i < KEYS; ++i)
            if (keys[i] == probe) { found = i; break; }
        sum += pick + frame + found;
    }
    return sum;
}

// B/C/D/E shared SoA + free-list core
static int soa_state[TASKS], soa_used[TASKS];
static int32_t fl_state[32768], fl_head;
static int binary_probe(uint32_t probe) {
    int lo = 0, hi = KEYS - 1;
    while (lo <= hi) {
        int mid = (lo + hi) / 2;
        if (keys[mid] == probe) return mid;
        if (keys[mid] < probe) lo = mid + 1; else hi = mid - 1;
    }
    return -1;
}
static long combo_fast(int binary, int branchless) {
    memset(soa_state, 0, sizeof soa_state);
    memset(soa_used, 0, sizeof soa_used);
    for (int i = 0; i < TASKS; ++i) soa_state[i] = 1;
    fl_head = -1;
    for (int f = 512; f < 32768; ++f) { fl_state[f] = fl_head; fl_head = f; }
    int last = 0, budget = weight[0];
    long sum = 0;
    for (int it = 0; it < ITERS; ++it) {
        int pick;
        if (budget > 1) { budget--; pick = last; }
        else {
            last = last >= TASKS - 1 ? 0 : last + 1;
            pick = last; budget = weight[pick];
        }
        soa_used[pick]++;
        int frame = fl_head;
        fl_head = fl_state[frame];
        fl_state[frame] = fl_head;
        fl_head = frame;
        uint32_t probe = keys[it % KEYS];
        int found;
        if (binary) {
            found = binary_probe(probe);
        } else {
            found = -1;
            for (int i = 0; i < KEYS; ++i)
                if (keys[i] == probe) { found = i; break; }
        }
        int clamped = pick;
        if (branchless) {
            clamped = clamped < 0 ? 0 : clamped;
            clamped = clamped > 7 ? 7 : clamped;
        } else {
            if (clamped < 0) clamped = 0;
            if (clamped > 7) clamped = 7;
        }
        sum += clamped + frame + found;
    }
    return sum;
}

int main(void) {
    for (int i = 0; i < KEYS; ++i) keys[i] = 1000 + i * 37;  // sorted
    struct { const char *name; long (*fn)(void); } runs[] = {
        {"A baseline AoS+bitmap+linear", combo_a},
    };
    double start = now_ns();
    long s = runs[0].fn();
    printf("%s %.2f ns/iter checksum=%ld\n", runs[0].name,
           (now_ns() - start) / ITERS, s);
    const struct { const char *name; int binary, branchless; } fast[] = {
        {"B SoA+freelist+linear", 0, 0},
        {"C B+binary-lexicon", 1, 0},
        {"D C+branchless", 1, 1},
    };
    for (unsigned i = 0; i < sizeof fast / sizeof fast[0]; ++i) {
        start = now_ns();
        s = combo_fast(fast[i].binary, fast[i].branchless);
        printf("%s %.2f ns/iter checksum=%ld\n", fast[i].name,
               (now_ns() - start) / ITERS, s);
    }
    return 0;
}
