// SPDX-License-Identifier: Apache-2.0
// Single-CPU x86-64 task adapter and deterministic QEMU acceptance test.
// Scheduler decisions and per-ID accounting live in scheduler.nirmal.
#include "context.h"

extern int32_t nirmal_export_add(int32_t), nirmal_export_step(int32_t);
extern int32_t nirmal_export_clock(int32_t), nirmal_export_state(int32_t);
extern int32_t nirmal_export_current(int32_t), nirmal_export_ticks(int32_t);
extern int32_t nirmal_export_wake(int32_t);
enum { TASKS = 3, LAPS = 6 };
#ifdef WEIGHTED
static const int weight[] = {0,1,2,3};
static const int order[] = {1,2,2,3,3,3};
#else
static const int weight[] = {0,1,1,1};
static const int order[] = {1,2,3};
#endif
enum { LAP = sizeof order / sizeof *order, BURST = LAP * LAPS };

static struct context *saved[TASKS+1];
static uintptr_t high[TASKS+1];
static uint64_t last_count[TASKS+1];
static int samples[TASKS+1];
static volatile int active, done_count, switches, events;
static volatile int k3_done;

static _Noreturn void fail(unsigned line) {
    __asm__ volatile("cli" ::: "memory");
    say("K3_FAIL line="); decimal(line);
    say(" active="); decimal(active);
    say(" events="); decimal(events); say("\n");
    __asm__ volatile("outl %0,$0xf4" :: "a"(0x20));
    for (;;) __asm__ volatile("hlt");
}
#define CHECK(x) do { if (!(x)) fail(__LINE__); } while (0)

static void request(unsigned event) {
    CHECK(!(flags() & 512));
    __asm__ volatile("int $48" : "+a"(event) :: "memory", "cc");
}

// A reschedule uses the same interrupt frame for CPU preemption, voluntary
// yield, sleep, exit and the bootstrap context, which becomes the idle task.
struct context *k3_dispatch(struct context *ctx, int hardware) {
    int old = active;
    CHECK(!(flags() & 512) && (uintptr_t)ctx % 16 == 0);
    CHECK(ctx->cs == 8 && ctx->ss == 16 && old == nirmal_export_current(0));
    if (old) {
        CHECK((uintptr_t)ctx >= high[old] - PAGES * FRAME_BYTES + 4096);
        CHECK(ctx->rsp <= high[old] && ctx->rsp >= (uintptr_t)ctx + sizeof *ctx);
    }
    saved[old] = ctx;
    int event;
    if (hardware) {
        CHECK(ctx->flags & 512);
        out(0x20,0x0b);
        CHECK(in(0x20) == 1);  // IRQ0 is in service
        event = 1;
        if (!k3_done) {
            int now = nirmal_export_clock(0);
            CHECK(old > 0 && now < BURST && old == order[now % LAP]);
            CHECK(ctx->rip >= (uintptr_t)k3_loop_start && ctx->rip <= (uintptr_t)k3_loop_end);
            uint32_t tag = 0x5a000000u + (unsigned)old;
            uint32_t xmm;
            __builtin_memcpy(&xmm, ctx->fx + 160, sizeof xmm);
            CHECK(ctx->r10 == tag && ctx->rdi == tag && xmm == tag);
            CHECK(ctx->r11 >= last_count[old]);
            last_count[old] = ctx->r11;
            samples[old]++;
            if (now + 1 == BURST) k3_done = 1;
        } else {
            CHECK(old == 0);
        }
        if (k3_done) out(0x21,0xff);
    } else {
        CHECK(!(ctx->flags & 512) && ctx->rax <= 1000003 && ctx->rax != 1);
        event = (int)ctx->rax;
        CHECK(k3_done || (!old && event == 0 && !events));
    }
    int next = nirmal_export_step(event);
    CHECK(next >= 0 && next <= TASKS && saved[next]);
    if (hardware) out(0x20,0x20);
    if (event == 3) done_count++;
    if (next != old) switches++;
    events++;
    active = next;
    return saved[next];
}

static _Noreturn void worker(int id) {
    volatile uint64_t local = UINT64_C(0x1234567800000000) + (unsigned)id;
    CHECK(id == active && id >= 1 && id <= TASKS);
    // STI inside k3_busy enables the timer only after setting the sentinels.
    uint64_t count = k3_busy(0x5a000000u + (unsigned)id, &k3_done);
    CHECK(k3_done && count > 0 && count >= last_count[id] && active == id);
    CHECK(samples[id] == weight[id] * LAPS && nirmal_export_clock(0) == BURST);
    CHECK(local == UINT64_C(0x1234567800000000) + (unsigned)id);

    // With the timer masked, these transitions have an exact order.
    if (id == 1) {
        request(2); // yield to 2, which sleeps, then 3 sleeps
        CHECK(nirmal_export_state(2) == 2 && nirmal_export_state(3) == 2);
        request(5); // sleep two ticks, forcing the first idle interval
        CHECK(nirmal_export_clock(0) == BURST+2);
        CHECK(nirmal_export_state(2) == 3 && nirmal_export_state(3) == 3);
    } else if (id == 2) {
        request(6); // three ticks requested, explicitly woken after one
        CHECK(nirmal_export_clock(0) == BURST+1 && nirmal_export_state(3) == 3);
    } else {
        request(4); // sleep one tick
        CHECK(nirmal_export_clock(0) == BURST+1 && nirmal_export_state(1) == 2);
        CHECK(nirmal_export_wake(2) == 1 && nirmal_export_wake(2) == -1);
    }
    CHECK(active == id && local == UINT64_C(0x1234567800000000) + (unsigned)id);
    request(3);
    fail(__LINE__); // An exited context must never run again.
}

static struct gate idt[VECTOR+1] __attribute__((aligned(16)));
static void prepare(int id) {
    saved[id]=new_stack(id,worker,&high[id]);
    CHECK(saved[id]);
    CHECK(nirmal_export_add(weight[id])==id);
}
static void reclaim(int id) {
    CHECK(nirmal_export_state(id)==3 && !window_pt[guard(id)]);
    saved[id]=NULL;
    for (unsigned i=1; i<=PAGES; ++i) {
        unsigned slot=guard(id)+i;
        int32_t frame=(int32_t)(window_pt[slot]>>12);
        map_page(slot,0);
        CHECK(nirmal_export_release(frame)==1);
    }
}

int tasks_probe(void) {
    int before=nirmal_export_count(0);
    CHECK(before >= TASKS*PAGES && !(flags() & 512));
    for (int id=1; id<=TASKS; ++id) prepare(id);
    CHECK(nirmal_export_count(0)==before-TASKS*PAGES);
    // Keep K2's fault gate active and restore its original IDT on return.
    struct idtr previous;
    __asm__ volatile("sidt %0" : "=m"(previous));
    CHECK(previous.limit >= 15 * sizeof(struct gate) - 1);
    idt[14] = ((const struct gate *)previous.base)[14];
    CHECK(idt[14].attr == 0x8e00);
    install(idt,32,k3_irq);
    install(idt,VECTOR,k3_request);
    const struct idtr descriptor={sizeof(idt)-1,(uintptr_t)idt};
    __asm__ volatile("lidt %0" :: "m"(descriptor) : "memory");
    // K2 initialized the PIT and PIC and left IRQ0 masked.
    out(0x21,0xfe);
    request(0);
    CHECK(active==0 && k3_done);
    while (done_count < TASKS) {
        CHECK(nirmal_export_clock(0) < BURST+2);
        out(0x21,0xfe);
        __asm__ volatile("sti; hlt; cli" ::: "memory");
        CHECK(active==0);
    }
    CHECK(nirmal_export_ticks(0)==2 && nirmal_export_clock(0)==BURST+2);
    for (int id=1; id<=TASKS; ++id) {
        CHECK(nirmal_export_ticks(id)==weight[id]*LAPS);
        reclaim(id);
    }
    CHECK(nirmal_export_count(0)==before && switches==LAPS*TASKS+10);
    CHECK(!(flags() & 512) && in(0x21)==0xff);
    __asm__ volatile("lidt %0" :: "m"(previous) : "memory");
    struct idtr restored;
    __asm__ volatile("sidt %0" : "=m"(restored));
    CHECK(restored.base==previous.base && restored.limit==previous.limit);
    say("NIRMAL_SCHED_OK ticks=");
    decimal(BURST+2);
    say(" shares=");
    for (int id=1; id<=TASKS; ++id) {
        if (id!=1) say(",");
        decimal(nirmal_export_ticks(id));
    }
    say(" idle=2 switches="); decimal(switches);
    say(" resumed=3 reclaimed=12\n");
    return 0;
}
