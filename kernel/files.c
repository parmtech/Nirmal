// SPDX-License-Identifier: Apache-2.0
// The live store uses the same byte layout as its on-disk payload. Each
// 256-byte slot contains four 1-byte fields, 64 path bytes, 128 text bytes
// and a 60-byte reserved tail. No native padding, pointers or endianness.
#include "files.h"

enum {
    SLOT = FILES_SIZE / FILES_SLOTS, OWNER = 0, KIND, PLEN, TLEN,
    PATH, TEXT = PATH + FILES_PATH, REGULAR = 1, DIRECTORY = 2
};
_Static_assert(SLOT == 256 && TEXT + FILES_TEXT == 196, "snapshot layout");
static uint8_t store[FILES_SIZE];

static void copy(uint8_t *dst, const uint8_t *src, unsigned size) {
    for (unsigned i = 0; i < size; ++i) dst[i] = src[i];
}
static void clear(uint8_t *p, unsigned size) {
    for (unsigned i = 0; i < size; ++i) p[i] = 0;
}
static int zero(const uint8_t *p, unsigned size) {
    for (unsigned i = 0; i < size; ++i) if (p[i]) return 0;
    return 1;
}
static int equal(const uint8_t *a, const uint8_t *b, unsigned size) {
    for (unsigned i = 0; i < size; ++i) if (a[i] != b[i]) return 0;
    return 1;
}

// Reject overlong forms, truncated sequences, surrogate code points and
// values above U+10FFFF. Never interpret a path component as a C string.
static int utf8(const uint8_t *s, unsigned n, int path) {
    unsigned i = 0;
    while (i < n) {
        unsigned c = s[i++];
        if (c < 128) {
            if (c < 32 || c == 127 || (path && c == '"')) return 0;
            continue;
        }
        if (c < 0xc2 || c > 0xf4) return 0;
        unsigned trailing = c < 0xe0 ? 1 : c < 0xf0 ? 2 : 3;
        if (n - i < trailing) return 0;
        unsigned first = s[i];
        if ((c == 0xe0 && first < 0xa0) || (c == 0xed && first >= 0xa0) ||
            (c == 0xf0 && first < 0x90) || (c == 0xf4 && first >= 0x90) ||
            (c == 0xc2 && first < 0xa0)) return 0;
        while (trailing--) if ((s[i++] & 0xc0) != 0x80) return 0;
    }
    return 1;
}

static int valid_path(const uint8_t *s, unsigned size) {
    if (!s || !size || size > FILES_PATH || !utf8(s, size, 1)) return 0;
    unsigned start = 0;
    for (unsigned i = 0; i <= size; ++i) {
        if (i < size && s[i] != '/') continue;
        unsigned n = i - start;
        if (!n || s[start] == ' ' || s[i-1] == ' ') return 0;
        if (s[start] == '.' && (n == 1 || (n == 2 && s[start+1] == '.'))) return 0;
        start = i + 1;
    }
    return 1;
}

// The slot offset is also the stable order for one-entry LIST calls.
static int find(const uint8_t *image, const uint8_t *name, unsigned len) {
    for (unsigned i = 0; i < FILES_SIZE; i += SLOT) {
        const uint8_t *p = image + i;
        if (p[OWNER] && p[PLEN] == len && equal(p + PATH, name, len)) return (int)i;
    }
    return -1;
}

static int parents(const uint8_t *image, unsigned pid, const uint8_t *path, unsigned n) {
    for (unsigned i = 0; i < n; ++i) {
        if (path[i] != '/') continue;
        int offset = find(image, path, i);
        if (offset < 0) return -2;
        if (image[offset + OWNER] != pid) return -13;
        if (image[offset + KIND] != DIRECTORY) return -20;
    }
    return 0;
}

static int below(const uint8_t *name, unsigned n, const uint8_t *root, unsigned len) {
    return n > len && name[len] == '/' && equal(name, root, len);
}

// Capture source and free slot indices before any changes. A child can
// precede its parent in the slot array. A full store still allows moves.
static int transfer(unsigned pid, unsigned op, unsigned source,
                    const uint8_t *dest, unsigned len) {
    const uint8_t *root = store + source;
    unsigned old = root[PLEN];
    if (root[KIND] == DIRECTORY && below(dest, len, root + PATH, old)) return -22;
    int err = parents(store, pid, dest, len);
    if (err) return err;
    int existing = find(store, dest, len);
    if (existing >= 0) return store[existing + OWNER] == pid ? -17 : -13;

    // Every stored path has all its ancestors, so an absent destination
    // also rules out collisions anywhere below it. Keep each suffix intact.
    uint8_t sources[FILES_SLOTS], vacant[FILES_SLOTS];
    unsigned count = 0, room = 0;
    for (unsigned index = 0; index < FILES_SLOTS; ++index) {
        const uint8_t *p = store + index * SLOT;
        if (!p[OWNER]) {
            vacant[room++] = (uint8_t)index;
            continue;
        }
        if (p != root && !below(p + PATH, p[PLEN], root + PATH, old)) continue;
        if (p[OWNER] != pid) return -13;
        if (len + p[PLEN] - old > FILES_PATH) return -22;
        sources[count++] = (uint8_t)index;
    }
    if (op == FILES_COPY && count > room) return -28;

    // No failures or callbacks after preflight. Use a temporary path for
    // in-place renames, including a shorter name with a stale byte tail.
    uint8_t name[FILES_PATH];
    copy(name, dest, len);
    for (unsigned i = 0; i < count; ++i) {
        uint8_t *src = store + sources[i] * SLOT;
        unsigned suffix = src[PLEN] - old;
        copy(name + len, src + PATH + old, suffix);
        uint8_t *dst = src;
        if (op == FILES_COPY) {
            dst = store + vacant[i] * SLOT;
            copy(dst, src, SLOT);
        }
        dst[PLEN] = (uint8_t)(len + suffix);
        copy(dst + PATH, name, dst[PLEN]);
        clear(dst + PATH + dst[PLEN], FILES_PATH - dst[PLEN]);
    }
    return 0;
}

static int list(unsigned pid, unsigned ordinal, uint8_t *out) {
    for (unsigned i = 0; i < FILES_SIZE; i += SLOT) {
        const uint8_t *p = store + i;
        if (p[OWNER] != pid) continue;
        if (ordinal) {
            --ordinal;
            continue;
        }
        unsigned n = p[PLEN];
        copy(out, p + PATH, n);
        if (p[KIND] == DIRECTORY) out[n++] = '/';
        out[n++] = '\n';
        return (int)n;
    }
    return 0;
}

int files_apply(unsigned pid, unsigned op, const uint8_t *path, unsigned plen,
                const uint8_t *text, unsigned tlen, unsigned ordinal,
                uint8_t out[FILES_TEXT]) {
    int two_paths = op == FILES_MOVE || op == FILES_COPY;
    if (pid != 1 && pid != 2) return -22;
    if (!two_paths && (op < FILES_LIST || op > FILES_MKDIR)) return -22;
    if (op == FILES_LIST) return plen || tlen || !out ? -22 : list(pid, ordinal, out);
    if (plen > FILES_PATH || tlen > (two_paths ? FILES_PATH : FILES_TEXT)) return -22;
    if (ordinal || !valid_path(path, plen) || (op == FILES_READ && !out)) return -22;
    if (two_paths) {
        if (!valid_path(text, tlen)) return -22;
    } else if (tlen && (op != FILES_WRITE || !text || !utf8(text, tlen, 0))) return -22;
    int err = parents(store, pid, path, plen);
    if (err) return err;
    int offset = find(store, path, plen);
    if (offset >= 0 && store[offset + OWNER] != pid) return -13;
    if (op == FILES_CREATE || op == FILES_MKDIR) {
        if (offset >= 0) return -17;
        for (unsigned i = 0; i < FILES_SIZE; i += SLOT) {
            uint8_t *p = store + i;
            if (p[OWNER]) continue;
            p[OWNER] = (uint8_t)pid;
            p[KIND] = op == FILES_CREATE ? REGULAR : DIRECTORY;
            p[PLEN] = (uint8_t)plen;
            copy(p + PATH, path, plen);
            return 0;
        }
        return -28;
    }
    if (offset < 0) return -2;
    if (two_paths) return transfer(pid, op, (unsigned)offset, text, tlen);
    uint8_t *p = store + offset;
    if (op == FILES_DELETE) {
        if (p[KIND] == DIRECTORY) {
            for (unsigned i = 0; i < FILES_SIZE; i += SLOT) {
                const uint8_t *child = store + i;
                if (below(child + PATH, child[PLEN], path, plen)) return -39;
            }
        }
        clear(p, SLOT);
        return 0;
    }
    if (p[KIND] == DIRECTORY) return -21;
    if (op == FILES_READ) {
        copy(out, p + TEXT, p[TLEN]);
        return p[TLEN];
    }
    p[TLEN] = (uint8_t)tlen;
    copy(p + TEXT, text, tlen);
    clear(p + TEXT + tlen, FILES_TEXT - tlen);
    return 0;
}

void files_save(uint8_t dst[FILES_SIZE]) {
    copy(dst, store, FILES_SIZE);
}

int files_load(const uint8_t src[FILES_SIZE]) {
    if (!src) return 0;
    // First validate every slot in isolation. No lookups using lengths
    // from an unvalidated slot are allowed, even for earlier children.
    for (unsigned i = 0; i < FILES_SIZE; i += SLOT) {
        const uint8_t *p = src + i;
        if (!p[OWNER]) {
            if (!zero(p, SLOT)) return 0;
            continue;
        }
        unsigned n = p[PLEN], m = p[TLEN];
        if (p[OWNER] > 2 || (p[KIND] != REGULAR && p[KIND] != DIRECTORY) ||
            (p[KIND] == DIRECTORY && m) || !valid_path(p + PATH, n) ||
            m > FILES_TEXT || !utf8(p + TEXT, m, 0) ||
            !zero(p + PATH + n, FILES_PATH - n) ||
            !zero(p + TEXT + m, SLOT - TEXT - m)) return 0;
    }
    // Paths are globally unique and all ancestor directories must exist
    // with the same owner. A recycled slot can precede its own parent.
    for (unsigned i = 0; i < FILES_SIZE; i += SLOT) {
        const uint8_t *p = src + i;
        if (!p[OWNER]) continue;
        if (find(src, p + PATH, p[PLEN]) != (int)i ||
            parents(src, p[OWNER], p + PATH, p[PLEN])) return 0;
    }
    copy(store, src, FILES_SIZE);
    return 1;
}
