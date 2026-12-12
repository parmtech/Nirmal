// SPDX-License-Identifier: Apache-2.0
// Immune negative selection for syscall anomaly detection.
// Self = legitimate syscall sequences (sliding 3-grams over the
// shell's normal services). Detectors are random 3-grams that do
// NOT match self; a sequence matching a detector is flagged.
// Measure: detection of injected anomalous sequences vs false
// positives on held-out legitimate sequences, detector count
// sweep. Classical simulation of the biological pattern.
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static uint64_t rng_state;
static uint32_t rnd(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)rng_state;
}
enum { SERVICES = 9, SELF_MAX = 512, DET_MAX = 4096, SEQ = 20000 };
// Normal shell behaviour: weighted transitions between services.
static int next_service(int cur) {
    static const int trans[SERVICES][4] = {
        {4, 5, 1, 7}, {4, 8, 5, 1}, {3, 4, 1, 8}, {4, 5, 1, 7},
        {1, 5, 4, 8}, {4, 1, 7, 5}, {4, 1, 5, 8}, {4, 5, 1, 3},
        {4, 5, 1, 7},
    };
    return trans[cur][rnd() % 4];
}
static int gen_sequence(int *out, int n, int anomalous) {
    int cur = 1 + rnd() % SERVICES;
    for (int i = 0; i < n; ++i) {
        out[i] = cur;
        cur = anomalous && rnd() % 3 == 0
                  ? 1 + rnd() % SERVICES  // random jump: anomaly
                  : next_service(cur - 1);
    }
    return n;
}
static uint32_t gram(const int *s, int i) {
    return (uint32_t)(s[i] * 100 + s[i + 1] * 10 + s[i + 2]);
}
int main(void) {
    static uint32_t self[SELF_MAX];
    int self_n = 0;
    rng_state = 111;
    for (int seq = 0; seq < 200; ++seq) {
        int s[64];
        gen_sequence(s, 64, 0);
        for (int i = 0; i + 2 < 64; ++i) {
            uint32_t g = gram(s, i);
            int seen = 0;
            for (int j = 0; j < self_n; ++j) if (self[j] == g) seen = 1;
            if (!seen && self_n < SELF_MAX) self[self_n++] = g;
        }
    }
    printf("self 3-grams=%d of %d possible\n", self_n, SERVICES * SERVICES * SERVICES);
    const int det_counts[] = {64, 256, 1024, 4096};
    for (unsigned k = 0; k < sizeof det_counts / sizeof det_counts[0]; ++k) {
        static uint32_t det[DET_MAX];
        int det_n = 0;
        rng_state = 222 + k;
        while (det_n < det_counts[k]) {
            uint32_t g = (1 + rnd() % SERVICES) * 100 +
                         (1 + rnd() % SERVICES) * 10 + (1 + rnd() % SERVICES);
            int is_self = 0;
            for (int j = 0; j < self_n; ++j) if (self[j] == g) is_self = 1;
            if (!is_self) det[det_n++] = g;
        }
        long fp = 0, tp = 0, normal = 0, anomalous = 0;
        rng_state = 333;
        for (int seq = 0; seq < SEQ; ++seq) {
            int s[32];
            int anom = seq & 1;
            gen_sequence(s, 32, anom);
            int flagged = 0;
            for (int i = 0; i + 2 < 32 && !flagged; ++i) {
                uint32_t g = gram(s, i);
                for (int j = 0; j < det_n; ++j)
                    if (det[j] == g) { flagged = 1; break; }
            }
            if (anom) { anomalous++; tp += flagged; }
            else { normal++; fp += flagged; }
        }
        printf("detectors=%d detection=%.1f%% false-positive=%.2f%%\n",
               det_counts[k], 100.0 * tp / anomalous, 100.0 * fp / normal);
    }
    return 0;
}
