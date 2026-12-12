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
    puts("acpi PASS (RSDP signature, checksum, bounded scan)");
    return 0;
}
