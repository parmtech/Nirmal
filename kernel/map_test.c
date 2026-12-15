// SPDX-License-Identifier: Apache-2.0
// Hosted fixtures for the same decoder linked into the freestanding image.
#include "map.h"

#include <assert.h>
#include <stdio.h>
#include <string.h>

enum { INFO = 0x9501, MAP = 0x9001, FIRST = BOOT_RESERVED_BYTES / FRAME_BYTES };
static uint8_t low[BOOT_RESERVED_BYTES];
static uint8_t accepted[FRAME_LIMIT];
static uint32_t end;
static int32_t calls, last, reject_at;

int32_t nirmal_export_offer(int32_t frame) {
    assert(frame >= FIRST && frame < FRAME_LIMIT);
    assert(frame > last && !accepted[frame]);
    ++calls;
    last = frame;
    if (frame == reject_at) return 0;
    accepted[frame] = 1;
    return 1;
}

static void write32(uint32_t pos, uint32_t value) {
    for (unsigned i = 0; i < 4; ++i) low[pos + i] = (uint8_t)(value >> (8 * i));
}

static void write64(uint32_t pos, uint64_t value) {
    write32(pos, (uint32_t)value);
    write32(pos + 4, (uint32_t)(value >> 32));
}

static void setup(void) {
    memset(low, 0, sizeof low);
    memset(accepted, 0, sizeof accepted);
    last = calls = 0;
    reject_at = -1;
    end = MAP;
    write32(INFO, 0x24f);
    write32(INFO + 16, 0x130000);
    write32(INFO + 64, 0x130010);
    memcpy(low + 0x130000, "test", 5);
    memcpy(low + 0x130010, "qemu", 5);
    write32(INFO + 48, MAP);
}

static void record(uint64_t start, uint64_t length, uint32_t type, uint32_t extra) {
    write32(end, 20 + extra);
    write64(end + 4, start);
    write64(end + 12, length);
    write32(end + 20, type);
    memset(low + end + 24, 0xa5, extra);
    end += 24 + extra;
    write32(INFO + 44, end - MAP);
}

static void invalid(int32_t error) {
    assert(seed_memory(low, INFO) == error);
    assert(calls == 0);
}

static void real_shape(void) {
    setup();
    record(0, 0x9fc00, 1, 0);
    record(0x9fc00, 0x400, 2, 0);
    record(0x100000, 63 * 1024 * 1024 - 128 * 1024, 1, 0);
    record(0x3fe0000, 128 * 1024, 2, 0);
    record(0xfffc0000, 0x40000, 2, 0);
    record(UINT64_C(1) << 32, UINT64_C(1) << 32, 1, 0);
    assert(seed_memory(low, INFO) == 16384 - 32 - FIRST);
    assert(accepted[FIRST] && last == 16384 - 33);

    setup();
    record(0, UINT64_C(1) << 40, 1, 0);
    assert(seed_memory(low, INFO) == FRAME_LIMIT - FIRST);
    assert(last == FRAME_LIMIT - 1);
}

static void rounding_and_precedence(void) {
    const uint32_t base = BOOT_RESERVED_BYTES, page = FRAME_BYTES;
    setup();
    record(base + page * 2 - 1, 1, 3, 3);  // Veto page 1, even through duplicate RAM.
    record(base + page / 2, page * 5, 1, 1);
    record(base, page / 2, 1, 0);
    record(base + page, page * 3, 1, 0);
    record(base + page * 3, 1, 99, 0);     // Unknown type vetoes page 3.
    record(base + page * 4, 0, 2, 0);
    record(base + page * 5 + page / 2 + 1, page, 1, 0); // One-byte hole.
    assert(seed_memory(low, INFO) == 3);
    assert(accepted[FIRST] && accepted[FIRST + 2] && accepted[FIRST + 4]);

    setup();
    record(base, 3 * page, 1, 0);
    record(base + 4 * page, 3 * page, 1, 0);
    // One reservation crosses a gap and vetoes parts of both usable regions.
    record(base + 2 * page - 1, 2 * page + 2, 2, 0);
    assert(seed_memory(low, INFO) == 3);
    assert(accepted[FIRST] && accepted[FIRST + 5] && accepted[FIRST + 6]);

    setup();
    record(0, base + page - 1, 1, 0);
    record(base + 2 * page + 1, page, 1, 0);
    record((uint64_t)FRAME_LIMIT * page, page, 1, 0);
    invalid(MAP_EMPTY);

    setup();
    record(base, 3 * page, 1, 0);
    reject_at = FIRST + 1;
    assert(seed_memory(low, INFO) == MAP_OFFER_FAILED);
    assert(calls == 2 && accepted[FIRST] && !accepted[FIRST + 1]);
}

static void malformed(void) {
    setup();
    assert(seed_memory(NULL, INFO) == MAP_BAD_INFO);
    assert(seed_memory(low, 0) == MAP_BAD_INFO);
    assert(seed_memory(low, UINT32_MAX) == MAP_BAD_INFO);
    assert(seed_memory(low, BOOT_RESERVED_BYTES - 87) == MAP_BAD_INFO);
    invalid(MAP_BAD_INFO);
    record(BOOT_RESERVED_BYTES, FRAME_BYTES, 1, 0);
    write32(INFO, 0);
    invalid(MAP_BAD_INFO);
    write32(INFO, 0x24f | (1 << 5));
    invalid(MAP_BAD_INFO);
    write32(INFO, 0x24f);
    write32(INFO + 20, 1);
    invalid(MAP_BAD_INFO);
    write32(INFO + 20, 0);
    write32(INFO + 16, 0);
    invalid(MAP_BAD_INFO);
    write32(INFO + 16, 0x130000);
    write32(INFO + 64, BOOT_RESERVED_BYTES - 1);
    low[BOOT_RESERVED_BYTES - 1] = 'X';
    invalid(MAP_BAD_INFO);
    write32(INFO + 64, 0x130010);
    write32(INFO + 48, UINT32_MAX - 1);
    invalid(MAP_BAD_INFO);
    write32(INFO + 48, INFO);
    invalid(MAP_BAD_INFO);
    write32(INFO + 48, MAP);
    write32(INFO + 44, UINT32_MAX);
    invalid(MAP_BAD_INFO);

    // Every truncated suffix after the first valid record must be atomic.
    record(BOOT_RESERVED_BYTES + FRAME_BYTES, FRAME_BYTES, 1, 4);
    for (uint32_t bytes = 25; bytes < end - MAP; ++bytes) {
        write32(INFO + 44, bytes);
        invalid(MAP_BAD_RECORD);
    }
    write32(INFO + 44, end - MAP);
    write32(MAP + 24, UINT32_MAX);
    invalid(MAP_BAD_RECORD);
    write32(MAP + 24, 19);
    invalid(MAP_BAD_RECORD);
    write32(MAP + 24, 24);
    write64(MAP + 28, UINT64_MAX - 15);
    invalid(MAP_BAD_RECORD);

    setup();
    end = 0x10000;
    // Move a long table away from the header.
    for (int i = 0; i <= MAP_MAX_RECORDS; ++i) {
        record(BOOT_RESERVED_BYTES, FRAME_BYTES, 1, 0);
    }
    write32(INFO + 48, 0x10000);
    write32(INFO + 44, end - 0x10000);
    invalid(MAP_BAD_RECORD);
    write32(INFO + 44, end - 0x10000 - 24);
    assert(seed_memory(low, INFO) == 1 && calls == 1);
}

static uint32_t sample(uint32_t limit) {
    static uint32_t state = 0x20261028;
    state = state * 1664525u + 1013904223u;
    return (state >> 8) % limit;
}

// Compare the interval algorithm to an independent byte-by-byte model.
// A byte is eligible only when RAM covers it and no reservation touches it.
static void overlapping_maps(void) {
    enum { SIZE = 12 * FRAME_BYTES };
    uint8_t bytes[SIZE];
    for (int round = 0; round < 1024; ++round) {
        setup();
        memset(bytes, 0, sizeof bytes);
        for (int i = 0; i < 28; ++i) {
            uint32_t start = sample(SIZE);
            uint32_t len = sample(3 * FRAME_BYTES);
            uint32_t type = sample(4) ? 1 : 2;
            if (start + len > SIZE) len = SIZE - start;
            record(BOOT_RESERVED_BYTES + start, len, type, sample(7));
            for (uint32_t j = start; j < start + len; ++j) bytes[j] |= type;
        }
        int32_t got = seed_memory(low, INFO);
        int32_t want = 0;
        for (uint32_t j = 0; j < SIZE; j += FRAME_BYTES) {
            int full = 1;
            for (uint32_t k = j; k < j + FRAME_BYTES; ++k) full &= bytes[k] == 1;
            assert(full == accepted[FIRST + j / FRAME_BYTES]);
            want += full;
        }
        assert(got == (want ? want : MAP_EMPTY));
    }
}

int main(void) {
    real_shape();
    rounding_and_precedence();
    malformed();
    overlapping_maps();
    puts("Multiboot checks passed including 1024 maps compared byte by byte");
    return 0;
}
