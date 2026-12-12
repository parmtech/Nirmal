// SPDX-License-Identifier: Apache-2.0
// Reliability: fuzz the pure validators (ACPI RSDP/SDT/MADT, MMIO
// and DMA capabilities) with random corruption. Invariant: a
// validator may accept or reject, but never crash, never read out
// of bounds (run under ASan in CI-style invocation), and a table
// with a broken checksum must never be accepted.
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "acpi.h"
#include "mmio.h"

static uint64_t rng_state = 0x123456789abcdefULL;
static uint32_t rnd(void) {
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return (uint32_t)rng_state;
}

int main(void) {
    enum { ITERS = 2000000 };
    long accepted = 0, rejected = 0, bad_accept = 0;
    for (int it = 0; it < ITERS; ++it) {
        uint8_t buf[512];
        for (unsigned i = 0; i < sizeof buf; ++i) buf[i] = (uint8_t)rnd();
        // Half the time, start from a valid RSDP then corrupt it.
        if (it & 1) {
            memcpy(buf, "RSD PTR ", 8);
            buf[15] = 0;  // revision 0
            buf[16] = 0x00; buf[17] = 0x10; buf[18] = 0; buf[19] = 0;
            unsigned sum = 0;
            for (int i = 0; i < 20; ++i) if (i != 8) sum += buf[i];
            buf[8] = (uint8_t)(256 - (sum & 0xff));
            int flips = 1 + (int)(rnd() % 4);
            for (int f = 0; f < flips; ++f)
                buf[rnd() % 36] ^= (uint8_t)(1u << (rnd() % 8));
        }
        if (rsdp_valid((const struct rsdp *)buf)) {
            accepted++;
            unsigned sum = 0;
            for (int i = 0; i < 20; ++i) sum += buf[i];
            if (sum & 0xff) bad_accept++;
        } else {
            rejected++;
        }
        // SDT/MADT on the same garbage: must return, never run away.
        (void)sdt_valid((const struct sdt_header *)buf, "APIC");
        (void)madt_cpu_count((const struct sdt_header *)buf);
        // Capability validators on random descriptors.
        struct mmio_cap cap = {rnd() % 1024, ((uint64_t)rnd() << 12) | (rnd() & 4095),
                               rnd() % 64};
        (void)mmio_pte(&cap);
        struct dma_cap dma = {(int32_t)rnd(), rnd() % 8192, rnd() % 4};
        (void)dma_cap_ok(&dma);
    }
    printf("fuzz validators iters=%d accepted=%ld rejected=%ld bad-accept=%ld\n",
           ITERS, accepted, rejected, bad_accept);
    return bad_accept != 0;
}
