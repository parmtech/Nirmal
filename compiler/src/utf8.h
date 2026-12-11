// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_UTF8_H
#define NIRMAL_UTF8_H

#include <stdint.h>

// Bounded, freestanding validation of Unicode scalar sequences. Byte zero
// is data. Ranges on the first continuation exclude overlong encodings,
// surrogates and scalars above U+10FFFF.
static inline int nirmal_utf8(const uint8_t *data, uint32_t len) {
    if (!data && len) return 0;
    uint32_t i = 0;
    while (i < len) {
        unsigned lead = data[i++];
        if (lead < 0x80) continue;
        if (lead < 0xc2 || lead > 0xf4) return 0;
        unsigned more = lead < 0xe0 ? 1 : lead < 0xf0 ? 2 : 3;
        if (len - i < more) return 0;
        unsigned second = data[i];
        if ((lead == 0xe0 && second < 0xa0) ||
            (lead == 0xed && second >= 0xa0) ||
            (lead == 0xf0 && second < 0x90) ||
            (lead == 0xf4 && second >= 0x90)) return 0;
        while (more--) if ((data[i++] & 0xc0) != 0x80) return 0;
    }
    return 1;
}

#endif
