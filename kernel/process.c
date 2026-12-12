// SPDX-License-Identifier: Apache-2.0
// K4 single-CPU acceptance image. Two instances of one embedded Nirmal
// executable, with distinct CR3 roots, code, data, stack and private page.
#include "guest.h"

extern const uint8_t user_elf[], user_elf_end[];
enum { WRITE=1, YIELD=2, EXIT=3 };
_Static_assert(FIRST_PID==1 || FIRST_PID==2,"initial PID");
static struct process proc[2];

static uint64_t private_address(unsigned pid) {
    return CODE+(7+pid)*FRAME_BYTES;
}
static void check_cookies(const struct process *p) {
    uint64_t expected=UINT64_C(0x4e49524d414c0000)|p->pid;
    CHECK(*(volatile uint64_t *)(uintptr_t)(DATA+0x100)==expected);
    CHECK(*(volatile uint64_t *)(uintptr_t)(STACK+4088)==expected);
    CHECK(*(volatile uint64_t *)(uintptr_t)private_address(p->pid)==expected);
}

// Fixed negative tests only. An unexpected RIP, cause, faulting address
// or error code aborts the probe rather than skipping arbitrary instructions.
static void fault(struct process *p,uintptr_t address) {
    struct user_frame *f=&p->regs;
    unsigned n=p->faults;
    CHECK(n<5 && !p->yields && !p->rejected);
    uintptr_t probe=CODE+0x300+32*n;
    CHECK(f->rip==(n==4 ? DATA : probe));
    if (!n) {
        CHECK(f->vector==13 && f->error==0);
    } else {
        const unsigned errors[]={0,5,7,4,21};
        const uintptr_t addresses[]={0,0x100000,CODE,private_address(3-p->pid),DATA};
        CHECK(f->vector==14 && f->error==errors[n] && address==addresses[n]);
    }
    f->rip=probe+16;
    ++p->faults;
}

static int syscall_probe(struct process *p) {
    struct user_frame *f=&p->regs;
    CHECK(p->faults==5 && f->vector==128 && f->error==0);
    if (f->rax==WRITE) {
        int rc=guest_print(p,f->rdi,f->rsi);
        if (rc==-14) {
            const uint64_t bad[]={0x100000,DATA+4095,UINT64_MAX-1,private_address(3-p->pid),DATA};
            const unsigned sizes[]={1,2,8,1,129};
            unsigned n=p->rejected;
            CHECK(n<5 && f->rdi==bad[n] && f->rsi==sizes[n] && !p->yields);
            ++p->rejected;
        } else {
            CHECK(p->yields==1 && !p->writes && f->rdi==DATA && rc==20);
            ++p->writes;
        }
        f->rax=(uint64_t)(int64_t)rc;
    } else if (f->rax==YIELD) {
        CHECK(!p->yields && p->rejected==5 && p->unknown==1);
        check_cookies(p);
        ++p->yields;
        f->rax=0;
        return 1;
    } else if (f->rax==EXIT) {
        CHECK(f->rdi==0 && p->writes==1 && p->yields==1);
        check_cookies(p);
        p->exited=1;
        return 1;
    } else {
        CHECK(f->rax==999 && !p->unknown && !p->yields);
        ++p->unknown;
        f->rax=(uint64_t)-38;
    }
    return 0;
}

static void run(struct process *p) {
    guest_activate(p);
    if (p->yields) check_cookies(p);
    for (;;) {
        uintptr_t address=guest_trap(p);
        if (p->regs.vector!=128) fault(p,address);
        else if (syscall_probe(p)) break;
    }
    guest_leave();
}

int process_probe(void) {
    int before=nirmal_export_count(0);
    CHECK(before>=10);
    guest_start();
    guest_prepare(&proc[0],1,user_elf,user_elf_end);
    guest_prepare(&proc[1],2,user_elf,user_elf_end);
    int allocated=nirmal_export_count(0);
    CHECK(allocated==before-10);
    for (int i=0; i<10; ++i)
        for (int j=0; j<i; ++j)
            CHECK(proc[i/5].frames[i%5]!=proc[j/5].frames[j%5]);
    for (int pass=0; pass<2; ++pass) {
        for (int i=0; i<2; ++i) {
            struct process *p=&proc[(FIRST_PID-1)^i];
            run(p);
            CHECK(p->yields==1 && p->exited==(unsigned)pass);
            if (p->exited) guest_destroy(p);
        }
    }
    int after=nirmal_export_count(0);
    CHECK(after==before && !window_pt[SCRATCH]);
    say("NIRMAL_USER_OK first="); decimal(FIRST_PID);
    say(" ring=3 processes="); decimal(proc[0].exited+proc[1].exited);
    say(" faults="); decimal(proc[0].faults+proc[1].faults);
    say(" rejected="); decimal(proc[0].rejected+proc[1].rejected);
    say(" unknown="); decimal(proc[0].unknown+proc[1].unknown);
    say(" yields="); decimal(proc[0].yields+proc[1].yields);
    say(" writes="); decimal(proc[0].writes+proc[1].writes);
    say(" reclaimed="); decimal(after-allocated); say("\n");
    return 0;
}
