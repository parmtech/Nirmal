// SPDX-License-Identifier: Apache-2.0
// Bee waggle dance work-stealing advertisement vs random stealing
// and vs polling all queues. Idle CPU picks a victim: bees
// advertise queue quality proportional to dance duration, so
// stealers sample victims weighted by advertised load with only
// a cached advertisement table (no polling every queue).
// Model: 8 CPUs, skewed queues, 200k steal attempts; metric =
// successful steals and probes per success.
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
enum { CPUS = 8, ATTEMPTS = 200000 };
static int queue_len[CPUS];

static void setup(void) {
    // Skew: two hot queues, rest near empty; total work fixed.
    int lens[CPUS] = {64, 48, 4, 2, 1, 0, 0, 1};
    memcpy(queue_len, lens, sizeof lens);
}
static void run(const char *name, int mode) {
    setup();
    rng_state = 31337;
    long probes = 0, success = 0;
    int advertise[CPUS];
    for (int i = 0; i < CPUS; ++i) advertise[i] = queue_len[i];
    for (int a = 0; a < ATTEMPTS; ++a) {
        int victim = -1;
        if (mode == 0) {  // random victim, one probe
            victim = rnd() % CPUS;
            probes++;
        } else if (mode == 1) {  // poll all, pick max
            victim = 0;
            for (int i = 0; i < CPUS; ++i) {
                probes++;
                if (queue_len[i] > queue_len[victim]) victim = i;
            }
        } else {  // waggle: weighted sample from cached advertisement
            int total = 0;
            for (int i = 0; i < CPUS; ++i) total += advertise[i] + 1;
            int pick = rnd() % total;
            victim = 0;
            while (pick > advertise[victim]) {
                pick -= advertise[victim] + 1;
                victim++;
            }
            probes++;
            if ((a & 63) == 0)  // refresh advertisement rarely
                for (int i = 0; i < CPUS; ++i) advertise[i] = queue_len[i];
        }
        if (queue_len[victim] > 0) {
            queue_len[victim]--;
            success++;
            // Work arrives back on hot queues to keep skew.
            queue_len[rnd() % 2]++;
        }
    }
    printf("%s success=%ld probes=%ld probes/success=%.3f\n",
           name, success, probes,
           success ? (double)probes / (double)success : 0.0);
}
int main(void) {
    run("random-steal", 0);
    run("poll-all", 1);
    run("bee-waggle", 2);
    return 0;
}
