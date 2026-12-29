// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_VOLUME_POLL_H
#define NIRMAL_VOLUME_POLL_H
// Shared with the scripted port test. The caller supplies get8 and REJECT.
// QEMU cache flush can block on host storage after ordinary PIO has finished.
// These are poll budgets, not wall-clock deadlines.
enum { PORT=0x1f0, ALT=0x3f6, BSY=0x80, READY=0x40, DF=0x20, DRQ=8, ERR=1,
       PIO_POLLS=2000000, FLUSH_POLLS=4*PIO_POLLS };

static int wait_status(unsigned data, unsigned limit) {
    for (unsigned i=0; i<4; ++i) (void)get8(ALT);
    // Let the emulator's I/O worker complete a pending write or flush.
    // Bound the poll and never replay an operation with uncertain outcome.
    for (unsigned i=0; i<limit; ++i) {
        uint8_t status=get8(PORT+7);
        volume_status=status;
        if (status==0 || status==0xff) REJECT();
        if (!(status & BSY)) {
            if (status & (DF|ERR)) REJECT();
            if ((status & (READY|DRQ))==(READY|data)) return 1;
        }
#if defined(__x86_64__)
        if ((i & 15)==15) __asm__ volatile("pause");
#endif
    }
    REJECT();
}

#endif
