// SPDX-License-Identifier: Apache-2.0
// Kernel principles measured to the hardware limit, not ours:
// cache locality (SoA vs AoS), branchless vs branchy, arena vs
// malloc, zero-copy vs copy, SIMD scan vs scalar. Lock-free and
// work-stealing numbers live in spinlock/annealing docs; this file
// covers the single-core principles. Hosted, -march=native.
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
static uint64_t rng_state = 42;
static uint32_t rnd(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)rng_state;
}

// Cache locality: sum one field of 1M task records, AoS vs SoA.
enum { N = 1000000, REPS = 20 };
struct task_aos { int weight, state, wait, used, cpu, pad[3]; };
static struct task_aos aos[N];
static int soa_weight[N];
static long sum_aos(void) {
    long s = 0;
    for (int r = 0; r < REPS; ++r)
        for (int i = 0; i < N; ++i) s += aos[i].weight;
    return s;
}
static long sum_soa(void) {
    long s = 0;
    for (int r = 0; r < REPS; ++r)
        for (int i = 0; i < N; ++i) s += soa_weight[i];
    return s;
}

// Branchless vs branchy clamp of random values to [0,100].
static int values[N];
static long clamp_branchy(void) {
    long s = 0;
    for (int r = 0; r < REPS; ++r)
        for (int i = 0; i < N; ++i) {
            int v = values[i];
            if (v < 0) v = 0;
            if (v > 100) v = 100;
            s += v;
        }
    return s;
}
static long clamp_branchless(void) {
    long s = 0;
    for (int r = 0; r < REPS; ++r)
        for (int i = 0; i < N; ++i) {
            int v = values[i];
            v = v < 0 ? 0 : v;
            v = v > 100 ? 100 : v;
            s += v;
        }
    return s;
}

// Arena vs malloc: 1M small allocations, touch, free all.
static long arena_alloc(void) {
    static uint8_t arena[64 * 1024 * 1024];
    long s = 0;
    for (int r = 0; r < 5; ++r) {
        size_t at = 0;
        for (int i = 0; i < N; ++i) {
            uint8_t *p = arena + at;
            at += 64;
            p[0] = (uint8_t)i;
            s += p[0];
        }
    }
    return s;
}
static long malloc_alloc(void) {
    long s = 0;
    static void *ptrs[N];
    for (int r = 0; r < 5; ++r) {
        for (int i = 0; i < N; ++i) {
            ptrs[i] = malloc(64);
            ((uint8_t *)ptrs[i])[0] = (uint8_t)i;
            s += ((uint8_t *)ptrs[i])[0];
        }
        for (int i = 0; i < N; ++i) free(ptrs[i]);
    }
    return s;
}

// Zero-copy vs copy: pass 4 KiB page through 4 layers.
static uint8_t page[4096], layer_buf[4][4096];
static long copy_layers(void) {
    long s = 0;
    for (int r = 0; r < 200000; ++r) {
        memcpy(layer_buf[0], page, 4096);
        memcpy(layer_buf[1], layer_buf[0], 4096);
        memcpy(layer_buf[2], layer_buf[1], 4096);
        memcpy(layer_buf[3], layer_buf[2], 4096);
        s += layer_buf[3][r & 4095];
    }
    return s;
}
static long zero_copy_layers(void) {
    long s = 0;
    for (int r = 0; r < 200000; ++r) {
        const uint8_t *p = page;  // descriptor passes, bytes stay
        s += p[r & 4095];
    }
    return s;
}

// SIMD vs scalar scan: find byte in 1 MiB (memchr is SIMD).
static uint8_t hay[1024 * 1024];
static long scan_scalar(void) {
    long found = 0;
    for (int r = 0; r < 200; ++r)
        for (int i = 0; i < (int)sizeof hay; ++i)
            if (hay[i] == 0xab) { found += i; break; }
    return found;
}
static long scan_simd(void) {
    long found = 0;
    for (int r = 0; r < 200; ++r) {
        const uint8_t *p = memchr(hay, 0xab, sizeof hay);
        if (p) found += p - hay;
    }
    return found;
}

static void report(const char *name, long (*fn)(void), double scale) {
    double start = now_ns();
    long s = fn();
    printf("%s %.2f ns/op checksum=%ld\n", name,
           (now_ns() - start) / scale, s);
}

int main(void) {
    rng_state = 1234;
    for (int i = 0; i < N; ++i) {
        aos[i].weight = soa_weight[i] = (int)(rnd() % 8);
        values[i] = (int)(rnd() % 300) - 100;
    }
    memset(page, 7, sizeof page);
    memset(hay, 1, sizeof hay);
    hay[sizeof hay - 1] = 0xab;
    report("aos-field-sum", sum_aos, (double)N * REPS);
    report("soa-field-sum", sum_soa, (double)N * REPS);
    report("clamp-branchy", clamp_branchy, (double)N * REPS);
    report("clamp-branchless", clamp_branchless, (double)N * REPS);
    report("arena-alloc", arena_alloc, (double)N * 5);
    report("malloc-alloc", malloc_alloc, (double)N * 5);
    report("copy-4-layers", copy_layers, 200000);
    report("zero-copy-4-layers", zero_copy_layers, 200000);
    report("scan-scalar", scan_scalar, 200);
    report("scan-simd-memchr", scan_simd, 200);
    return 0;
}
