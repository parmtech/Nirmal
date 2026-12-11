// SPDX-License-Identifier: Apache-2.0
// K3.1. Two single-writer Nirmal run queues, with live task transfers.
// Both processors execute this adapter. Only the BSP owns the allocator.
#include <stdatomic.h>
#include "context.h"
#include "lapic.h"

extern void k3_spurious(void);
typedef int32_t operation(int32_t);
extern operation nirmal_export_push0, nirmal_export_pop0, nirmal_export_count0, nirmal_export_share0;
extern operation nirmal_export_push1, nirmal_export_pop1, nirmal_export_count1, nirmal_export_share1;
struct queue { operation *push, *pop, *count, *share; };
static const struct queue queues[2] = {
    {nirmal_export_push0, nirmal_export_pop0, nirmal_export_count0, nirmal_export_share0},
    {nirmal_export_push1, nirmal_export_pop1, nirmal_export_count1, nirmal_export_share1}
};

enum { TASKS=6, READY=2, RUNNING=4, TRANSIT=6, EXITED=8 };
_Static_assert(FIRST_CPU==0 || FIRST_CPU==1, "choose one starting CPU");
_Static_assert(ATOMIC_INT_LOCK_FREE==2, "ownership must not call a runtime helper");
static struct task {
    atomic_uint owner;
    struct context *frame;
    uintptr_t top;
    uint64_t progress;
    unsigned ticks, path, migrations;
    volatile int stop;
} tasks[TASKS+1];

static struct processor {
    struct context *idle;
    unsigned active, ticks, exits;
} cpu[2];
static struct gate idt[256] __attribute__((aligned(16)));
static const struct idtr descriptor = {sizeof(idt)-1, (uintptr_t)idt};
static atomic_uint started, finished, unmapped, flushed, failed;

static _Noreturn void fail(unsigned line) {
    __asm__ volatile("cli" ::: "memory");
    if (!atomic_exchange(&failed,1)) {
        say("K31_FAIL line="); decimal(line); say("\n");
        __asm__ volatile("outl %0,$0xf4" :: "a"(0x20));
    }
    for (;;) __asm__ volatile("hlt");
}
#define CHECK(x) do { if (!(x)) fail(__LINE__); } while (0)

static void signal(atomic_uint *flag) {
    atomic_store_explicit(flag,1,memory_order_release);
}
static void await(const atomic_uint *flag) {
    // The host enforces a 15 second boot timeout, including all handoffs.
    while (!atomic_load_explicit(flag,memory_order_acquire)) __asm__ volatile("pause");
}
static struct task *claim(unsigned id, unsigned from, unsigned to) {
    CHECK(id>=1 && id<=TASKS);
    struct task *t=&tasks[id];
    CHECK(atomic_compare_exchange_strong(&t->owner,&from,to));
    return t;
}
static unsigned budget(unsigned id) { return id<=3 ? 5 : 2; }
static uint32_t tag(unsigned id) { return 0x6b000000u + id; }

static _Noreturn void worker(int id) {
    volatile uint64_t cookie=UINT64_C(0x1234abcd00000000)+(unsigned)id;
    CHECK(id>=1 && id<=TASKS && lapic_cpu()==FIRST_CPU);
    struct task *t=&tasks[id];
    uint64_t count=k3_busy(tag(id),&t->stop);
    // This is still the original call, possibly returning on another CPU.
    unsigned here=lapic_cpu();
    CHECK(here<2 && cpu[here].active==(unsigned)id && !(flags() & 512));
    CHECK(t->stop && t->ticks==budget(id) && count>=t->progress && count>0);
    CHECK((t->path & 1)==here && cookie==UINT64_C(0x1234abcd00000000)+(unsigned)id);
    __asm__ volatile("int $48" ::: "memory","cc");
    fail(__LINE__);
}

// An idle stack always resumes its own C caller. We cannot publish the
// suspended frame to the peer while this routine is still on its stack.
struct context *k3_dispatch(struct context *ctx, int hardware) {
    unsigned here=lapic_cpu();
    CHECK(here<2 && !(flags() & 512) && (uintptr_t)ctx%16==0);
    CHECK(ctx->cs==8 && ctx->ss==16);
    struct processor *p=&cpu[here];
    unsigned id=p->active;
    CHECK(id>=1 && id<=TASKS);
    struct task *t=&tasks[id];
    CHECK(atomic_load(&t->owner)==RUNNING+here);
    if (!p->idle) {
        CHECK(!hardware && !(ctx->flags & 512) && t->frame);
        p->idle=ctx;
        if (t->ticks==budget(id)) t->stop=1;
        else lapic_arm();
        return t->frame;
    }
    CHECK((uintptr_t)ctx>=t->top-(PAGES-1)*FRAME_BYTES);
    CHECK(ctx->rsp<=t->top && ctx->rsp>=(uintptr_t)ctx+sizeof *ctx);
    if (hardware) {
        CHECK(lapic_ack() && (ctx->flags & 512) && !t->stop);
        CHECK(ctx->rip>=(uintptr_t)k3_loop_start && ctx->rip<=(uintptr_t)k3_loop_end);
        uint32_t xmm;
        __builtin_memcpy(&xmm,ctx->fx+160,sizeof xmm);
        CHECK(ctx->r10==tag(id) && ctx->rdi==tag(id) && xmm==tag(id));
        CHECK(ctx->rsi==(uintptr_t)&t->stop && ctx->r11>=t->progress);
        CHECK(t->ticks<budget(id));
        if (t->ticks && (t->path & 1)!=here) ++t->migrations;
        t->path=(t->path<<1)|here;
        t->progress=ctx->r11;
        ++t->ticks;
        ++p->ticks;
        t->frame=ctx;
    } else {
        CHECK(t->stop && t->ticks==budget(id) && !(ctx->flags & 512));
        ++p->exits;
        t->frame=NULL;
    }
    struct context *idle=p->idle;
    p->idle=NULL;
    return idle;
}

static void dispatch_one(unsigned here) {
    const struct queue *q=&queues[here];
    unsigned id=q->pop(0);
    struct task *t=claim(id,READY+here,RUNNING+here);
    struct processor *p=&cpu[here];
    CHECK(!p->idle && !p->active && !t->stop && !(flags() & 512));
    p->active=id;
    __asm__ volatile("int $48" ::: "memory","cc");
    CHECK(!p->idle && p->active==id && !(flags() & 512));
    p->active=0;
    if (t->frame) {
        claim(id,RUNNING+here,READY+here);
        CHECK(q->push(id)==1);
    } else {
        claim(id,RUNNING+here,EXITED);
    }
}

// One mailbox per sender per rendezvous. No lock or peer queue access.
// Publishing size precedes deciding how many tasks to offer. Publishing
// the batch hands over the saved contexts and stack contents as well.
struct mailbox {
    atomic_uint size_ready, batch_ready;
    int size, sent;
    unsigned ids[TASKS];
};
static struct mailbox mail[2][2];
static void balance(unsigned here, unsigned round) {
    const struct queue *q=&queues[here];
    struct mailbox *outbox=&mail[round][here], *peer=&mail[round][here^1];
    CHECK(!cpu[here].active && !(flags() & 512));
    outbox->size=q->count(0);
    signal(&outbox->size_ready);
    await(&peer->size_ready);
    int n=q->share(peer->size);
    CHECK(n>=0 && n<=TASKS);
    for (int i=0; i<n; ++i) {
        unsigned id=q->pop(0);
        struct task *t=claim(id,READY+here,TRANSIT+here);
        CHECK(t->ticks>0 && t->ticks<budget(id) && t->frame);
        outbox->ids[i]=id;
    }
    outbox->sent=n;
    signal(&outbox->batch_ready);
    await(&peer->batch_ready);
    CHECK(peer->sent>=0 && peer->sent<=TASKS);
    for (int i=0; i<peer->sent; ++i) {
        unsigned id=peer->ids[i];
        claim(id,TRANSIT+(here^1),READY+here);
        CHECK(q->push(id)==1);
    }
}

static void run(unsigned here) {
    __asm__ volatile("lidt %0" :: "m"(descriptor) : "memory");
    CHECK(lapic_init(here));
    const struct queue *q=&queues[here];
    CHECK(q->count(0)==0);
    if (here==FIRST_CPU) {
        for (unsigned id=1; id<=TASKS; ++id) {
            claim(id,0,READY+here);
            CHECK(q->push(id)==1);
        }
    }
    // One preemption for every worker before the first rebalance. The
    // second rebalance follows two more passes, including short-task exits.
    for (int lap=0; lap<3; ++lap) {
        int size=q->count(0);
        CHECK(size>=0 && size<=TASKS);
        for (int i=0; i<size; ++i) dispatch_one(here);
        if (lap==0 || lap==2) balance(here,lap/2);
    }
    while (q->count(0)>0) dispatch_one(here);
    CHECK(q->count(0)==0 && q->pop(0)==0 && !cpu[here].active);
    lapic_stop();
}

void ap_worker(void) {
    await(&started);
    run(1);
    signal(&finished);
    await(&unmapped);
    for (int id=1; id<=TASKS; ++id) {
        for (unsigned i=1; i<=PAGES; ++i) {
            uintptr_t va=0x400000+(guard(id)+i)*FRAME_BYTES;
            __asm__ volatile("invlpg (%0)" :: "r"(va) : "memory");
        }
    }
    signal(&flushed);
}

static void reclaim(void) {
    int32_t frames[TASKS*PAGES];
    unsigned count=0;
    for (int id=1; id<=TASKS; ++id) {
        CHECK(!window_pt[guard(id)] && !window_pt[guard(id+1)]);
        for (unsigned i=1; i<=PAGES; ++i) {
            unsigned slot=guard(id)+i;
            CHECK(window_pt[slot] & 1);
            frames[count++]=(int32_t)(window_pt[slot]>>12);
            map_page(slot,0);
        }
    }
    signal(&unmapped);
    await(&flushed);
    for (unsigned i=0; i<count; ++i) CHECK(nirmal_export_release(frames[i])==1);
}

int smp_probe(void) {
    int before=nirmal_export_count(0);
    CHECK(!(flags() & 512) && in(0x21)==0xff && in(0xa1)==0xff);
    for (int id=1; id<=TASKS; ++id) {
        tasks[id].frame=new_stack(id,worker,&tasks[id].top);
        CHECK(tasks[id].frame);
    }
    CHECK(nirmal_export_count(0)==before-TASKS*PAGES);
    struct idtr previous;
    __asm__ volatile("sidt %0" : "=m"(previous));
    CHECK(previous.limit>=15*sizeof(struct gate)-1);
    idt[14]=((const struct gate *)previous.base)[14];
    install(idt,VECTOR,k3_request);
    install(idt,LAPIC_TIMER_VECTOR,k3_irq);
    install(idt,LAPIC_SPURIOUS_VECTOR,k3_spurious);
    CHECK(launch_ap());
    signal(&started);
    run(0);
    await(&finished);
    CHECK(cpu[FIRST_CPU].ticks==11 && cpu[FIRST_CPU^1].ticks==10);
    CHECK(cpu[FIRST_CPU].exits==4 && cpu[FIRST_CPU^1].exits==2);
    CHECK(mail[0][FIRST_CPU].sent==3 && mail[1][FIRST_CPU^1].sent==1);
    CHECK(!mail[0][FIRST_CPU^1].sent && !mail[1][FIRST_CPU].sent);
    unsigned moves=0;
    for (unsigned id=1; id<=TASKS; ++id) {
        struct task *t=&tasks[id];
        CHECK(atomic_load(&t->owner)==EXITED && !t->frame && t->stop);
        // In the CPU-0-first case the sampled CPU paths must be 01100
        // for task 1, 01111 for 2 and 3, and 00 for the shorter workers.
        unsigned expected=id==1 ? 12 : id<=3 ? 15 : 0;
        if (FIRST_CPU) expected^=(1u<<budget(id))-1;
        CHECK(t->ticks==budget(id) && t->path==expected && t->progress>0);
        moves+=t->migrations;
    }
    CHECK(moves==4);
    reclaim();
    CHECK(nirmal_export_count(0)==before);
    __asm__ volatile("lidt %0" :: "m"(previous) : "memory");
    say("NIRMAL_MIGRATE_OK first="); decimal(FIRST_CPU);
    say(" ticks="); decimal(cpu[0].ticks); say(","); decimal(cpu[1].ticks);
    say(" moves="); decimal(moves);
    say(" exits="); decimal(cpu[0].exits+cpu[1].exits);
    say(" reclaimed="); decimal(TASKS*PAGES); say("\n");
    return 0;
}
