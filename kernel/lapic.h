// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_LAPIC_H
#define NIRMAL_LAPIC_H

enum { LAPIC_TIMER_VECTOR = 64, LAPIC_IPI_VECTOR = 65, LAPIC_SPURIOUS_VECTOR = 255 };

// CPU 0 installs the shared MMIO mapping before starting CPU 1.
int launch_ap(void);
unsigned lapic_cpu(void);

// Local to the calling CPU. Install both gates first and keep IF clear
// for configuration, dispatch and acknowledgement.
int lapic_init(unsigned expected_id);
void lapic_arm(void);
int lapic_ack(void);
void lapic_stop(void);

// Runtime IPI + TLB shootdown (CPU 0 -> CPU 1). Zero allocation, no lock
// in the handler, bounded ack wait. Install the gate before launch_ap;
// the AP loads the shared IDT and enables interrupts in its worker.
void ipi_install(void);
int tlb_shootdown(uintptr_t addr);
unsigned ipi_acks(void);
void ap_enable_ipi(void);

// Per-CPU data via GS base: each CPU owns one cache-line block, writes
// only its own, and the IPI handler counts through %gs with no lock.
int percpu_init(unsigned cpu);
unsigned percpu_ipi(unsigned cpu);

#endif
