// SPDX-License-Identifier: Apache-2.0
// Link the same two queue objects as the guest. The oracle shifts a flat
// list on every removal, so it has no ring cursors or wraparound arithmetic.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int32_t op(int32_t);
extern op nirmal_export_push0, nirmal_export_pop0, nirmal_export_count0, nirmal_export_share0;
extern op nirmal_export_push1, nirmal_export_pop1, nirmal_export_count1, nirmal_export_share1;
static const struct {
    op *push, *pop, *count, *share;
} queue[] = {
    {nirmal_export_push0, nirmal_export_pop0, nirmal_export_count0, nirmal_export_share0},
    {nirmal_export_push1, nirmal_export_pop1, nirmal_export_count1, nirmal_export_share1}
};

enum { LIMIT = 8, TRIALS = 16, STEPS = 8192 };
static int trial, step;
static struct {
    int ids[LIMIT], size;
} model[2];

#define CHECK(cond) do {                                                     \
    if (!(cond)) {                                                           \
        fprintf(stderr, "queues trial %d step %d line %d: %s\n",             \
                trial, step, __LINE__, #cond);                               \
        exit(1);                                                             \
    }                                                                        \
} while (0)

static void sizes(void) {
    for (int q = 0; q < 2; ++q) CHECK(queue[q].count(0) == model[q].size);
}

static void push(int q, int id) {
    int n = model[q].size;
    CHECK(n < LIMIT && id >= 1 && id <= LIMIT);
    CHECK(queue[q].push(id) == 1);
    model[q].ids[n] = id;
    ++model[q].size;
    sizes();
}

static int pop(int q) {
    int id = queue[q].pop(0);
    int *ids = model[q].ids;
    CHECK(id == (model[q].size ? ids[0] : 0));
    if (id) {
        --model[q].size;
        memmove(ids, ids + 1, model[q].size * sizeof *ids);
    }
    sizes();
    return id;
}

static int share(int q, int peer) {
    int local = model[q].size, moves = 0;
    while (local - moves > peer + moves + 1) ++moves;
    CHECK(queue[q].share(peer) == moves);
    return moves;
}

static void boundaries(void) {
    const int bad[] = {INT32_MIN, -1, LIMIT + 1, INT32_MAX};
    // Leave the first queue full while exercising the second, including
    // its ability to accept independently all eight of the same IDs.
    for (int q = 0; q < 2; ++q) {
        CHECK(pop(q) == 0);
        for (int n = 0; n <= LIMIT; ++n) {
            if (n) push(q, n);
            for (int peer = 0; peer <= LIMIT; ++peer) share(q, peer);
            for (unsigned i = 0; i < sizeof bad / sizeof *bad; ++i) {
                CHECK(queue[q].push(bad[i]) == -1);
                CHECK(queue[q].share(bad[i]) == -1);
                CHECK(queue[q].count(bad[i]) == -1);
                CHECK(queue[q].pop(bad[i]) == -1);
            }
            CHECK(queue[q].push(0) == -1);
            CHECK(queue[q].count(1) == -1 && queue[q].pop(1) == -1);
            sizes();
            // Advance the head more than twice around the ring at each size.
            if (!n) continue;
            for (int i = 0; i < 2 * LIMIT + 1; ++i) {
                CHECK(queue[q].push(model[q].ids[i % n]) == -1);
                push(q, pop(q));
            }
        }
    }
    for (int i = 0; i < LIMIT; ++i) {
        pop(1);
        pop(0);
    }
}

static uint32_t seed;
static uint32_t random_word(void) {
    seed ^= seed << 13;
    seed ^= seed >> 17;
    seed ^= seed << 5;
    return seed;
}

static void transfers(void) {
    step = 0;
    seed = UINT32_C(0x3a5c924d) ^ (uint32_t)trial;
    for (int id = 1; id <= LIMIT; ++id) push(trial % 2, id);
    for (step = 1; step <= STEPS; ++step) {
        int q = random_word() % 2, other = 1 - q;
        int moves = share(q, model[other].size);
        switch (random_word() % 4) {
        case 0:
            for (int i = 0; i < moves; ++i) push(other, pop(q));
            break;
        case 1:
            if (model[q].size) push(other, pop(q));
            else CHECK(pop(q) == 0);
            break;
        case 2:
            if (model[q].size) push(q, pop(q));
            break;
        case 3:
            if (model[q].size) {
                int index = random_word() % model[q].size;
                CHECK(queue[q].push(model[q].ids[index]) == -1);
            }
            break;
        }
        sizes();
        CHECK(model[0].size + model[1].size == LIMIT);
    }
    // Drain real queues and account for every ID exactly once across CPUs.
    unsigned seen = 0;
    for (int q = 0; q < 2; ++q) {
        int id;
        while ((id = pop(q))) {
            CHECK(!(seen & (1u << id)));
            seen |= 1u << id;
        }
    }
    CHECK(seen == (2u << LIMIT) - 2u);
}

int main(void) {
    boundaries();
    for (trial = 1; trial <= TRIALS; ++trial) transfers();
    printf("queues PASS (isolation, wrap, rejection, share, exact ownership, %d randomized steps)\n",
           TRIALS * STEPS);
    return 0;
}
