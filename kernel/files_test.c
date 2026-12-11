// SPDX-License-Identifier: Apache-2.0
// Hosted checks for the same bounded filesystem linked into the K5 image.
#include "files.h"

#include <assert.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>

enum { STEPS = 65536, NAMES = 24 };
static uint8_t empty[FILES_SIZE], output[FILES_TEXT];

static int call(unsigned pid, unsigned op, const char *path, const char *text) {
    return files_apply(pid, op, (const uint8_t *)path, (unsigned)strlen(path),
                       (const uint8_t *)text, (unsigned)strlen(text), 0, output);
}
static int entry(unsigned pid, unsigned ordinal) {
    return files_apply(pid, FILES_LIST, NULL, 0, NULL, 0, ordinal, output);
}
static void expect(int rc, const char *bytes) {
    assert(rc == (int)strlen(bytes) && !memcmp(output, bytes, (size_t)rc));
}
static void unchanged(const uint8_t *before) {
    uint8_t after[FILES_SIZE];
    files_save(after);
    assert(!memcmp(before, after, FILES_SIZE));
}

static void folders(void) {
    assert(files_load(empty));
    assert(call(1, FILES_CREATE, "ਕੰਮ/ਮੇਰੀ ਨੋਟ", "") == -2);
    assert(call(1, FILES_MKDIR, "ਕੰਮ", "") == 0);
    assert(call(2, FILES_CREATE, "ਕੰਮ੨", "") == 0);
    assert(call(1, FILES_CREATE, "ਕੰਮ/ਮੇਰੀ ਨੋਟ", "") == 0);
    assert(call(1, FILES_MKDIR, "ਕੰਮ/a", "") == 0);
    assert(call(1, FILES_CREATE, "ਕੰਮ/a/📁", "") == 0);
    assert(call(1, FILES_WRITE, "ਕੰਮ/ਮੇਰੀ ਨੋਟ", "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ") == 0);
    expect(entry(1, 0), "ਕੰਮ/\n");
    expect(entry(1, 1), "ਕੰਮ/ਮੇਰੀ ਨੋਟ\n");
    expect(entry(1, 2), "ਕੰਮ/a/\n");
    expect(entry(1, 3), "ਕੰਮ/a/📁\n");
    assert(!entry(1, 4) && !entry(1, UINT_MAX));
    expect(entry(2, 0), "ਕੰਮ੨\n");
    assert(!entry(2, 1));
    uint8_t before[FILES_SIZE];
    files_save(before);
    assert(call(2, FILES_CREATE, "ਕੰਮ/ਮੇਰੀ ਨੋਟ", "") == -13);
    assert(call(2, FILES_READ, "ਕੰਮ/ਮੇਰੀ ਨੋਟ", "") == -13);
    assert(call(2, FILES_WRITE, "ਕੰਮ/ਮੇਰੀ ਨੋਟ", "wrong") == -13);
    assert(call(2, FILES_MKDIR, "ਕੰਮ/b", "") == -13);
    assert(call(2, FILES_DELETE, "ਕੰਮ", "") == -13);
    assert(call(1, FILES_CREATE, "ਕੰਮ", "") == -17);
    assert(call(1, FILES_READ, "ਕੰਮ", "") == -21);
    assert(call(1, FILES_WRITE, "ਕੰਮ", "x") == -21);
    assert(call(1, FILES_CREATE, "ਕੰਮ/ਮੇਰੀ ਨੋਟ/c", "") == -20);
    assert(call(1, FILES_DELETE, "ਕੰਮ/a", "") == -39);
    assert(call(1, FILES_DELETE, "ਕੰਮ", "") == -39);
    unchanged(before);
    expect(call(1, FILES_READ, "ਕੰਮ/ਮੇਰੀ ਨੋਟ", ""), "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ");
    assert(call(1, FILES_DELETE, "ਕੰਮ/a/📁", "") == 0);
    assert(call(1, FILES_DELETE, "ਕੰਮ/a", "") == 0);
    assert(call(1, FILES_DELETE, "ਕੰਮ/ਮੇਰੀ ਨੋਟ", "") == 0);
    assert(call(1, FILES_DELETE, "ਕੰਮ", "") == 0);
    assert(call(2, FILES_DELETE, "ਕੰਮ੨", "") == 0);
    unchanged(empty);
}

static void limits(void) {
    const char *bad[] = {
        "", "/", "/a", "a/", ".", "..", "./x", "a/../b", "a/.", "a//b",
        "  ", " a", "a ", "a/ x", "a /x", "a\"b", "\n", "\x7f", "\xc2\x85",
        "\x80", "\xc0\xaf", "\xc1\xbf", "\xe0\x9f\xbf", "\xed\xa0\x80",
        "\xf0\x8f\xbf\xbf", "\xf4\x90\x80\x80", "\xf5\x80\x80\x80",
        "\xc3", "\xe0\xb0", "\xf0\x90\x80", "\xef\x80!", "\xff"
    };
    for (unsigned i = 0; i < sizeof bad / sizeof *bad; ++i)
        assert(call(1, FILES_CREATE, bad[i], "") == -22);
    const uint8_t nul[] = {'a', 0, 'b'};
    assert(files_apply(1, FILES_CREATE, nul, 3, NULL, 0, 0, output) == -22);
    assert(files_apply(1, FILES_CREATE, NULL, 1, NULL, 0, 0, output) == -22);
    assert(files_apply(1, FILES_CREATE, nul, UINT_MAX, NULL, 0, 0, output) == -22);
    assert(files_apply(1, FILES_LIST, NULL, 0, NULL, 0, 0, NULL) == -22);
    assert(files_apply(1, FILES_CREATE, nul, 1, NULL, 0, 1, output) == -22);
    assert(call(0, FILES_CREATE, "a", "") == -22);
    assert(call(3, FILES_CREATE, "a", "") == -22);
    assert(call(1, 0, "a", "") == -22 && call(1, 7, "a", "") == -22);
    assert(call(1, FILES_LIST, "a", "") == -22);
    assert(call(1, FILES_CREATE, "a", "x") == -22);
    unchanged(empty);
    uint8_t path[65], text[129], before[FILES_SIZE];
    memset(path, 'a', sizeof path);
    memset(text, 'z', sizeof text);
    assert(files_apply(1, FILES_CREATE, path, 65, NULL, 0, 0, output) == -22);
    assert(files_apply(1, FILES_CREATE, path, 64, NULL, 0, 0, NULL) == 0);
    assert(files_apply(1, FILES_WRITE, path, 64, text, 128, 0, NULL) == 0);
    files_save(before);
    assert(files_apply(1, FILES_WRITE, path, 64, text, 129, 0, NULL) == -22);
    assert(files_apply(1, FILES_WRITE, path, 64, text, UINT_MAX, 0, NULL) == -22);
    assert(files_apply(1, FILES_WRITE, path, 64, NULL, 1, 0, NULL) == -22);
    assert(files_apply(1, FILES_READ, path, 64, NULL, 0, 0, NULL) == -22);
    assert(files_apply(1, FILES_WRITE, path, 64, (const uint8_t *)"\xe0", 1, 0, NULL) == -22);
    const uint8_t controls[][2] = {{0}, {'\n'}, {'\t'}, {27}, {127}, {0xc2, 0x80}, {0xc2, 0x9f}};
    for (unsigned i = 0; i < sizeof controls / sizeof *controls; ++i)
        assert(files_apply(1, FILES_WRITE, path, 64, controls[i], controls[i][1] ? 2 : 1, 0, NULL) == -22);
    unchanged(before);
    assert(files_apply(1, FILES_READ, path, 64, NULL, 0, 0, output) == 128);
    assert(!memcmp(output, text, 128));
    assert(files_apply(1, FILES_WRITE, path, 64, text, 1, 0, NULL) == 0);
    files_save(before);
    assert(before[68] == 'z' && !memcmp(before + 69, empty, FILES_SIZE - 69));
    assert(files_apply(1, FILES_WRITE, path, 64, NULL, 0, 0, NULL) == 0);
    assert(!files_apply(1, FILES_READ, path, 64, NULL, 0, 0, output));
    assert(files_load(empty));
}

static void snapshots(void) {
    // Slot zero will be recycled for a child physically before its parent.
    uint8_t image[FILES_SIZE], bad[FILES_SIZE];
    assert(call(1, FILES_CREATE, "old", "") == 0);
    assert(call(2, FILES_MKDIR, "d", "") == 0);
    assert(call(1, FILES_DELETE, "old", "") == 0);
    assert(call(2, FILES_CREATE, "d/f", "") == 0);
    assert(call(2, FILES_WRITE, "d/f", "content") == 0);
    files_save(image);
    assert(files_load(empty) && files_load(image));
    unchanged(image);
    expect(call(2, FILES_READ, "d/f", ""), "content");
    assert(!files_load(NULL));
    const struct { unsigned pos, value; } corrupt[] = {
        {0, 0}, {0, 3}, {0, 1}, {1, 2}, {1, 3}, {2, 255}, {2, 0}, {3, 129},
        {4, 'x'}, {5, 0}, {6, '.'}, {7, 'x'}, {68, 0xff}, {68, 0}, {68, 27}, {75, 1}, {255, 1},
        {256, 1}, {257, 1}, {258, 65}, {259, 1}, {512, 1}, {4095, 1}
    };
    for (unsigned i = 0; i < sizeof corrupt / sizeof *corrupt; ++i) {
        memcpy(bad, image, FILES_SIZE);
        bad[corrupt[i].pos] = (uint8_t)corrupt[i].value;
        assert(!files_load(bad));
        unchanged(image);
    }
    memcpy(bad, image, FILES_SIZE);
    bad[68] = 0xc2;
    bad[69] = 0x9f;
    assert(!files_load(bad));
    unchanged(image);
    memcpy(bad, image, FILES_SIZE);
    memcpy(bad + 512, bad, 256);
    assert(!files_load(bad));
    memset(bad + 256, 0, 512);
    assert(!files_load(bad));
    unchanged(image);
    assert(files_load(empty));
}

static uint32_t state = 0x8c6a471bu;
static unsigned random_word(void) {
    state ^= state << 13;
    state ^= state >> 17;
    state ^= state << 5;
    return state;
}

// Reference model indexed by name, independent of filesystem slot order.
static void model(void) {
    unsigned owner[NAMES] = {0}, length[NAMES] = {0}, count = 0, full = 0;
    uint8_t bytes[NAMES][FILES_TEXT], before[FILES_SIZE], text[FILES_TEXT];
    for (unsigned k = 0; k < STEPS; ++k) {
        unsigned key = random_word() % NAMES, pid = 1 + random_word() % 2;
        unsigned op = FILES_CREATE + random_word() % 4;
        uint8_t name = (uint8_t)('A' + key);
        unsigned n = op == FILES_WRITE ? random_word() % 129 : 0;
        for (unsigned j = 0; j < n; ++j) text[j] = (uint8_t)('a' + random_word() % 26);
        int want = 0;
        if (owner[key] && owner[key] != pid) want = -13;
        else if (op == FILES_CREATE) {
            if (owner[key]) want = -17;
            else if (count == FILES_SLOTS) {
                ++full;
                want = -28;
            } else {
                ++count;
                owner[key] = pid;
                length[key] = 0;
            }
        } else if (!owner[key]) want = -2;
        else if (op == FILES_WRITE) {
            length[key] = n;
            memcpy(bytes[key], text, n);
        } else if (op == FILES_READ) want = (int)length[key];
        else {
            --count;
            owner[key] = 0;
        }
        if (want < 0) files_save(before);
        int rc = files_apply(pid, op, &name, 1, text, n, 0, output);
        assert(rc == want);
        if (rc < 0) unchanged(before);
        if (rc >= 0 && op == FILES_READ) assert(!memcmp(output, bytes[key], (size_t)rc));
        if ((k + 1) % 128) continue;
        files_save(before);
        assert(files_load(empty) && files_load(before));
        unchanged(before);
        unsigned seen[NAMES] = {0};
        for (unsigned who = 1; who <= 2; ++who) {
            for (unsigned i = 0; i <= FILES_SLOTS; ++i) {
                int len = entry(who, i);
                if (!len) break;
                assert(len == 2 && output[1] == '\n');
                unsigned id = output[0] - 'A';
                assert(id < NAMES && owner[id] == who && !seen[id]);
                seen[id] = who;
                assert(files_apply(who, FILES_READ, output, 1, NULL, 0, 0, output) == (int)length[id]);
                assert(!memcmp(output, bytes[id], length[id]));
            }
        }
        assert(!memcmp(seen, owner, sizeof seen));
    }
    assert(full);
}

int main(void) {
    folders();
    limits();
    snapshots();
    model();
    printf("files PASS (UTF-8, permissions, hierarchy, snapshots, %d model steps)\n", STEPS);
    return 0;
}
