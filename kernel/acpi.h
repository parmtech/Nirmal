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
        // Fuzz-found: a corrupt length must never make validation
        // read past the 36-byte structure the caller guarantees.
        if (r->length != 36) return 0;
        sum = 0;
        for (uint32_t i = 0; i < r->length; ++i) sum += bytes[i];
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


// ACPI System Description Table header (RSDT/XSDT/MADT/...). Every
// table the kernel follows from the RSDP must pass this first:
// known signature, length covering the header and bounded, and the
// whole table checksumming to zero. MADT entries are then walked
// with explicit bounds so a corrupt length can never run away.
struct sdt_header {
    char signature[4];
    uint32_t length;
    uint8_t revision;
    uint8_t checksum;
    char oem[6];
    char oem_table[8];
    uint32_t oem_revision;
    uint32_t creator;
    uint32_t creator_revision;
};
static inline int sdt_valid(const struct sdt_header *t, const char *sig) {
    if (!t || !sig) return 0;
    for (int i = 0; i < 4; ++i)
        if (t->signature[i] != sig[i]) return 0;
    if (t->length < sizeof(struct sdt_header) || t->length > 0x100000)
        return 0;
    unsigned sum = 0;
    const uint8_t *bytes = (const uint8_t *)t;
    for (uint32_t i = 0; i < t->length; ++i) sum += bytes[i];
    return (sum & 0xff) == 0;
}
// MADT: header + LAPIC address + flags, then variable entries
// {type, length}. Count enabled local APIC entries (type 0, flag 1)
// with every step bounds-checked; -1 on any malformed entry.
static inline int madt_cpu_count(const struct sdt_header *t) {
    if (!sdt_valid(t, "APIC") || t->length < 44) return -1;
    const uint8_t *bytes = (const uint8_t *)t;
    uint32_t at = 44;
    int cpus = 0;
    while (at + 2 <= t->length) {
        uint8_t type = bytes[at], len = bytes[at + 1];
        if (len < 2 || at + len > t->length) return -1;
        if (type == 0) {
            if (len < 8) return -1;
            uint32_t flags = (uint32_t)bytes[at + 4] |
                             ((uint32_t)bytes[at + 5] << 8) |
                             ((uint32_t)bytes[at + 6] << 16) |
                             ((uint32_t)bytes[at + 7] << 24);
            if (flags & 1) ++cpus;
        }
        at += len;
    }
    return at == t->length ? cpus : -1;
}

#endif
