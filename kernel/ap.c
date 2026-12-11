// SPDX-License-Identifier: Apache-2.0
// Fixed QEMU PC topology only. CPU 0 starts CPU 1 once, after K2. IRQs
// stay masked. The frame allocator never owns physical memory below 2 MiB.
#include <stdatomic.h>
#include <stdint.h>

extern volatile uint64_t window_pt[512];
extern const uint8_t ap_stub[], ap_stub_end[];
_Atomic uint32_t ap_online;

enum {
    AP_PAGE = 8, APIC_SLOT = 64, APIC_VA = 0x400000 + APIC_SLOT * 4096,
    ID = 0x20, SVR = 0xf0, ICR_LOW = 0x300, ICR_HIGH = 0x310
};
static volatile uint32_t *const lapic = (volatile uint32_t *)(uintptr_t)APIC_VA;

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
    __asm__ volatile("rdmsr" : "=a"(a), "=d"(d) : "c"(0x1b));
    // Require the enabled BSP in xAPIC mode and the standard PC MMIO base.
    if (d || (a & 0xffffff00u) != 0xfee00900u) return 0;
    window_pt[APIC_SLOT] = UINT64_C(0xfee0001b); // Present, RW, PWT, PCD.
    __asm__ volatile("invlpg (%0)" :: "r"((uintptr_t)APIC_VA) : "memory");
    if ((lapic[ID / 4] >> 24) != 0) return 0;
    lapic[SVR / 4] |= 0x1ff;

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
