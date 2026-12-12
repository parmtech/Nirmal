// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_MMIO_H
#define NIRMAL_MMIO_H
#include <stdint.h>

// Typed MMIO capability: a driver receives exactly one device page,
// never raw physical memory. The capability names the window slot it
// may map, the single physical page it may map there, and the access
// flags. Mapping anything else, remapping a live slot, or touching a
// register outside the page is rejected before any PTE is written.
struct mmio_cap {
    unsigned slot;        // window_pt slot this driver owns
    uint64_t phys;        // the one device page, 4096-aligned
    uint64_t flags;       // PTE flags without the frame (NX implied)
};

enum { MMIO_PRESENT = 1, MMIO_RW = 2, MMIO_PWT = 8, MMIO_PCD = 16 };
#define MMIO_NX (UINT64_C(1) << 63)
#define MMIO_ALLOWED_FLAGS \
    (MMIO_PRESENT | MMIO_RW | MMIO_PWT | MMIO_PCD)

// Validate a capability and produce its PTE. Returns 0 on any misuse:
// unaligned or zero device page, slot outside the window, flags
// outside the allowed set, or a writable mapping without PRESENT.
static inline uint64_t mmio_pte(const struct mmio_cap *cap) {
    if (!cap || cap->slot >= 512 || !cap->phys || (cap->phys & 4095))
        return 0;
    if ((cap->flags & ~(uint64_t)MMIO_ALLOWED_FLAGS) ||
        !(cap->flags & MMIO_PRESENT))
        return 0;
    return cap->phys | MMIO_NX | cap->flags;
}

// Check a register offset stays inside the capability's one page and
// is 4-byte aligned, as device registers require.
static inline int mmio_offset_ok(const struct mmio_cap *cap, unsigned offset) {
    return cap && offset < 4096 && !(offset & 3);
}

#endif
