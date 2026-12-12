// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_LOADER_H
#define NIRMAL_LOADER_H

#include <stddef.h>
#include <stdint.h>

// Caller supplies a stable ELF image and two separate writable code
// frames. On success copy the sole RX segment (up to two pages), zero
// its tail and return 1. On failure return 0 without modifying frames.
int load_user(const uint8_t *bytes, size_t size,
              uint8_t page0[4096], uint8_t page1[4096]);

// Check a write syscall's source under the fixed K4 mappings for this PID.
// The caller keeps those mappings stable until the copy has completed.
int user_range(uint64_t addr, uint64_t length, unsigned pid);

#endif
