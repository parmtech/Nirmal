// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_SHELL_H
#define NIRMAL_SHELL_H
#include <stdint.h>
// Syscall ABI v1 (kernel/SYSCALL-ABI.md). Numbers never reused.
enum { PRINT=1, QUIT=3, LINE=4, FILE_OP=5, CALCULATE=6, INFO=7, GREET=8, ABI_VERSION=9 };
enum { NIRMAL_ABI_VERSION=1 };
// PRINT validates at most 128 bytes inside one user-owned page.
static inline unsigned print_chunk(const void *address, unsigned remaining) {
    unsigned page_left = 4096u - ((uintptr_t)address & 4095u);
    if (remaining > 128u) remaining = 128u;
    return remaining < page_left ? remaining : page_left;
}
struct request {
    uint8_t op, plen, tlen, ordinal;
    uint8_t path[64], text[128];
};
_Static_assert(sizeof(struct request)==196, "K5 request layout");
#endif
