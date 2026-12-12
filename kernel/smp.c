// SPDX-License-Identifier: Apache-2.0
// QEMU PC, one bootstrap CPU and one secondary. The Nirmal job is pure.
// No mutable Nirmal scheduler state is shared across CPUs.
#include <stdint.h>
#include <stdatomic.h>

extern int launch_ap(void);
extern void ipi_install(void);
extern int tlb_shootdown(uintptr_t);
extern unsigned ipi_acks(void);
extern void ap_enable_ipi(void);
extern int percpu_init(unsigned);
extern unsigned percpu_ipi(unsigned);
extern int32_t nirmal_export_job(int32_t);
_Static_assert(ATOMIC_INT_LOCK_FREE == 2, "atomic job counters must be lock-free");

enum { BATCH = 128, ROUNDS = 32, JOBS = BATCH * ROUNDS };
static atomic_uint next[ROUNDS], ready[2], owner[JOBS], finished, error;
static uint32_t result[JOBS], completed[2];

static void message(const char *p) {
    while (*p) {
        uint8_t status;
        do {
            __asm__ volatile("inb %1,%0" : "=a"(status) : "d"((uint16_t)0x3fd));
        } while (!(status & 0x20));
        __asm__ volatile("outb %0,%1" :: "a"((uint8_t)*p++), "d"((uint16_t)0x3f8));
    }
}
static uint64_t rdtsc(void) {
    unsigned lo, hi;
    __asm__ volatile("rdtsc" : "=a"(lo), "=d"(hi));
    return ((uint64_t)hi << 32) | lo;
}
static void decimal(uint64_t value) {
    char digits[24];
    unsigned i = sizeof digits - 1;
    digits[i] = 0;
    digits[--i] = '\n';
    do { digits[--i] = (char)('0' + value % 10); value /= 10; } while (value);
    message(digits + i);
}
static unsigned cpu_id(void) {
    unsigned a,b,c,d;
    __asm__ volatile("cpuid" : "=a"(a), "=b"(b), "=c"(c), "=d"(d) : "a"(1), "c"(0));
    return b >> 24;
}
static int wait_for(atomic_uint *counter, unsigned target) {
    for (unsigned n=0; n<5000000; ++n) {
        if (atomic_load_explicit(&error, memory_order_acquire)) return 0;
        if (atomic_load_explicit(counter, memory_order_acquire)>=target) return 1;
        __asm__ volatile("pause");
    }
    atomic_store(&error,1);
    return 0;
}
static void run(unsigned cpu) {
    if (cpu_id() != cpu) {
        atomic_store(&error,1);
        return;
    }
    for (unsigned r=0; r<ROUNDS; ++r) {
        // A rendezvous after the first claim guarantees participation on
        // both CPUs, without assuming that they advance at the same rate.
        unsigned ticket = atomic_fetch_add_explicit(&next[r],1,memory_order_relaxed);
        atomic_store_explicit(&ready[cpu],r+1,memory_order_release);
        if (!wait_for(&ready[cpu^1],r+1)) return;
        while (ticket < BATCH) {
            unsigned job=r*BATCH+ticket;
            if (atomic_exchange_explicit(&owner[job],cpu+1,memory_order_relaxed)) {
                atomic_store(&error,1);
                return;
            }
            result[job]=(uint32_t)nirmal_export_job((int32_t)job);
            completed[cpu]++;
            ticket=atomic_fetch_add_explicit(&next[r],1,memory_order_relaxed);
        }
    }
}
void ap_worker(void) {
    if (!percpu_init(1)) { atomic_store(&error,1); atomic_store_explicit(&finished,1,memory_order_release); return; }
    ap_enable_ipi();
    run(1);
    atomic_store_explicit(&finished,1,memory_order_release);
}
int smp_probe(void) {
    message("K3_AP_START\n");
    ipi_install();
    if (!percpu_init(0)) return 1;
    if (cpu_id()!=0 || !launch_ap()) { message("K3_AP_OFFLINE\n"); return 1; }
    // Runtime IPI + TLB shootdown: 32 bounded, zero-alloc shootdowns of
    // the window slot-1 address while CPU 1 works; every one must ack.
    uint64_t ipi_begin = rdtsc();
    for (unsigned i=0; i<32; ++i)
        if (!tlb_shootdown(0x401000)) { message("K3_IPI_FAIL\n"); return 1; }
    uint64_t ipi_cycles = (rdtsc() - ipi_begin) / 32;
    message("K3_IPI_CYCLES_PER_SHOOTDOWN=");
    decimal(ipi_cycles);
    if (ipi_acks()!=32 || percpu_ipi(1)!=32 || percpu_ipi(0)!=0) { message("K3_IPI_FAIL\n"); return 1; }
    run(0);
    if (!wait_for(&finished,1) || atomic_load(&error)) {
        message("K3_SMP_SYNC_FAIL\n");
        return 1;
    }
    if (completed[0]<ROUNDS || completed[1]<ROUNDS || completed[0]+completed[1]!=JOBS)
        return 1;
    unsigned totals[2]={0,0};
    for (unsigned j=0; j<JOBS; ++j) {
        unsigned who=atomic_load(&owner[j]);
        if (who<1 || who>2) return 1;
        totals[who-1]++;
        uint64_t x=j+1;
        for (unsigned k=0; k<16; ++k) x=(x*73+j+k)%65521;
        if (result[j]!=x) { message("K3_SMP_RESULT_FAIL\n"); return 1; }
    }
    if (completed[0]!=totals[0] || completed[1]!=totals[1]) return 1;
    message("NIRMAL_SMP_OK cpus=2 jobs=4096 rounds=32 duplicates=0 ipi=32\n");
    return 0;
}
