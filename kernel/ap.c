// SPDX-License-Identifier: Apache-2.0
// Fixed QEMU PC topology only. CPU 0 starts CPU 1 once, after K2, with
// interrupts masked. Both CPUs use the same VA for their own local APIC.
#include <stdatomic.h>
#include <stdint.h>
#include "lapic.h"
#include "mmio.h"

extern volatile uint64_t window_pt[512];
extern const uint8_t ap_stub[], ap_stub_end[];
_Atomic uint32_t ap_online;

enum {
    AP_PAGE = 8, APIC_SLOT = 64, APIC_VA = 0x400000 + APIC_SLOT * 4096,
    ID = 0x20, TPR = 0x80, EOI = 0xb0, SVR = 0xf0, ISR = 0x100,
    ICR_LOW = 0x300, ICR_HIGH = 0x310, LVT_TIMER = 0x320,
    INITIAL_COUNT = 0x380, DIVIDE = 0x3e0,
    SOFTWARE_ENABLE = 1u << 8, MASKED = 1u << 16, DIVIDE_BY_16 = 3,
    TIMER_ISR = ISR + (LAPIC_TIMER_VECTOR / 32) * 16,
    TIMER_BIT = 1u << (LAPIC_TIMER_VECTOR % 32)
};
static volatile uint32_t *const lapic = (volatile uint32_t *)(uintptr_t)APIC_VA;

static int xapic_enabled(unsigned cpu) {
    uint32_t low, high;
    __asm__ volatile("rdmsr" : "=a"(low), "=d"(high) : "c"(0x1b));
    // IA32_APIC_BASE at the PC MMIO address, xAPIC enabled, BSP only on 0.
    return !high && (low & 0xffffff00u) == (cpu ? 0xfee00800u : 0xfee00900u);
}

unsigned lapic_cpu(void) {
    return lapic[ID / 4] >> 24;
}

void lapic_stop(void) {
    lapic[LVT_TIMER / 4] = MASKED | LAPIC_TIMER_VECTOR;
    lapic[INITIAL_COUNT / 4] = 0;
}

int lapic_init(unsigned expected_id) {
    if (expected_id > 1 || !xapic_enabled(expected_id) || lapic_cpu() != expected_id)
        return 0;
    lapic_stop();
    lapic[SVR / 4] |= SOFTWARE_ENABLE | LAPIC_SPURIOUS_VECTOR;
    lapic[TPR / 4] = 0;
    lapic[DIVIDE / 4] = DIVIDE_BY_16;
    lapic[LVT_TIMER / 4] = LAPIC_TIMER_VECTOR; // Unmasked one-shot, still stopped.
    return (lapic[SVR / 4] & SOFTWARE_ENABLE) &&
           !(lapic[TIMER_ISR / 4] & TIMER_BIT);
}

void lapic_arm(void) {
    // Fixed test interval in divided APIC ticks, without wall-clock calibration.
    lapic[INITIAL_COUNT / 4] = 200000;
}

int lapic_ack(void) {
    // Only a delivered hardware vector sets the corresponding in-service bit.
    if (!(lapic[TIMER_ISR / 4] & TIMER_BIT)) return 0;
    lapic[EOI / 4] = 0;
    return !(lapic[TIMER_ISR / 4] & TIMER_BIT);
}

static uint8_t in8(uint16_t port) {
    uint8_t value;
    __asm__ volatile("inb %1,%0" : "=a"(value) : "d"(port));
    return value;
}

static void out8(uint16_t port, uint8_t value) {
    __asm__ volatile("outb %0,%1" :: "a"(value), "d"(port));
}

// Channel 2 one-shot at 1.193182 MHz. Keep the speaker off and restore
// the gate on completion. Channel 0 belongs to the timer probes.
static int wait_pit(uint16_t counts) {
    uint8_t saved = in8(0x61);
    out8(0x61, saved & ~3u);
    out8(0x43, 0xb0);
    out8(0x42, (uint8_t)counts);
    out8(0x42, (uint8_t)(counts >> 8));
    out8(0x61, (saved & ~3u) | 1u);
    int elapsed = 0;
    for (unsigned i = 0; i < 1000000; ++i) {
        if (in8(0x61) & 0x20) {
            elapsed = 1;
            break;
        }
    }
    out8(0x61, saved);
    return elapsed;
}

static int icr_ready(void) {
    for (unsigned i = 0; i < 100000; ++i) {
        if (!(lapic[ICR_LOW / 4] & (1u << 12))) return 1;
        __asm__ volatile("pause");
    }
    return 0;
}

static int send_ipi(uint32_t command) {
    if (!icr_ready()) return 0;
    lapic[ICR_HIGH / 4] = 1u << 24;   // Physical xAPIC ID 1.
    lapic[ICR_LOW / 4] = command;
    return icr_ready();
}

int launch_ap(void) {
    uint32_t a, b, c, d;
    __asm__ volatile("cpuid" : "=a"(a), "=b"(b), "=c"(c), "=d"(d) : "a"(1));
    if (!(d & (1u << 9)) || (b >> 24) != 0 || window_pt[APIC_SLOT]) return 0;
    if (!xapic_enabled(0)) return 0;
    // The LAPIC driver holds a typed capability for exactly this page.
    const struct mmio_cap lapic_cap = {APIC_SLOT, UINT64_C(0xfee00000),
        MMIO_PRESENT | MMIO_RW | MMIO_PWT | MMIO_PCD};
    uint64_t pte = mmio_pte(&lapic_cap);
    if (!pte) return 0;
    window_pt[APIC_SLOT] = pte;
    __asm__ volatile("invlpg (%0)" :: "r"((uintptr_t)APIC_VA) : "memory");
    if (lapic_cpu() != 0) return 0;
    lapic[SVR / 4] |= SOFTWARE_ENABLE | LAPIC_SPURIOUS_VECTOR;

    // The QEMU PC multiboot map begins at 0x9000. Only touch the stub
    // bytes at 0x8000, in the previous bootstrap-reserved page.
    uintptr_t size = (uintptr_t)ap_stub_end - (uintptr_t)ap_stub;
    if (!size || size > 4096) return 0;
    volatile uint8_t *dst = (volatile uint8_t *)(uintptr_t)(AP_PAGE * 4096);
    for (uintptr_t i = 0; i < size; ++i) dst[i] = ap_stub[i];
    __asm__ volatile("mfence" ::: "memory");

    if (!send_ipi(0xc500) || !wait_pit(11932) || !send_ipi(0x8500)) return 0;
    for (unsigned attempt = 0; attempt < 2; ++attempt) {
        if (!send_ipi(0x4600 | AP_PAGE) || !wait_pit(239)) return 0;
        if (atomic_load_explicit(&ap_online, memory_order_acquire)) return 1;
    }
    for (unsigned i = 0; i < 100; ++i) {
        if (!wait_pit(1194)) break;
        if (atomic_load_explicit(&ap_online, memory_order_acquire)) return 1;
    }
    return 0;
}

// --- Runtime IPI + TLB shootdown -------------------------------------
extern uint8_t gate65[];
extern void ipi_entry(void);
static _Atomic uintptr_t shootdown_addr;
static _Atomic unsigned shootdown_ack;

void ipi_install(void) {
    uintptr_t p = (uintptr_t)ipi_entry;
    uint16_t *g = (uint16_t *)gate65;
    g[0] = (uint16_t)p; g[1] = 8; g[2] = 0x8e00; g[3] = (uint16_t)(p >> 16);
    *(uint32_t *)(gate65 + 8) = (uint32_t)(p >> 32);
    *(uint32_t *)(gate65 + 12) = 0;
    __asm__ volatile("mfence" ::: "memory");
}

void ap_enable_ipi(void) {
    // The AP never ran lapic_init in the SMP image: enable its local
    // APIC software bit and accept all priorities before unmasking.
    lapic[SVR / 4] |= SOFTWARE_ENABLE | LAPIC_SPURIOUS_VECTOR;
    lapic[TPR / 4] = 0;
    __asm__ volatile("lidt window_idtr; sti" ::: "memory");
}

// Runs on CPU 1 in interrupt context: invalidate, ack, EOI. No lock,
// no allocation; the only shared state is the two atomics above.
void ipi_handle(void) {
    uintptr_t addr = atomic_load_explicit(&shootdown_addr, memory_order_acquire);
    if (addr) __asm__ volatile("invlpg (%0)" :: "r"(addr) : "memory");
    __asm__ volatile("incq %%gs:16" ::: "memory");
    atomic_fetch_add_explicit(&shootdown_ack, 1, memory_order_release);
    lapic[EOI / 4] = 0;
}

unsigned ipi_acks(void) {
    return atomic_load_explicit(&shootdown_ack, memory_order_acquire);
}

int tlb_shootdown(uintptr_t addr) {
    unsigned before = ipi_acks();
    atomic_store_explicit(&shootdown_addr, addr, memory_order_release);
    __asm__ volatile("invlpg (%0)" :: "r"(addr) : "memory");
    if (!send_ipi(LAPIC_IPI_VECTOR)) return 0;
    for (unsigned i = 0; i < 5000000; ++i) {
        if (ipi_acks() > before) return 1;
        __asm__ volatile("pause");
    }
    return 0;
}

// --- Per-CPU data (GS base) ------------------------------------------
struct percpu {
    uint64_t self;
    uint64_t cpu;
    uint64_t ipi_count;
    uint64_t reserved[5];
} __attribute__((aligned(64)));
static struct percpu percpu_blocks[2];
_Static_assert(sizeof(struct percpu) == 64, "one cache line per CPU");

int percpu_init(unsigned cpu) {
    if (cpu > 1) return 0;
    struct percpu *pc = &percpu_blocks[cpu];
    pc->self = (uint64_t)(uintptr_t)pc;
    pc->cpu = cpu;
    pc->ipi_count = 0;
    uint64_t base = (uint64_t)(uintptr_t)pc;
    __asm__ volatile("wrmsr" :: "c"(0xc0000101u),
                     "a"((uint32_t)base), "d"((uint32_t)(base >> 32)));
    uint64_t seen;
    __asm__ volatile("movq %%gs:0,%0" : "=r"(seen));
    return seen == base;
}

unsigned percpu_ipi(unsigned cpu) {
    return cpu > 1 ? 0 : (unsigned)percpu_blocks[cpu].ipi_count;
}
