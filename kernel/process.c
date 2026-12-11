// SPDX-License-Identifier: Apache-2.0
// K4 single-CPU acceptance image. Two instances of one embedded Nirmal
// executable, with distinct CR3 roots, code, data, stack and private page.
#include "context.h"
#include "loader.h"
#include "rings.h"

extern const uint8_t user_elf[], user_elf_end[];
enum { CODE=0x800000, DATA=0x802000, STACK=0x805000, SCRATCH=128,
       PRESENT=1, RW=2, USER=4, LARGE=128, WRITE=1, YIELD=2, EXIT=3 };
#define NX (UINT64_C(1)<<63)
_Static_assert(FIRST_PID==1 || FIRST_PID==2,"initial PID");

struct process {
    _Alignas(4096) uint64_t root[512], pdpt[512], directory[512], pages[512];
    struct user_frame regs;
    unsigned pid, faults, rejected, unknown, yields, writes, exited;
    int32_t frames[4];
};
static struct process proc[2];
// Let the CPU supply RF on faults. Disallow single-step, interrupts,
// direction reversal, elevated IOPL, nested task and virtual-8086 mode.
enum { FORBIDDEN_FLAGS=0x100 | 0x200 | 0x400 | 0x3000 | 0x4000 | 0x20000 };
static uintptr_t boot_root;
static unsigned current;

static _Noreturn void fail(unsigned line) {
    say("K4_FAIL line="); decimal(line); say(" pid="); decimal(current);
    if (current) {
        struct user_frame *f=&proc[current-1].regs;
        say(" vector="); decimal(f->vector); say(" error="); decimal(f->error);
        say(" ip="); decimal(f->rip); say(" syscall="); decimal(f->rax);
    }
    say("\n");
    __asm__ volatile("outl %0,$0xf4" :: "a"(0x20));
    for (;;) __asm__ volatile("cli; hlt");
}
#define CHECK(x) do { if (!(x)) fail(__LINE__); } while (0)

static uintptr_t root(void) {
    uintptr_t address;
    __asm__ volatile("mov %%cr3,%0" : "=r"(address) :: "memory");
    return address;
}
static void activate(uintptr_t address) {
    CHECK(!(flags() & 512) && !(address & 4095));
    __asm__ volatile("mov %0,%%cr3" :: "r"(address) : "memory");
    CHECK(root()==address);
}

static void enable_nx(void) {
    uint32_t a,b,c,d;
    __asm__ volatile("cpuid" : "=a"(a),"=b"(b),"=c"(c),"=d"(d) : "a"(0x80000001u));
    CHECK(d & (1u<<20));
    __asm__ volatile("rdmsr" : "=a"(a),"=d"(d) : "c"(0xc0000080u));
    __asm__ volatile("wrmsr" :: "a"(a | (1u<<11)),"d"(d),"c"(0xc0000080u) : "memory");
}

static unsigned slot(unsigned pid,unsigned index) {
    const unsigned slots[4]={0,2,5,7+pid};
    return slots[index];
}
static uint8_t *clear_frame(int32_t frame) {
    CHECK(root()==boot_root && !window_pt[SCRATCH]);
    CHECK(frame>=BOOT_RESERVED_BYTES/FRAME_BYTES && frame<FRAME_LIMIT);
    map_page(SCRATCH,(uint64_t)frame*FRAME_BYTES | NX | RW | PRESENT);
    volatile uint8_t *p=(volatile uint8_t *)(uintptr_t)(0x400000+SCRATCH*FRAME_BYTES);
    for (unsigned i=0; i<FRAME_BYTES; ++i) p[i]=0;
    return (uint8_t *)p;
}
static void prepare(struct process *p,unsigned pid) {
    p->pid=pid;
    p->root[0]=(uintptr_t)p->pdpt | USER | RW | PRESENT;
    p->pdpt[0]=(uintptr_t)p->directory | USER | RW | PRESENT;
    // Supervisor identity mapping includes the kernel, tables and RSP0.
    // The bootstrap allocator window is absent in each user address space.
    p->directory[0]=LARGE | RW | PRESENT;
    p->directory[4]=(uintptr_t)p->pages | USER | RW | PRESENT;
    for (unsigned i=0; i<4; ++i) {
        int32_t frame=nirmal_entry();
        uint8_t *page=clear_frame(frame);
        if (!i) CHECK(load_user(user_elf,(uintptr_t)user_elf_end-(uintptr_t)user_elf,page));
        map_page(SCRATCH,0);
        p->frames[i]=frame;
        p->pages[slot(pid,i)]=(uint64_t)frame*FRAME_BYTES | USER | PRESENT | (i ? NX|RW : 0);
    }
    user_init(&p->regs,pid);
}

static void destroy(struct process *p) {
    CHECK(root()==boot_root && p->exited);
    p->root[0]=p->pdpt[0]=p->directory[0]=p->directory[4]=0;
    for (unsigned i=0; i<4; ++i) {
        unsigned entry=slot(p->pid,i);
        CHECK(p->pages[entry] & PRESENT);
        p->pages[entry]=0;
        clear_frame(p->frames[i]);
        map_page(SCRATCH,0);
        CHECK(nirmal_export_release(p->frames[i])==1);
        p->frames[i]=-1;
    }
}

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

// Only the current, single-threaded process can issue a call. The current
// page tables and frame ownership stay fixed until the entire copy ends.
static int write_user(const struct process *p,uint64_t address,uint64_t length) {
    if (!user_range(address,length,p->pid)) return -14;
    unsigned index=(address-CODE)/FRAME_BYTES;
    uint64_t pte=p->pages[index];
    if ((pte & (USER|PRESENT))!=(USER|PRESENT)) return -14;
    unsigned i=0;
    while (i<4 && slot(p->pid,i)!=index) ++i;
    if (i==4 || ((pte & ~NX)>>12)!=(uint64_t)p->frames[i]) return -14;
    uint8_t buffer[128];
    const volatile uint8_t *source=(const volatile uint8_t *)(uintptr_t)address;
    for (unsigned j=0; j<length; ++j) buffer[j]=source[j];
    for (unsigned j=0; j<length; ++j) {
        while (!(in(0x3fd) & 0x20)) {}
        out(0x3f8,buffer[j]);
    }
    return (int)length;
}

static int syscall_probe(struct process *p) {
    struct user_frame *f=&p->regs;
    CHECK(p->faults==5 && f->vector==128 && f->error==0);
    if (f->rax==WRITE) {
        int rc=write_user(p,f->rdi,f->rsi);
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
    CHECK(!p->exited && root()==boot_root);
    current=p->pid;
    activate((uintptr_t)p->root);
    if (p->yields) check_cookies(p);
    for (;;) {
        struct user_frame *f=&p->regs;
        CHECK(f->cs==0x1b && f->ss==0x23 && !(f->flags & FORBIDDEN_FLAGS));
        CHECK(f->rip>=CODE && f->rip<CODE+FRAME_BYTES);
        CHECK(f->rsp>=STACK && f->rsp<=STACK+FRAME_BYTES);
        user_enter(f);
        uintptr_t address;
        __asm__ volatile("mov %%cr2,%0" : "=r"(address) :: "memory");
        CHECK(f->cs==0x1b && f->ss==0x23 && !(flags() & 512));
        CHECK(root()==(uintptr_t)p->root);
        if (f->vector!=128) fault(p,address);
        else if (syscall_probe(p)) break;
    }
    activate(boot_root);
    current=0;
}

int process_probe(void) {
    boot_root=root();
    CHECK(!(flags() & 512) && in(0x21)==0xff && in(0xa1)==0xff);
    int before=nirmal_export_count(0);
    CHECK(before>=8);
    enable_nx();
    CHECK(rings_init());
    prepare(&proc[0],1);
    prepare(&proc[1],2);
    int allocated=nirmal_export_count(0);
    CHECK(allocated==before-8);
    for (int i=0; i<8; ++i)
        for (int j=0; j<i; ++j)
            CHECK(proc[i/4].frames[i%4]!=proc[j/4].frames[j%4]);
    for (int pass=0; pass<2; ++pass) {
        for (int i=0; i<2; ++i) {
            struct process *p=&proc[(FIRST_PID-1)^i];
            run(p);
            CHECK(p->yields==1 && p->exited==(unsigned)pass);
            if (p->exited) destroy(p);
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
