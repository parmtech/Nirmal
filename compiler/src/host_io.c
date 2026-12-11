// SPDX-License-Identifier: Apache-2.0
// Linked only into hosted Linux builds that use the text I/O services.
#include "utf8.h"
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum { MAX_LINE = 4096, TEXT_CAPACITY = 64 * 1024 };
static uint8_t storage[TEXT_CAPACITY];
static uint32_t used;

int32_t nirmal_write(const uint8_t *data, int32_t len) {
    if (len < 0 || (!data && len)) return -1;
    if (!len) return 0;
    // A closed pipe should yield a write error in the hosted program.
    void (*previous)(int) = signal(SIGPIPE, SIG_IGN);
    if (previous == SIG_ERR) return -1;
    int32_t done = 0;
    while (done < len) {
        ssize_t n = write(STDOUT_FILENO, data + done, (size_t)(len - done));
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) break;
        done += (int32_t)n;
    }
    signal(SIGPIPE, previous);
    return done == len ? len : -1;
}

static _Noreturn void input_error(const char *reason) {
    fprintf(stderr, "ਪੜ੍ਹੋ: %s\n", reason);
    exit(65);
}

const uint8_t *nirmal_read(int32_t *byte_len) {
    // One extra byte permits exactly MAX_LINE data bytes followed by CRLF.
    uint8_t line[MAX_LINE + 1];
    uint32_t n = 0;
    if (!byte_len) input_error("invalid length pointer");
    for (;;) {
        int c = fgetc(stdin);
        if (c == EOF) {
            if (ferror(stdin)) {
                if (errno != EINTR) input_error("input error");
                clearerr(stdin);
                continue;
            }
            if (!n) input_error("end of input");
            break;
        }
        if (c == '\n') {
            if (n && line[n - 1] == '\r') --n;
            break;
        }
        if (n >= MAX_LINE && (n > MAX_LINE || c != '\r'))
            input_error("line exceeds 4096 bytes");
        line[n++] = (uint8_t)c;
    }
    if (n > MAX_LINE) input_error("line exceeds 4096 bytes");
    if (!nirmal_utf8(line, n)) input_error("invalid UTF-8");
    if (n > TEXT_CAPACITY - used) input_error("text storage exhausted");
    *byte_len = (int32_t)n;
    if (!n) return (const uint8_t *)"";
    // Values are immutable views. The arena never moves or reuses bytes.
    uint8_t *result = storage + used;
    memcpy(result, line, n);
    used += n;
    return result;
}
