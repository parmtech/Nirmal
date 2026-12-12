// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_ACPI_H
#define NIRMAL_ACPI_H
#include <stdint.h>

// ACPI RSDP discovery, first step toward real-hardware device
// discovery instead of fixed QEMU addresses. The RSDP lives in the
// EBDA or the BIOS area 0xE0000..0xFFFFF, 16-byte aligned, signature
// "RSD PTR ", and the first 20 bytes checksum to zero. Validation is
// pure: a candidate is accepted only with signature, checksum and a
// sane revision; anything else is rejected, never guessed at.
struct rsdp {
    char signature[8];      // "RSD PTR "
    uint8_t checksum;
    char oem[6];
    uint8_t revision;
    uint32_t rsdt;          // physical address of RSDT
    uint32_t length;        // revision >= 2
    uint64_t xsdt;          // revision >= 2
    uint8_t ext_checksum;
    uint8_t reserved[3];
};

static inline int rsdp_valid(const struct rsdp *r) {
    static const char sig[8] = {'R', 'S', 'D', ' ', 'P', 'T', 'R', ' '};
    if (!r) return 0;
    for (int i = 0; i < 8; ++i)
        if (r->signature[i] != sig[i]) return 0;
    unsigned sum = 0;
    const uint8_t *bytes = (const uint8_t *)r;
    for (int i = 0; i < 20; ++i) sum += bytes[i];
    if (sum & 0xff) return 0;
    if (r->revision >= 2) {
        if (r->length < 36) return 0;
        sum = 0;
        for (uint32_t i = 0; i < r->length && i < 4096; ++i) sum += bytes[i];
        if (sum & 0xff) return 0;
    }
    return r->rsdt != 0 || r->xsdt != 0;
}

// Scan a physical range (identity-mapped low memory) for a valid RSDP.
// Returns its address or 0. Bounded: at most the 128 KiB BIOS area.
static inline uintptr_t rsdp_scan(uintptr_t begin, uintptr_t end) {
    if (end <= begin || end - begin > 0x20000) return 0;
    for (uintptr_t at = begin; at + 36 <= end; at += 16)
        if (rsdp_valid((const struct rsdp *)at)) return at;
    return 0;
}

#endif
