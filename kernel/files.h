// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_FILES_H
#define NIRMAL_FILES_H

#include <stdint.h>

enum {
    FILES_LIST = 1, FILES_CREATE, FILES_WRITE, FILES_READ, FILES_DELETE, FILES_MKDIR,
    FILES_MOVE = 10, FILES_COPY = 11,
    FILES_SLOTS = 16, FILES_PATH = 64, FILES_TEXT = 128, FILES_SIZE = 4096
};

// Single writer. Caller serializes all access and provides kernel buffers.
// Names and single-line text are byte-exact UTF-8 without C0/C1 or DEL.
// Relative path components exclude double quotes, initial/trailing ASCII
// spaces, empty components, "." and "..". A PID owns its whole subtree.
// LIST returns the ordinal-th visible path plus LF (directories end in /).
// READ returns the raw text. Neither operation appends a NUL. Other calls
// require ordinal 0 and return 0 on success. Errors leave state unchanged.
// MOVE (including rename) and COPY take the complete new path in text/tlen.
// Both apply to the whole subtree and never replace an existing entry.
int files_apply(unsigned pid, unsigned op, const uint8_t *path, unsigned plen,
                const uint8_t *text, unsigned tlen, unsigned ordinal,
                uint8_t out[FILES_TEXT]);

// The caller supplies a stable 4 KiB snapshot. Load returns 1 on success
// or 0 with the existing filesystem intact. All zeroes represent an empty FS.
void files_save(uint8_t dst[FILES_SIZE]);
int files_load(const uint8_t src[FILES_SIZE]);

#endif
