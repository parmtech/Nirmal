// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_CONTEXT_H
#define NIRMAL_CONTEXT_H
#include <stddef.h>
#include <stdint.h>
#include "map.h"

extern int32_t nirmal_entry(void);
extern int32_t nirmal_export_count(int32_t), nirmal_export_release(int32_t);
extern volatile uint64_t window_pt[512];
extern void k3_irq(void), k3_request(void);
extern const char k3_loop_start[], k3_loop_end[];
extern uint64_t k3_busy(uint32_t tag, const volatile int *stop);

enum { PAGES = 4, FIRST_GUARD = 16, VECTOR = 48 };

struct context {
    _Alignas(16) unsigned char fx[512];
    uint64_t r15,r14,r13,r12,r11,r10,r9,r8,rbp,rdi,rsi,rdx,rcx,rbx,rax;
    uint64_t rip,cs,flags,rsp,ss;
};
_Static_assert(sizeof(struct context) == 672 && offsetof(struct context, rip) == 632,
               "switch.s frame layout");

static inline void out(uint16_t port, uint8_t byte) {
    __asm__ volatile("outb %0,%1" :: "a"(byte), "d"(port) : "memory");
}
static inline uint8_t in(uint16_t port) {
    uint8_t value;
    __asm__ volatile("inb %1,%0" : "=a"(value) : "d"(port) : "memory");
    return value;
}
static inline void say(const char *s) {
    while (*s) {
        while (!(in(0x3fd) & 0x20)) {}
        out(0x3f8, (uint8_t)*s++);
    }
}
static inline void decimal(unsigned n) {
    char digit[10];
    unsigned i=0;
    do { digit[i++] = (char)('0' + n%10); n/=10; } while(n);
    while(i) {
        char s[2] = {digit[--i],0};
        say(s);
    }
}

static inline uint64_t flags(void) {
    uint64_t result;
    __asm__ volatile("pushfq; popq %0" : "=r"(result) :: "memory");
    return result;
}

struct gate { uint16_t low, cs, attr, mid; uint32_t upper, reserved; };
struct __attribute__((packed)) idtr { uint16_t limit; uintptr_t base; };
_Static_assert(sizeof(struct gate) == 16 && sizeof(struct idtr) == 10, "IDT layout");
static inline void install(struct gate *idt, unsigned vector, void (*target)(void)) {
    uintptr_t addr=(uintptr_t)target;
    idt[vector]=(struct gate){(uint16_t)addr,8,0x8e00,(uint16_t)(addr>>16),(uint32_t)(addr>>32),0};
}

static inline unsigned guard(int id) { return FIRST_GUARD + (id-1)*(PAGES+1); }
static inline void map_page(unsigned slot, uint64_t entry) {
    window_pt[slot]=entry;
    uintptr_t va=0x400000 + slot * FRAME_BYTES;
    __asm__ volatile("invlpg (%0)" :: "r"(va) : "memory");
}
// Both scheduling probes use the same initial frames and guard pages.
// A setup error aborts the boot before the task can be published.
static inline struct context *new_stack(int id, void (*worker)(int), uintptr_t *top) {
    unsigned start = guard(id);
    if (window_pt[start] || window_pt[start + PAGES + 1]) return NULL;
    for (unsigned i=1; i<=PAGES; ++i) {
        int32_t f=nirmal_entry();
        if (f<512 || f>=FRAME_LIMIT || window_pt[start+i]) return NULL;
        map_page(start+i, (uint64_t)f * FRAME_BYTES | 3);
    }
    uintptr_t high = 0x400000 + (start + PAGES + 1)*FRAME_BYTES;
    for (uintptr_t p=high-PAGES*FRAME_BYTES; p<high; p+=8)
        *(volatile uint64_t *)p=0;
    struct context *ctx=(struct context *)(high-sizeof(struct context)-16);
    __asm__ volatile("fxsave64 %0" : "=m"(ctx->fx));
    ctx->cs=8;
    ctx->ss=16;
    ctx->flags=2; // initial IF=0 until task-specific setup has completed
    ctx->rsp=high-8; // SysV entry alignment
    ctx->rip=(uintptr_t)worker;
    ctx->rdi=(unsigned)id;
    *top=high;
    return ctx;
}

#endif
