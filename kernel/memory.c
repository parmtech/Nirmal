// SPDX-License-Identifier: Apache-2.0
// x86-64 bootstrap probe. One CPU, interrupts masked, no heap or hosted calls.
#include "map.h"

extern int32_t nirmal_entry(void);
extern int32_t nirmal_export_release(int32_t);
extern int32_t nirmal_export_count(int32_t);
extern int32_t nirmal_export_offer(int32_t);
extern volatile uint64_t window_pt[512];
extern int timer_probe(void);
extern int try_read(volatile uint64_t *);
extern int try_write(volatile uint64_t *);

static const uint8_t *const low = (const uint8_t *)(uintptr_t)0x200000;
static const uintptr_t window = 0x400000;
static volatile uint64_t *page(unsigned slot) {
    return (volatile uint64_t *)(window + slot * FRAME_BYTES);
}

static void put(char c) {
    uint8_t status;
    do {
        __asm__ volatile("inb %1,%0" : "=a"(status) : "d"((uint16_t)0x3fd));
    } while (!(status & 0x20));
    __asm__ volatile("outb %0,%1" :: "a"(c), "d"((uint16_t)0x3f8));
}
static void print(const char *s) {
    while (*s) put(*s++);
}
static void number(uint32_t n) {
    char buf[10];
    unsigned i = 0;
    do {
        buf[i++] = (char)('0' + n % 10);
        n /= 10;
    } while (n);
    while (i) put(buf[--i]);
}
static int failure(unsigned line) {
    print("K2_FAIL line=");
    number(line);
    put('\n');
    return 1;
}
#define REQUIRE(expr) do { if (!(expr)) return failure(__LINE__); } while (0)

static void update(unsigned slot, uint64_t pte) {
    window_pt[slot] = pte;
    __asm__ volatile("invlpg (%0)" :: "r"(page(slot)) : "memory");
}

// Slot numbers and frame numbers are reusable. A fresh generation keeps
// an old mapping from revoking the next owner's translation.
struct mapping {
    uint64_t generation;
    unsigned slot;
    int32_t frame;
};
static uint64_t current[2];
static uint64_t generation;

static struct mapping acquire(unsigned slot) {
    const struct mapping none = {0, 0, -1};
    if (slot >= 2 || window_pt[slot] || generation == UINT64_MAX) return none;
    int32_t frame = nirmal_entry();
    if (frame < BOOT_RESERVED_BYTES / FRAME_BYTES || frame >= FRAME_LIMIT) return none;
    update(slot, (uint64_t)frame * FRAME_BYTES | 3);
    for (unsigned i = 0; i < FRAME_BYTES / sizeof(uint64_t); ++i)
        page(slot)[i] = 0;
    current[slot] = ++generation;
    return (struct mapping){generation, slot, frame};
}

static int owns(struct mapping m) {
    return m.slot < 2 && m.generation && current[m.slot] == m.generation &&
           (window_pt[m.slot] & 1) && (int32_t)(window_pt[m.slot] >> 12) == m.frame;
}

static int protect(struct mapping m) {
    if (!owns(m)) return 0;
    update(m.slot, window_pt[m.slot] & ~UINT64_C(2));
    return 1;
}

static int release(struct mapping m) {
    if (!owns(m)) return 0;
    update(m.slot, 0);
    current[m.slot] = 0;
    return nirmal_export_release(m.frame);
}

int bad_map_probe(uint32_t info) {
    REQUIRE(seed_memory(low, info) == MAP_BAD_INFO);
    REQUIRE(nirmal_export_count(0) == 0 && nirmal_entry() == -1);
    print("NIRMAL_BAD_MAP_REJECTED\n");
    return 0;
}

// Drain every frame into an independent bitset and check uniqueness,
// exhaustion, the reserved lower boundary and exact recovery of the count.
static uint8_t seen[FRAME_LIMIT / 8];
static int drain(int32_t count) {
    for (int32_t i = 0; i < count; ++i) {
        int32_t f = nirmal_entry();
        REQUIRE(f >= BOOT_RESERVED_BYTES / FRAME_BYTES && f < FRAME_LIMIT);
        uint8_t mask = (uint8_t)(1u << (f & 7));
        REQUIRE(!(seen[f / 8] & mask));
        seen[f / 8] |= mask;
    }
    REQUIRE(nirmal_entry() == -1 && nirmal_export_count(0) == 0);
    for (int32_t f = 0; f < FRAME_LIMIT; ++f) {
        if (seen[f / 8] & (1u << (f & 7))) REQUIRE(nirmal_export_release(f));
    }
    REQUIRE(nirmal_export_count(0) == count);
    return 0;
}

int memory_probe(uint32_t info) {
    REQUIRE(nirmal_export_count(0) == 0);
    int32_t count = seed_memory(low, info);
    if (count < 2) {
        print("K2_MAP_ERROR code=");
        number(count < 0 ? (uint32_t)-count : 0);
        put('\n');
        return 1;
    }
    REQUIRE(nirmal_export_count(0) == count);
    REQUIRE(!nirmal_export_release(0) && !nirmal_export_release(511));
    REQUIRE(!drain(count));
    struct mapping a = acquire(0);
    struct mapping b = acquire(1);
    REQUIRE(owns(a) && owns(b) && a.frame != b.frame);
    REQUIRE(!acquire(0).generation && !acquire(2).generation);
    REQUIRE(nirmal_export_count(0) == count - 2 && !nirmal_export_offer(a.frame));
    volatile uint64_t *p = page(0), *q = page(1);
    p[0] = 0x1122334455667788ULL;
    p[511] = 0xabbacafe;
    q[0] = 0xdecafbad;
    REQUIRE(p[0] == 0x1122334455667788ULL && p[511] == 0xabbacafe && q[0] == 0xdecafbad);

    REQUIRE(protect(a));
    REQUIRE(try_write(p) == 1 && p[0] == 0x1122334455667788ULL);
    REQUIRE(release(a) && !release(a) && !nirmal_export_release(a.frame));
    REQUIRE(try_read(p) == 1 && q[0] == 0xdecafbad);
    struct mapping replacement = acquire(0);
    REQUIRE(owns(replacement) && replacement.frame == a.frame);
    REQUIRE(!release(a) && !protect(a) && owns(replacement));
    for (unsigned i = 0; i < 512; ++i) REQUIRE(p[i] == 0);
    REQUIRE(release(replacement) && release(b) && nirmal_export_count(0) == count);
    REQUIRE(timer_probe() == 1);
    REQUIRE(nirmal_export_count(0) == count);
    print("NIRMAL_MEMORY_OK frames=");
    number((uint32_t)count);
    print(" readonly=1 unmapped=1 recycled=1 stale_rejected=1 ticks=5\n");
    return 0;
}
