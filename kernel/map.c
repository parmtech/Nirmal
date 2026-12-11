// SPDX-License-Identifier: Apache-2.0
// Multiboot v1 to the Nirmal frame allocator. No dynamic allocation.
#include "map.h"

extern int32_t nirmal_export_offer(int32_t frame);

enum {
    MBI_BYTES = 88,
    MBI_CMDLINE = 1u << 2,
    MBI_MODULES = 1u << 3,
    MBI_MMAP = 1u << 6,
    MBI_LOADER = 1u << 9,
    MBI_ACCEPTED = 3u | MBI_CMDLINE | MBI_MODULES | MBI_MMAP | MBI_LOADER,
    MANAGED_END = FRAME_LIMIT * FRAME_BYTES
};

// Multiboot records need not be aligned. Never cast a byte buffer to a struct.
static uint32_t read32(const uint8_t *p) {
    return (uint32_t)p[0] | (uint32_t)p[1] << 8 |
           (uint32_t)p[2] << 16 | (uint32_t)p[3] << 24;
}

static uint64_t read64(const uint8_t *p) {
    return read32(p) | (uint64_t)read32(p + 4) << 32;
}

static int low_range(uint32_t address, uint32_t bytes) {
    return address != 0 && address < BOOT_RESERVED_BYTES &&
           bytes <= BOOT_RESERVED_BYTES - address;
}

static int low_string(const uint8_t *low, uint32_t address) {
    if (!low_range(address, 1)) return 0;
    for (; address < BOOT_RESERVED_BYTES; ++address) {
        if (!low[address]) return 1;
    }
    return 0;
}

struct range {
    uint32_t start, end;
};

// Store clipped, half-open byte ranges. The record limit bounds both arrays.
struct ranges {
    struct range items[MAP_MAX_RECORDS];
    uint32_t count;
};

static void insert(struct ranges *set, uint32_t start, uint32_t end) {
    uint32_t i = set->count++;
    while (i && set->items[i - 1].start > start) {
        set->items[i] = set->items[i - 1];
        --i;
    }
    set->items[i] = (struct range){start, end};
}

// Merge in byte units so that two adjacent usable records can cover a frame.
static void merge(struct ranges *set) {
    uint32_t n = 0;
    for (uint32_t i = 0; i < set->count; ++i) {
        struct range next = set->items[i];
        if (n && next.start <= set->items[n - 1].end) {
            if (next.end > set->items[n - 1].end)
                set->items[n - 1].end = next.end;
        } else {
            set->items[n++] = next;
        }
    }
    set->count = n;
}

int32_t seed_memory(const uint8_t *low, uint32_t info_address) {
    if (!low || !low_range(info_address, MBI_BYTES)) return MAP_BAD_INFO;
    const uint8_t *info = low + info_address;
    uint32_t flags = read32(info);
    if (!(flags & MBI_MMAP) || (flags & ~(uint32_t)MBI_ACCEPTED) ||
        ((flags & MBI_MODULES) && read32(info + 20) != 0) ||
        ((flags & MBI_CMDLINE) && !low_string(low, read32(info + 16))) ||
        ((flags & MBI_LOADER) && !low_string(low, read32(info + 64))))
        return MAP_BAD_INFO;

    uint32_t bytes = read32(info + 44);
    uint32_t pos = read32(info + 48);
    if (!bytes || !low_range(pos, bytes)) return MAP_BAD_INFO;
    const uint32_t end = pos + bytes;
    if (pos < info_address + MBI_BYTES && info_address < end) return MAP_BAD_INFO;

    struct ranges usable, reserved;
    usable.count = reserved.count = 0;
    uint32_t records = 0;
    while (pos < end) {
        if (++records > MAP_MAX_RECORDS || end - pos < 4) return MAP_BAD_RECORD;
        const uint8_t *entry = low + pos;
        // The leading size excludes itself. Skip any extra payload bytes.
        uint32_t size = read32(entry);
        if (size < 20 || size > end - pos - 4) return MAP_BAD_RECORD;
        pos += 4 + size;
        uint64_t start = read64(entry + 4);
        uint64_t length = read64(entry + 12);
        if (length > UINT64_MAX - start) return MAP_BAD_RECORD;
        uint64_t stop = start + length;
        if (start < BOOT_RESERVED_BYTES) start = BOOT_RESERVED_BYTES;
        if (stop > MANAGED_END) stop = MANAGED_END;
        if (start >= stop) continue;
        struct ranges *set = read32(entry + 20) == 1 ? &usable : &reserved;
        insert(set, (uint32_t)start, (uint32_t)stop);
    }

    // No allocator call occurs until every record has been validated.
    merge(&usable);
    merge(&reserved);
    uint32_t veto = 0;
    int32_t count = 0;
    for (uint32_t i = 0; i < usable.count; ++i) {
        struct range region = usable.items[i];
        uint32_t first = (region.start + FRAME_BYTES - 1) / FRAME_BYTES;
        uint32_t limit = region.end / FRAME_BYTES;
        for (uint32_t frame = first; frame < limit; ++frame) {
            uint32_t base = frame * FRAME_BYTES;
            while (veto < reserved.count && reserved.items[veto].end <= base)
                ++veto;
            if (veto < reserved.count && reserved.items[veto].start < base + FRAME_BYTES)
                continue;
            if (nirmal_export_offer((int32_t)frame) != 1) return MAP_OFFER_FAILED;
            ++count;
        }
    }
    return count ? count : MAP_EMPTY;
}
