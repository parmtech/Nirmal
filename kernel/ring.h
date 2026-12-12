// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_RING_H
#define NIRMAL_RING_H
#include <stdint.h>

// Shared-memory submission/completion ring (io_uring pattern):
// user writes requests into a shared ring, kernel drains them in
// batch; one boundary crossing amortizes over many operations.
// Single producer / single consumer, power-of-two size, head and
// tail on separate cache lines. Entries are fixed 16-byte
// descriptors; validation happens at drain time, never trust the
// producer's indices beyond masking.
struct ring_entry {
    uint32_t op;
    uint32_t arg;
    uint64_t value;
};
struct ring {
    volatile uint32_t tail;  // producer writes
    uint8_t pad0[60];
    volatile uint32_t head;  // consumer writes
    uint8_t pad1[60];
    struct ring_entry entries[256];
};
enum { RING_SIZE = 256, RING_MASK = RING_SIZE - 1 };

// Returns 1 if queued, 0 if full (producer must cross / wait).
static inline int ring_push(struct ring *r, struct ring_entry e) {
    uint32_t tail = r->tail;
    if (tail - r->head >= RING_SIZE) return 0;
    r->entries[tail & RING_MASK] = e;
    __atomic_store_n(&r->tail, tail + 1, __ATOMIC_RELEASE);
    return 1;
}
// Returns 1 with *out filled, 0 if empty.
static inline int ring_pop(struct ring *r, struct ring_entry *out) {
    uint32_t head = r->head;
    if (head == __atomic_load_n(&r->tail, __ATOMIC_ACQUIRE)) return 0;
    *out = r->entries[head & RING_MASK];
    __atomic_store_n(&r->head, head + 1, __ATOMIC_RELEASE);
    return 1;
}
#endif
