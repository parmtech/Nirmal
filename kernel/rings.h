// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_RINGS_H
#define NIRMAL_RINGS_H

#include <stdint.h>

// The last 22 words match the normalized trap stack in rings.s. Both
// this frame and the kernel stack must stay supervisor-only in every CR3.
struct user_frame {
    _Alignas(16) unsigned char fx[512];
    uint64_t r15,r14,r13,r12,r11,r10,r9,r8,rbp,rdi,rsi,rdx,rcx,rbx,rax;
    uint64_t vector,error,rip,cs,flags,rsp,ss;
};

// Single CPU, interrupts masked, no nested entries. The caller selects
// the address space and may inspect or edit the frame between traps.
int rings_init(void);
void user_init(struct user_frame *frame, unsigned pid);
void user_enter(struct user_frame *frame);

#endif
