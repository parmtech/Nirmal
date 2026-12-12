// SPDX-License-Identifier: Apache-2.0
// Hosted checks for ACPI RSDP validation (kernel/acpi.h).
#include "acpi.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

static void fix_checksum(struct rsdp *r) {
    r->checksum = 0;
    unsigned sum = 0;
    const uint8_t *b = (const uint8_t *)r;
    for (int i = 0; i < 20; ++i) sum += b[i];
    r->checksum = (uint8_t)(0 - (sum & 0xff));
}

int main(void) {
    static uint8_t area[4096];
    struct rsdp *r = (struct rsdp *)(area + 256);
    memcpy(r->signature, "RSD PTR ", 8);
    memcpy(r->oem, "NIRMAL", 6);
    r->revision = 0;
    r->rsdt = 0x1234000;
    fix_checksum(r);
    assert(rsdp_valid(r));
    assert(rsdp_scan((uintptr_t)area, (uintptr_t)area + sizeof area) ==
           (uintptr_t)r);

    // Corruption, bad signature and empty table pointer all reject.
    r->oem[0] ^= 1;
    assert(!rsdp_valid(r));
    r->oem[0] ^= 1;
    r->signature[0] = 'X';
    fix_checksum(r);
    assert(!rsdp_valid(r));
    memcpy(r->signature, "RSD PTR ", 8);
    r->rsdt = 0;
    fix_checksum(r);
    assert(!rsdp_valid(r));
    assert(!rsdp_valid(NULL));
    assert(rsdp_scan(0, 0x30000) == 0); // range too large: bounded
    // MADT with two enabled CPUs and one disabled, plus corruption.
    static uint8_t madt_area[256];
    struct sdt_header *madt = (struct sdt_header *)madt_area;
    memcpy(madt->signature, "APIC", 4);
    madt->length = 44 + 8 * 3;
    madt->revision = 1;
    for (int i = 0; i < 3; ++i) {
        uint8_t *e = madt_area + 44 + 8 * i;
        e[0] = 0; e[1] = 8; e[2] = (uint8_t)i; e[3] = (uint8_t)i;
        e[4] = i < 2 ? 1 : 0; // third CPU disabled
    }
    madt->checksum = 0;
    unsigned sum = 0;
    for (uint32_t i = 0; i < madt->length; ++i) sum += madt_area[i];
    madt->checksum = (uint8_t)(0 - (sum & 0xff));
    assert(sdt_valid(madt, "APIC") && !sdt_valid(madt, "RSDT"));
    assert(madt_cpu_count(madt) == 2);
    madt_area[44 + 1] = 0; // zero-length entry: malformed
    madt->checksum = 0;
    sum = 0;
    for (uint32_t i = 0; i < madt->length; ++i) sum += madt_area[i];
    madt->checksum = (uint8_t)(0 - (sum & 0xff));
    assert(madt_cpu_count(madt) == -1);
    puts("acpi PASS (RSDP signature, checksum, bounded scan)");
    return 0;
}
