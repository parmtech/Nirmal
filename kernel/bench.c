// SPDX-License-Identifier: Apache-2.0
// Hosted single-core tick policy only. Times include recording the returned
// IDs. Interrupt delivery, context switching and task execution are excluded.
// Run a fresh process with the -O2 scheduler object, -O2 C, and no LTO.
#define _POSIX_C_SOURCE 200809L
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

extern int32_t nirmal_export_add(int32_t);
extern int32_t nirmal_export_step(int32_t);
extern int32_t nirmal_export_clock(int32_t);
extern int32_t nirmal_export_ticks(int32_t);

enum { TASKS = 8, PERIOD = 20, BATCH = 200000, WARMUPS = 2, SAMPLES = 9 };
_Static_assert(BATCH % PERIOD == 0, "samples must span whole rounds");
static const int32_t weights[TASKS + 1] = {0, 1, 2, 3, 4, 1, 2, 3, 4};
// Task 1 is executing at launch. Each tick returns the next ID.
static const int32_t expected[PERIOD] = {
    2, 2, 3, 3, 3, 4, 4, 4, 4, 5, 6, 6, 7, 7, 7, 8, 8, 8, 8, 1
};

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "scheduler benchmark line %d failed: %s\n", __LINE__, #expr); \
    exit(EXIT_FAILURE); \
} } while (0)

// Independent tick-only C baseline. External linkage keeps the ready set
// opaque to the compiler. Preserve the sleeper sweep and bounds guards
// even though the fixed workload keeps all eight tasks runnable.
struct policy {
    int32_t state[TASKS + 1], weight[TASKS + 1], delay[TASKS + 1], used[TASKS + 1];
    int32_t count, current, last, budget, clock, sleeping;
} reference;

__attribute__((noinline))
int32_t c_step(int32_t event) {
    struct policy *p = &reference;
    if (event != 1 || p->clock >= 1000000000) return -1;
    if ((unsigned)p->count > TASKS || (unsigned)p->current > TASKS ||
        (unsigned)p->last > TASKS) __builtin_trap();
    ++p->clock;
    int32_t *used = &p->used[p->current];
    if (__builtin_add_overflow(*used, 1, used)) __builtin_trap();
    if (p->sleeping > 0) {
        for (int32_t i = 1; i <= p->count; ++i) {
            if (p->state[i] != 2) continue;
            if (__builtin_sub_overflow(p->delay[i], 1, &p->delay[i])) __builtin_trap();
            if (p->delay[i] == 0) {
                p->state[i] = 1;
                if (__builtin_sub_overflow(p->sleeping, 1, &p->sleeping)) __builtin_trap();
            }
        }
    }
    if (p->budget > 1) {
        --p->budget;
        return p->current;
    }
    int32_t id = p->last;
    for (int32_t remaining = p->count; remaining > 0; --remaining) {
        id = id >= p->count ? 1 : id + 1;
        if (p->state[id] == 1) {
            p->last = p->current = id;
            p->budget = p->weight[id];
            return id;
        }
    }
    p->current = p->budget = 0;
    return 0;
}

static uint64_t now_ns(void) {
    struct timespec t;
    CHECK(clock_gettime(CLOCK_MONOTONIC, &t) == 0);
    return (uint64_t)t.tv_sec * UINT64_C(1000000000) + (uint64_t)t.tv_nsec;
}

typedef int32_t (*step_fn)(int32_t);
static int32_t trace[BATCH];

// Feed both functions through the same call site. Validate every returned ID
// and compute a rolling checksum outside the timed interval.
__attribute__((noinline))
static uint64_t measure(step_fn step, uint64_t *checksum) {
    uint64_t begin = now_ns();
    for (int i = 0; i < BATCH; ++i) trace[i] = step(1);
    uint64_t end = now_ns();
    CHECK(end > begin);
    uint64_t hash = 0;
    for (int i = 0; i < BATCH; ++i) {
        CHECK(trace[i] == expected[i % PERIOD]);
        hash = hash * 131 + (uint32_t)trace[i];
    }
    *checksum = hash;
    return end - begin;
}

static void check_accounting(int32_t total) {
    CHECK(nirmal_export_clock(0) == total && reference.clock == total);
    for (int32_t id = 0; id <= TASKS; ++id) {
        int32_t ticks = total / PERIOD * weights[id];
        CHECK(nirmal_export_ticks(id) == ticks && reference.used[id] == ticks);
    }
}

static int compare(const void *a, const void *b) {
    uint64_t x = *(const uint64_t *)a, y = *(const uint64_t *)b;
    return (x > y) - (x < y);
}

int main(void) {
    reference.count = TASKS;
    for (int32_t id = 1; id <= TASKS; ++id) {
        CHECK(nirmal_export_add(weights[id]) == id);
        reference.state[id] = 1;
        reference.weight[id] = weights[id];
    }
    CHECK(nirmal_export_step(0) == 1);
    reference.last = reference.current = reference.budget = 1;
    check_accounting(0);
    step_fn steps[2] = {nirmal_export_step, c_step};
    const char *names[2] = {"nirmal", "c"};
    uint64_t samples[2][SAMPLES];
    puts("batch,position,policy,ticks,elapsed_ns,ns_per_tick,checksum");
    for (int pair = 0; pair < WARMUPS + SAMPLES; ++pair) {
        uint64_t checksums[2];
        for (int position = 0; position < 2; ++position) {
            int policy = (pair + position) % 2;
            uint64_t elapsed = measure(steps[policy], &checksums[policy]);
            int sample = pair - WARMUPS;
            if (sample < 0) continue;
            samples[policy][sample] = elapsed;
            printf("%d,%d,%s,%d,%" PRIu64 ",%.6f,%" PRIu64 "\n",
                   sample + 1, position + 1, names[policy], BATCH, elapsed,
                   (double)elapsed / BATCH, checksums[policy]);
        }
        CHECK(checksums[0] == checksums[1]);
        check_accounting((pair + 1) * BATCH);
    }
    for (int policy = 0; policy < 2; ++policy)
        qsort(samples[policy], SAMPLES, sizeof(uint64_t), compare);
    const char *prefix = getenv("GITHUB_ACTIONS") ? "::notice title=Scheduler tick policy::" : "";
    fprintf(stderr, "%sHosted policy median over %d x %d ticks, Nirmal %.3f ns/tick, C %.3f ns/tick\n",
            prefix, SAMPLES, BATCH, (double)samples[0][SAMPLES / 2] / BATCH,
            (double)samples[1][SAMPLES / 2] / BATCH);
    return 0;
}
