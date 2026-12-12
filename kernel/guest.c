// SPDX-License-Identifier: Apache-2.0
// Single-CPU ring 3 support shared by the K4 probes and K5 shell.
#include "guest.h"
#include "loader.h"

enum { PRESENT=1, RW=2, USER=4, LARGE=128 };
#define NX (UINT64_C(1)<<63)
// Let the CPU supply RF on faults. Disallow single-step, interrupts,
// direction reversal, elevated IOPL, nested task and virtual-8086 mode.
enum { FORBIDDEN_FLAGS=0x100 | 0x200 | 0x400 | 0x3000 | 0x4000 | 0x20000 };
static uintptr_t boot_root;
static struct process *current;

_Noreturn void guest_failure(const char *file,unsigned line) {
    say("GUEST_FAIL "); say(file); say(" line="); decimal(line);
    if (current) {
        say(" pid="); decimal(current->pid);
        struct user_frame *f=&current->regs;
        say(" vector="); decimal(f->vector); say(" error="); decimal(f->error);
        say(" ip="); decimal(f->rip); say(" syscall="); decimal(f->rax);
    }
    say("\n");
    __asm__ volatile("outl %0,$0xf4" :: "a"(0x20));
    for (;;) __asm__ volatile("cli; hlt");
}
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
    const unsigned slots[5]={0,1,2,5,7+pid};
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
void guest_prepare(struct process *p,unsigned pid,const uint8_t *start,const uint8_t *end) {
    CHECK(!current && (pid==1 || pid==2) && (uintptr_t)end>(uintptr_t)start);
    unsigned char *bytes=(unsigned char *)p;
    for (size_t i=0;i<sizeof *p;++i) bytes[i]=0;
    p->pid=pid;
    p->root[0]=(uintptr_t)p->pdpt | USER | RW | PRESENT;
    p->pdpt[0]=(uintptr_t)p->directory | USER | RW | PRESENT;
    // Supervisor identity mapping includes the kernel, tables and RSP0.
    // The bootstrap allocator window is absent in each user address space.
    p->directory[0]=LARGE | RW | PRESENT;
    p->directory[4]=(uintptr_t)p->pages | USER | RW | PRESENT;
    for (unsigned i=0; i<5; ++i) {
        int32_t frame=nirmal_entry();
        clear_frame(frame);
        map_page(SCRATCH,0);
        p->frames[i]=frame;
        // Slots 0 and 1 are the two read-only executable code pages.
        p->pages[slot(pid,i)]=(uint64_t)frame*FRAME_BYTES | USER | PRESENT |
                              (i > 1 ? NX|RW : 0);
    }
    // Load the image through two scratch slots, then unmap both.
    map_page(SCRATCH,(uint64_t)p->frames[0]*FRAME_BYTES | NX | RW | PRESENT);
    map_page(SCRATCH+1,(uint64_t)p->frames[1]*FRAME_BYTES | NX | RW | PRESENT);
    CHECK(load_user(start,(uintptr_t)end-(uintptr_t)start,
          (uint8_t *)(uintptr_t)(0x400000+SCRATCH*FRAME_BYTES),
          (uint8_t *)(uintptr_t)(0x400000+(SCRATCH+1)*FRAME_BYTES)));
    map_page(SCRATCH,0);
    map_page(SCRATCH+1,0);
    user_init(&p->regs,pid);
}

void guest_destroy(struct process *p) {
    CHECK(root()==boot_root && p->exited);
    p->root[0]=p->pdpt[0]=p->directory[0]=p->directory[4]=0;
    for (unsigned i=0; i<5; ++i) {
        unsigned entry=slot(p->pid,i);
        CHECK(p->pages[entry] & PRESENT);
        p->pages[entry]=0;
        clear_frame(p->frames[i]);
        map_page(SCRATCH,0);
        CHECK(nirmal_export_release(p->frames[i])==1);
        p->frames[i]=-1;
    }
}

void guest_start(void) {
    boot_root=root();
    CHECK(!(flags() & 512) && in(0x21)==0xff && in(0xa1)==0xff);
    enable_nx();
    CHECK(rings_init());
}

void guest_activate(struct process *p) {
    CHECK(!current && !p->exited && root()==boot_root);
    current=p;
    activate((uintptr_t)p->root);
}

void guest_leave(void) {
    CHECK(current);
    activate(boot_root);
    current=NULL;
}

uintptr_t guest_trap(struct process *p) {
    CHECK(current==p);
    struct user_frame *f=&p->regs;
    CHECK(f->cs==0x1b && f->ss==0x23 && !(f->flags & FORBIDDEN_FLAGS));
    CHECK(f->rip>=CODE && f->rip<CODE+2*FRAME_BYTES);
    CHECK(f->rsp>=STACK && f->rsp<=STACK+FRAME_BYTES);
    user_enter(f);
    uintptr_t address;
    __asm__ volatile("mov %%cr2,%0" : "=r"(address) :: "memory");
    CHECK(f->cs==0x1b && f->ss==0x23 && !(flags() & 512));
    CHECK(root()==(uintptr_t)p->root);
    return address;
}

// The single-threaded guest cannot change mappings during a kernel copy.
// The whole range must fit inside the one page whose owner we checked.
int guest_buffer(const struct process *p,uint64_t address,uint64_t length,int writable) {
    if (p!=current || !length || length>FRAME_BYTES-(address%FRAME_BYTES) ||
        !user_range(address,1,p->pid)) return 0;
    unsigned index=(address-CODE)/FRAME_BYTES;
    uint64_t pte=p->pages[index];
    unsigned required=USER|PRESENT|(writable ? RW : 0);
    if ((pte & required)!=required) return 0;
    unsigned i=0;
    while (i<5 && slot(p->pid,i)!=index) ++i;
    return i<5 && ((pte & ~NX)>>12)==(uint64_t)p->frames[i];
}

int guest_print(const struct process *p,uint64_t address,uint64_t length) {
    if (length>128 || !guest_buffer(p,address,length,0)) return -14;
    uint8_t buffer[128];
    const volatile uint8_t *source=(const volatile uint8_t *)(uintptr_t)address;
    for (unsigned j=0; j<length; ++j) buffer[j]=source[j];
    for (unsigned j=0; j<length; ++j) {
        while (!(in(0x3fd) & 0x20)) {}
        out(0x3f8,buffer[j]);
    }
    return (int)length;
}
