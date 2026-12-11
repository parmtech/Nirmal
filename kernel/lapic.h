// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_LAPIC_H
#define NIRMAL_LAPIC_H

enum { LAPIC_TIMER_VECTOR = 64, LAPIC_SPURIOUS_VECTOR = 255 };

// CPU 0 installs the shared MMIO mapping before starting CPU 1.
int launch_ap(void);
unsigned lapic_cpu(void);

// Local to the calling CPU. Install both gates first and keep IF clear
// for configuration, dispatch and acknowledgement.
int lapic_init(unsigned expected_id);
void lapic_arm(void);
int lapic_ack(void);
void lapic_stop(void);

#endif
