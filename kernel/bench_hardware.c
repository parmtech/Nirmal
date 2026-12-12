// SPDX-License-Identifier: Apache-2.0
// Hardware targets used differently for speed: measure each
// mechanism before kernel adoption.
//  H1 software prefetch of next working set (other core model:
//     prefetch issued, independent work, then touch)
//  H2 non-temporal store for streaming zero (page clear)
//  H3 pause in spin loop (power + sibling throughput)
//  H4 rdtscp vs clock_gettime overhead
//  H5 SIMD compare for lexicon scan (AVX2)
//  H6 cache-line alignment / false sharing avoidance
#define _POSIX_C_SOURCE 200809L
#include <immintrin.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}
static uint8_t arena[64 * 16384];
static long touch(int task) {
    long s = 0;
    uint8_t *base = arena + task * 16384;
    for (int i = 0; i < 16384; i += 64) s += base[i];
    return s;
}
int main(void) {
    memset(arena, 3, sizeof arena);
    long sum = 0;
    double start = now_ns();
    for (int sw = 0; sw < 200000; ++sw) sum += touch((sw * 37) % 64);
    printf("H1 no-prefetch %.1f ns/switch checksum=%ld\n",
           (now_ns() - start) / 200000, sum);
    start = now_ns();
    for (int sw = 0; sw < 200000; ++sw) {
        int next = ((sw + 1) * 37) % 64;
        uint8_t *base = arena + next * 16384;
        for (int i = 0; i < 16384; i += 64) __builtin_prefetch(base + i, 0, 1);
        sum += touch((sw * 37) % 64);
    }
    printf("H1 prefetch-next %.1f ns/switch checksum=%ld\n",
           (now_ns() - start) / 200000, sum);
    // H2 page clear: memset vs non-temporal stores.
    static uint8_t page[4096] __attribute__((aligned(64)));
    start = now_ns();
    for (int i = 0; i < 200000; ++i) memset(page, 0, sizeof page);
    printf("H2 memset clear %.1f ns/page sum=%d\n",
           (now_ns() - start) / 200000, page[0]);
    start = now_ns();
    for (int i = 0; i < 200000; ++i) {
        __m256i zero = _mm256_setzero_si256();
        for (int off = 0; off < 4096; off += 32)
            _mm256_stream_si256((__m256i *)(page + off), zero);
        _mm_sfence();
    }
    printf("H2 NT-store clear %.1f ns/page sum=%d\n",
           (now_ns() - start) / 200000, page[0]);
    // H4 timer overhead.
    start = now_ns();
    long acc = 0;
    for (int i = 0; i < 1000000; ++i) {
        unsigned aux;
        acc += __builtin_ia32_rdtscp(&aux);
    }
    printf("H4 rdtscp %.2f ns/read acc=%ld\n", (now_ns() - start) / 1000000, acc);
    start = now_ns();
    for (int i = 0; i < 1000000; ++i) {
        struct timespec t;
        clock_gettime(CLOCK_MONOTONIC, &t);
        acc += t.tv_nsec;
    }
    printf("H4 clock_gettime %.2f ns/read acc=%ld\n",
           (now_ns() - start) / 1000000, acc);
    // H5 lexicon scan scalar vs AVX2 first-byte filter.
    static char lexicon[8192];
    memset(lexicon, 'x', sizeof lexicon);
    lexicon[7000] = 'y';
    start = now_ns();
    long found = 0;
    for (int r = 0; r < 200000; ++r)
        for (int i = 0; i < 8192; ++i)
            if (lexicon[i] == 'y') { found += i; break; }
    printf("H5 scalar scan %.1f ns/scan found=%ld\n",
           (now_ns() - start) / 200000, found);
    start = now_ns();
    found = 0;
    for (int r = 0; r < 200000; ++r) {
        __m256i needle = _mm256_set1_epi8('y');
        for (int i = 0; i < 8192; i += 32) {
            __m256i chunk = _mm256_loadu_si256((__m256i *)(lexicon + i));
            unsigned mask = _mm256_movemask_epi8(_mm256_cmpeq_epi8(chunk, needle));
            if (mask) { found += i + __builtin_ctz(mask); break; }
        }
    }
    printf("H5 AVX2 scan %.1f ns/scan found=%ld\n",
           (now_ns() - start) / 200000, found);
    return 0;
}
