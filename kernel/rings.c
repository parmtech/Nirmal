// SPDX-License-Identifier: Apache-2.0
// K4 fixed x86-64 privilege boundary. The bootstrap GDT and IDT are
// replaced once, after the K2 probes have finished with their gates.
#include <stddef.h>
#include "rings.h"

_Static_assert(sizeof(struct user_frame)==688 && offsetof(struct user_frame,r15)==512 &&
               offsetof(struct user_frame,vector)==632 && offsetof(struct user_frame,rip)==648,
               "rings.s frame layout");

struct __attribute__((packed)) tss64 {
    uint32_t reserved0;
    uint64_t rsp[3], reserved1, ist[7], reserved2;
    uint16_t reserved3, iomap;
};
struct __attribute__((packed)) table_pointer {
    uint16_t limit;
    uintptr_t base;
};
struct interrupt_gate {
    uint16_t low, cs, attr, mid;
    uint32_t high, reserved;
};
_Static_assert(sizeof(struct tss64)==104 && offsetof(struct tss64,rsp)==4 &&
               offsetof(struct tss64,iomap)==102, "64-bit TSS layout");
_Static_assert(sizeof(struct table_pointer)==10 && sizeof(struct interrupt_gate)==16,
               "long-mode descriptor layout");

extern unsigned char rings_stack_top[];
extern void rings_ud(void), rings_gp(void), rings_pf(void), rings_call(void);

static _Alignas(16) struct tss64 tss;
static _Alignas(16) struct interrupt_gate idt[256];
static _Alignas(16) uint64_t gdt[] = {
    0,
    0x00af9a000000ffff, 0x00cf92000000ffff, // 08, 10 kernel code and data
    0x00affa000000ffff, 0x00cff2000000ffff, // 1b, 23 user code and data
    0, 0                                    // 28 TSS, two descriptor slots
};

static void gate(unsigned vector, void (*entry)(void), uint16_t attr) {
    uintptr_t p=(uintptr_t)entry;
    idt[vector]=(struct interrupt_gate){(uint16_t)p,8,attr,(uint16_t)(p>>16),
                                        (uint32_t)(p>>32),0};
}

int rings_init(void) {
    uintptr_t flags;
    __asm__ volatile("pushfq; popq %0" : "=r"(flags) :: "memory");
    if ((flags & 512) || gdt[5]) return 0;
    tss.rsp[0]=(uintptr_t)rings_stack_top;
    tss.iomap=sizeof tss; // Beyond the limit. Ring 3 with IOPL 0 has no port access.
    uintptr_t base=(uintptr_t)&tss;
    gdt[5]=(sizeof tss-1) | ((base & 0xffffff) << 16) |
           UINT64_C(0x0000890000000000) | ((base & 0xff000000) << 32);
    gdt[6]=base >> 32;
    gate(6,rings_ud,0x8e00);
    gate(13,rings_gp,0x8e00);
    gate(14,rings_pf,0x8e00);
    gate(128,rings_call,0xee00); // Only this software interrupt is callable at CPL 3.
    const struct table_pointer gdtr={sizeof gdt-1,(uintptr_t)gdt};
    const struct table_pointer idtr={sizeof idt-1,(uintptr_t)idt};
    // The current CS and SS keep their bootstrap selectors and descriptors.
    uint16_t tr;
    __asm__ volatile("lgdt %1; lidt %2; ltr %3; str %0"
                     : "=r"(tr) : "m"(gdtr),"m"(idtr),"r"((uint16_t)0x28) : "memory");
    return tr==0x28;
}

void user_init(struct user_frame *f, unsigned pid) {
    unsigned char *bytes=(unsigned char *)f;
    for (size_t i=0; i<sizeof *f; ++i) bytes[i]=0;
    // Construct an empty x87/MMX/SSE state without copying kernel registers.
    f->fx[0]=0x7f;
    f->fx[1]=0x03;   // FCW 0x037f
    f->fx[24]=0x80;
    f->fx[25]=0x1f;  // MXCSR 0x1f80
    f->rip=0x800000;
    f->rsp=0x806000;
    f->cs=0x1b;
    f->ss=0x23;
    f->flags=2;
    f->rdi=pid;
}
