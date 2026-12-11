// SPDX-License-Identifier: Apache-2.0
// Hosted tests link against the same Nirmal object used for early boot.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern int32_t nirmal_entry(void);
extern int32_t nirmal_export_offer(int32_t frame);
extern int32_t nirmal_export_release(int32_t frame);
extern int32_t nirmal_export_count(int32_t unused);

#define CHECK(expr) do {                                                     \
    if (!(expr)) {                                                           \
        fprintf(stderr, "frames_test line %d failed: %s\n", __LINE__, #expr); \
        exit(EXIT_FAILURE);                                                  \
    }                                                                        \
} while (0)

enum { FIRST = 512, LIMIT = 32768, STEPS = 100000 };
enum state { RESERVED, AVAILABLE, OWNED };

// The oracle tracks membership, independently of the allocator's list order.
static enum state model[LIMIT];
static int32_t available;

static void check_count(void) {
    CHECK(nirmal_export_count(0) == available);
}

static int32_t allocate(void) {
    int32_t frame = nirmal_entry();
    if (available == 0) {
        CHECK(frame == -1);
    } else {
        CHECK(frame >= FIRST && frame < LIMIT);
        CHECK(model[frame] == AVAILABLE);
        model[frame] = OWNED;
        --available;
    }
    check_count();
    return frame;
}

static void release(int32_t frame) {
    int owned = frame >= FIRST && frame < LIMIT && model[frame] == OWNED;
    CHECK(nirmal_export_release(frame) == owned);
    if (owned) {
        model[frame] = AVAILABLE;
        ++available;
    }
    check_count();
}

static uint32_t next_random(void) {
    static uint32_t x = UINT32_C(0xc137274a);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    return x;
}

static void drain_and_refill(int32_t capacity) {
    while (available > 0)
        allocate();
    CHECK(allocate() == -1);
    CHECK(allocate() == -1);
    for (int32_t f = FIRST; f < LIMIT; ++f) {
        if (model[f] == OWNED) {
            release(f);
            release(f);  // Double release must leave both the count and list intact.
        }
    }
    CHECK(available == capacity);
}

int main(int argc, char **argv) {
    const char *mode = argc > 1 ? argv[1] : "sparse";
    int full = strcmp(mode, "full") == 0;
    int empty = strcmp(mode, "empty") == 0;
    CHECK(argc <= 2 && (full || empty || strcmp(mode, "sparse") == 0));
    check_count();
    const int32_t invalid[] = {INT32_MIN, -1, 0, 1, FIRST - 1, LIMIT, INT32_MAX};
    for (size_t i = 0; i < sizeof invalid / sizeof invalid[0]; ++i) {
        CHECK(nirmal_export_offer(invalid[i]) == 0);
        release(invalid[i]);
    }
    if (empty) {
        CHECK(allocate() == -1);
        CHECK(nirmal_export_offer(FIRST) == 0);
        CHECK(allocate() == -1);
        puts("frames empty PASS");
        return EXIT_SUCCESS;
    }

    // Keep the extreme frame numbers, but omit both isolated and adjacent holes.
    for (int32_t f = FIRST; f < LIMIT; ++f) {
        if (!full && (f % 5 == 0 || (f >= 4096 && f < 8192)))
            continue;
        CHECK(nirmal_export_offer(f) == 1);
        model[f] = AVAILABLE;
        ++available;
        CHECK(nirmal_export_offer(f) == 0);
        release(f);  // Free, but never allocated.
    }
    const int32_t capacity = available;
    CHECK(model[FIRST] == AVAILABLE && model[LIMIT - 1] == AVAILABLE);
    CHECK(!full || capacity == LIMIT - FIRST);
    int32_t first = allocate();
    CHECK(nirmal_export_offer(first) == 0);
    CHECK(nirmal_export_offer(4096) == 0);  // A new frame in sparse mode.
    release(first);
    release(first);
    CHECK(allocate() == first);
    drain_and_refill(capacity);

    for (int step = 0; step < STEPS; ++step) {
        uint32_t action = next_random() % 10;
        int32_t f = (int32_t)(next_random() % LIMIT);
        if (action < 4) {
            allocate();
        } else if (action < 9) {
            release(f);
        } else {
            CHECK(nirmal_export_offer(f) == 0);
            check_count();
        }
    }
    drain_and_refill(capacity);
    printf("frames %s PASS (%d eligible, %d randomized operations)\n",
           mode, (int)capacity, STEPS);
    return EXIT_SUCCESS;
}
