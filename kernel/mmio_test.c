// SPDX-License-Identifier: Apache-2.0
// Hosted checks for the typed MMIO capability (kernel/mmio.h).
#include "mmio.h"
#include <assert.h>
#include <stdio.h>

int main(void) {
    const struct mmio_cap lapic = {64, UINT64_C(0xfee00000),
                                   MMIO_PRESENT | MMIO_RW | MMIO_PWT | MMIO_PCD};
    uint64_t pte = mmio_pte(&lapic);
    assert(pte == (UINT64_C(0xfee00000) | MMIO_NX | 0x1b));
    assert(mmio_offset_ok(&lapic, 0) && mmio_offset_ok(&lapic, 0x3f0));
    assert(!mmio_offset_ok(&lapic, 4096) && !mmio_offset_ok(&lapic, 2));
    assert(!mmio_offset_ok(NULL, 0));

    // Every misuse is rejected before a PTE exists.
    const struct mmio_cap bad[] = {
        {512, UINT64_C(0xfee00000), MMIO_PRESENT | MMIO_RW}, // slot outside
        {64, 0, MMIO_PRESENT | MMIO_RW},                     // no device
        {64, UINT64_C(0xfee00001), MMIO_PRESENT | MMIO_RW},  // unaligned
        {64, UINT64_C(0xfee00000), MMIO_RW},                 // not present
        {64, UINT64_C(0xfee00000), MMIO_PRESENT | 4},        // USER flag
        {64, UINT64_C(0xfee00000), MMIO_PRESENT | 128},      // large page
        {64, UINT64_C(0xfee00000), MMIO_NX | MMIO_PRESENT},  // NX smuggled
    };
    for (unsigned i = 0; i < sizeof bad / sizeof *bad; ++i)
        assert(mmio_pte(&bad[i]) == 0);
    assert(mmio_pte(NULL) == 0);
    // DMA capability: one owned frame, one direction, bounded length.
    const struct dma_cap disk = {1024, 512, DMA_FROM_DEVICE};
    assert(dma_cap_ok(&disk) && dma_phys(&disk) == UINT64_C(1024) << 12);
    const struct dma_cap bad_dma[] = {
        {511, 512, DMA_FROM_DEVICE},   // reserved low memory
        {32768, 512, DMA_FROM_DEVICE}, // above RAM cap
        {1024, 0, DMA_FROM_DEVICE},    // empty transfer
        {1024, 4097, DMA_FROM_DEVICE}, // crosses the frame
        {1024, 512, 0},                // no direction
        {1024, 512, 3},                // both directions smuggled
    };
    for (unsigned i = 0; i < sizeof bad_dma / sizeof *bad_dma; ++i)
        assert(!dma_cap_ok(&bad_dma[i]) && dma_phys(&bad_dma[i]) == 0);
    assert(!dma_cap_ok(NULL));
    puts("mmio PASS (typed capability, one device page, misuse rejected)");
    return 0;
}
