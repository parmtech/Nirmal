// SPDX-License-Identifier: Apache-2.0
// Scattered alloc/free pattern: the drain pattern favoured the
// bitmap hint; this is the honest hard case. Random alloc/free
// mix keeping ~50% occupancy, 2M ops, same for every variant.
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
enum { FIRST = 512, LIMIT = 32768, FRAMES = LIMIT - FIRST, OPS = 2000000 };
static int32_t held[FRAMES];
static int held_n;

// i32 free-list
static int32_t a_state[LIMIT], a_head;
static int alloc_a(void) {
    if (a_head < 0) return -1;
    int f = a_head; a_head = a_state[f]; a_state[f] = -2; return f;
}
static void free_a(int f) { a_state[f] = a_head; a_head = f; }
// bitmap + hint
static uint64_t c_bits[LIMIT / 64];
static int c_hint;
static int alloc_c(void) {
    for (int k = 0; k < LIMIT / 64; ++k) {
        int w = (c_hint + k) % (LIMIT / 64);
        if (c_bits[w] == ~0ULL) continue;
        int b = __builtin_ctzll(~c_bits[w]);
        c_bits[w] |= 1ULL << b;
        c_hint = w;
        return w * 64 + b;
    }
    return -1;
}
static void free_c(int f) {
    c_bits[f / 64] &= ~(1ULL << (f % 64));
    if (f / 64 < c_hint) c_hint = f / 64;
}
// bitmap + hint + per-CPU cache stack of 64 (combination):
// hot path is a tiny stack, bitmap touched only on refill/drain.
static int cache_stack[64], cache_n;
static int alloc_combo(void) {
    if (cache_n > 0) return cache_stack[--cache_n];
    for (int i = 0; i < 64; ++i) {
        int f = alloc_c();
        if (f < 0) break;
        cache_stack[cache_n++] = f;
    }
    return cache_n > 0 ? cache_stack[--cache_n] : -1;
}
static void free_combo(int f) {
    if (cache_n < 64) { cache_stack[cache_n++] = f; return; }
    free_c(f);
}

static void run(const char *name, int (*alloc)(void), void (*release)(int),
                const char *mem) {
    held_n = 0;
    rng_state = 777;
    // Pre-fill half occupancy.
    for (int i = 0; i < FRAMES / 2; ++i) held[held_n++] = alloc();
    long sum = 0;
    double start = now_ns();
    for (int op = 0; op < OPS; ++op) {
        if ((rnd() & 1) && held_n < FRAMES) {
            int f = alloc();
            if (f >= 0) { held[held_n++] = f; sum += f; }
        } else if (held_n > 0) {
            int idx = rnd() % held_n;
            release(held[idx]);
            held[idx] = held[--held_n];
        }
    }
    printf("%s scattered %.3f ns/op state=%s checksum=%ld held=%d\n",
           name, (now_ns() - start) / OPS, mem, sum, held_n);
    while (held_n > 0) release(held[--held_n]);
}
int main(void) {
    a_head = -1;
    for (int f = FIRST; f < LIMIT; ++f) { a_state[f] = a_head; a_head = f; }
    run("A i32-freelist", alloc_a, free_a, "128KiB");
    for (int w = 0; w < FIRST / 64; ++w) c_bits[w] = ~0ULL;
    c_hint = FIRST / 64;
    run("C bitmap+hint", alloc_c, free_c, "4KiB");
    memset(c_bits, 0, sizeof c_bits);
    for (int w = 0; w < FIRST / 64; ++w) c_bits[w] = ~0ULL;
    c_hint = FIRST / 64;
    cache_n = 0;
    run("F bitmap+hint+cache64", alloc_combo, free_combo, "4KiB+256B");
    return 0;
}
