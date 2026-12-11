// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_MAP_H
#define NIRMAL_MAP_H

#include <stdint.h>

enum {
    FRAME_BYTES = 4096,
    BOOT_RESERVED_BYTES = 2 * 1024 * 1024,
    FRAME_LIMIT = 32768,
    MAP_MAX_RECORDS = 256
};

enum {
    MAP_BAD_INFO = -1,
    MAP_BAD_RECORD = -2,
    MAP_EMPTY = -3,
    MAP_OFFER_FAILED = -4
};

/*
 * Caller supplies a readable alias for the first 2 MiB of physical memory
 * and the Multiboot v1 physical information address. Call once at boot,
 * with interrupts off and a fresh allocator. Returns the number of offered
 * frames or a negative error. Only MAP_OFFER_FAILED can leave a partial
 * seed. The caller must abandon initialization on every error.
 */
int32_t seed_memory(const uint8_t *low, uint32_t info_address);

#endif
