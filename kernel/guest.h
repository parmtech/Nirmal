// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_GUEST_H
#define NIRMAL_GUEST_H
#include "context.h"
#include "rings.h"

enum { CODE=0x800000, DATA=0x802000, STACK=0x805000, SCRATCH=128 };
struct process {
    _Alignas(4096) uint64_t root[512], pdpt[512], directory[512], pages[512];
    struct user_frame regs;
    unsigned pid, faults, rejected, unknown, yields, writes, exited;
    int32_t frames[5];
};

// One active address space at a time. Enter and leave with interrupts masked.
_Noreturn void guest_failure(const char *file,unsigned line);
#define CHECK(x) do { if (!(x)) guest_failure(__FILE__,__LINE__); } while (0)
void guest_start(void);
void guest_prepare(struct process *,unsigned,const uint8_t *,const uint8_t *);
void guest_destroy(struct process *);
void guest_activate(struct process *);
void guest_leave(void);
uintptr_t guest_trap(struct process *);
int guest_print(const struct process *,uint64_t,uint64_t);
int guest_buffer(const struct process *,uint64_t,uint64_t,int writable);
#endif
