// SPDX-License-Identifier: Apache-2.0
// Hosted checks against the real linked x86-64 user executable.
#include "loader.h"

#include <assert.h>
#include <elf.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { PAGE = 4096 };
static uint8_t guard[2 * PAGE + 2], expected[sizeof guard];

static void reject(const uint8_t *file, size_t size) {
    memset(guard, 0xa5, sizeof guard);
    memcpy(expected, guard, sizeof guard);
    assert(load_user(file, size, guard + 1, guard + 1 + PAGE) == 0);
    assert(!memcmp(guard, expected, sizeof guard));
}

static void accept(const uint8_t *file, size_t size, size_t length) {
    memset(guard, 0xa5, sizeof guard);
    memset(expected, 0, sizeof expected);
    expected[0] = expected[2 * PAGE + 1] = 0xa5;
    memcpy(expected + 1, file + PAGE, length);
    assert(load_user(file, size, guard + 1, guard + 1 + PAGE) == 1);
    assert(!memcmp(guard, expected, sizeof guard));
}

static void images(uint8_t *file, size_t size) {
    Elf64_Ehdr header;
    Elf64_Phdr segment;
    assert(size > PAGE);
    memcpy(&header, file, sizeof header);
    assert(header.e_phoff == sizeof header && header.e_phnum == 1);
    memcpy(&segment, file + header.e_phoff, sizeof segment);
    assert(segment.p_offset == PAGE && segment.p_filesz <= 2 * PAGE);
    assert(segment.p_filesz && segment.p_filesz <= size - PAGE);
    size_t end = PAGE + segment.p_filesz;
    accept(file, size, segment.p_filesz);
    accept(file, end, segment.p_filesz);
    assert(load_user(file, size, NULL, guard) == 0);
    assert(load_user(file, size, guard, NULL) == 0);
    reject(NULL, size);
    for (size_t i = 0; i < end; ++i) reject(file, i);

    // Flip each bit of every required field independently. Section metadata
    // has no effect even if it points beyond the end of the file.
    for (size_t i = 0; i < sizeof header + sizeof segment; ++i) {
        for (unsigned bit = 1; bit < 256; bit <<= 1) {
            file[i] ^= bit;
            if ((i >= 40 && i < 48) || (i >= 58 && i < 64))
                accept(file, size, segment.p_filesz);
            else reject(file, size);
            file[i] ^= bit;
        }
    }

    // Mutate both sizes together to test bounds independently of equality.
    const uint64_t invalid[] = {0, 2 * PAGE + 1, UINT64_MAX - PAGE + 1, UINT64_MAX};
    for (size_t i = 0; i < sizeof invalid / sizeof *invalid; ++i) {
        segment.p_filesz = segment.p_memsz = invalid[i];
        memcpy(file + sizeof header, &segment, sizeof segment);
        reject(file, 3 * PAGE);
    }
    for (size_t i = 0; i < 2 * PAGE; ++i) file[PAGE + i] = (uint8_t)(i * 37 + 1);
    const size_t valid[] = {1, 128, PAGE - 1, PAGE, PAGE + 1, 2 * PAGE};
    for (size_t i = 0; i < sizeof valid / sizeof *valid; ++i) {
        segment.p_filesz = segment.p_memsz = valid[i];
        memcpy(file + sizeof header, &segment, sizeof segment);
        accept(file, PAGE + valid[i], valid[i]);
        reject(file, PAGE + valid[i] - 1);
    }
}

static void ranges(void) {
    // Exhaust every offset and permitted length over all mapped pages,
    // their holes, and the two adjacent private pages for each PID.
    for (unsigned pid = 1; pid <= 2; ++pid) {
        for (unsigned page = 0x7ff; page <= 0x80a; ++page) {
            int readable = page == 0x800 || page == 0x801 || page == 0x802 ||
                           page == 0x805 || page == 0x807 + pid;
            for (unsigned offset = 0; offset < PAGE; ++offset) {
                uint64_t addr = page * PAGE + offset;
                for (unsigned n = 0; n <= 129; ++n) {
                    int want = readable && n && n <= 128 && (addr + n - 1) / PAGE == page;
                    assert(user_range(addr, n, pid) == want);
                }
            }
        }
        assert(!user_range(UINT64_MAX, 2, pid));
        assert(!user_range(0x800000, UINT64_MAX, pid));
        assert(!user_range(UINT64_C(0x100800000), 1, pid));
        assert(!user_range(0, 1, pid));
    }
    assert(!user_range(0x800000, 1, 0));
    assert(!user_range(0x800000, 1, 3));
    assert(!user_range(0x800000, 1, UINT_MAX));
}

int main(int argc, char **argv) {
    assert(argc == 2);
    FILE *input = fopen(argv[1], "rb");
    assert(input && !fseek(input, 0, SEEK_END));
    long size = ftell(input);
    assert(size > PAGE);
    rewind(input);
    // Leave room for synthetic two-page payloads. Exercise unaligned input.
    uint8_t *storage = malloc(1 + (size_t)(size < 3 * PAGE ? 3 * PAGE : size));
    assert(storage && fread(storage + 1, 1, (size_t)size, input) == (size_t)size);
    assert(!fclose(input));
    images(storage + 1, (size_t)size);
    free(storage);
    ranges();
    puts("loader PASS (ELF64, truncation, header mutations, zero fill, PID ranges)");
    return 0;
}
