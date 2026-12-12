// SPDX-License-Identifier: Apache-2.0
// K4 accepts one fixed ELF64 layout. No interpreter, relocations or BSS.
#include "loader.h"

enum { PAGE = 4096, CODE = 0x800000, ELF_HEADER = 64, PROGRAM_HEADER = 56 };

// Embedded files may start at any byte alignment.
static uint16_t read16(const uint8_t *p) {
    return p[0] | (uint16_t)p[1] << 8;
}

static uint32_t read32(const uint8_t *p) {
    return read16(p) | (uint32_t)read16(p + 2) << 16;
}

static uint64_t read64(const uint8_t *p) {
    return read32(p) | (uint64_t)read32(p + 4) << 32;
}

int load_user(const uint8_t *bytes, size_t size,
              uint8_t page0[4096], uint8_t page1[4096]) {
    // ELF64, little endian, current version, System V ABI.
    static const uint8_t ident[16] = {0x7f, 'E', 'L', 'F', 2, 1, 1};
    if (!bytes || !page0 || !page1 || size < ELF_HEADER + PROGRAM_HEADER) return 0;
    for (size_t i = 0; i < sizeof ident; ++i)
        if (bytes[i] != ident[i]) return 0;

    // ET_EXEC for x86-64. Never follow section or symbol table offsets.
    if (read16(bytes + 16) != 2 || read16(bytes + 18) != 62 ||
        read32(bytes + 20) != 1 || read64(bytes + 24) != CODE ||
        read64(bytes + 32) != ELF_HEADER || read32(bytes + 48) != 0 ||
        read16(bytes + 52) != ELF_HEADER || read16(bytes + 54) != PROGRAM_HEADER ||
        read16(bytes + 56) != 1) return 0;

    // PT_LOAD, PF_R | PF_X, up to two pages at a fixed offset/address.
    const uint8_t *ph = bytes + ELF_HEADER;
    uint64_t n = read64(ph + 32);
    if (read32(ph) != 1 || read32(ph + 4) != 5 ||
        read64(ph + 8) != PAGE || read64(ph + 16) != CODE ||
        read64(ph + 24) != CODE || read64(ph + 40) != n ||
        read64(ph + 48) != PAGE || !n || n > 2 * PAGE ||
        size < PAGE || n > size - PAGE) return 0;

    for (size_t i = 0; i < 2 * PAGE; ++i) {
        uint8_t byte = i < n ? bytes[PAGE + i] : 0;
        if (i < PAGE) page0[i] = byte;
        else page1[i - PAGE] = byte;
    }
    return 1;
}

int user_range(uint64_t addr, uint64_t length, unsigned pid) {
    if (pid != 1 && pid != 2) return 0;
    uint64_t offset = addr % PAGE;
    if (!length || length > 128 || length > PAGE - offset) return 0;
    uint64_t base = addr - offset;
    return base == CODE || base == CODE + PAGE || base == 0x802000 ||
           base == 0x805000 ||
           base == (pid == 1 ? 0x808000 : 0x809000);
}
