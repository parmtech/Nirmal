// SPDX-License-Identifier: Apache-2.0
// Freestanding text I/O for a single ring-3 process. Each line stays
// valid until exit. The kernel clears the private data page on release.
#include "shell.h"
#include "../compiler/src/utf8.h"

static long request(long nr,uintptr_t value,unsigned length) {
    __asm__ volatile("int $0x80" : "+a"(nr) : "D"(value),"S"((uint64_t)length) : "memory","cc");
    return nr;
}

int32_t nirmal_write(const uint8_t *data,int32_t len) {
    if (len<0 || (!data && len)) return -1;
    for (int32_t i=0;i<len;) {
        int32_t n=(int32_t)print_chunk(data+i,(unsigned)(len-i));
        if (request(PRINT,(uintptr_t)(data+i),n)!=n) return -1;
        i+=n;
    }
    return len;
}

static _Noreturn void input_error(void) {
    request(QUIT,65,0);
    __builtin_trap();
}

const uint8_t *nirmal_read(int32_t *byte_len) {
    static uint8_t lines[8][255];
    static unsigned used;
    if (used>=sizeof lines/sizeof lines[0]) input_error();
    uint8_t *dst=lines[used++];
    long n=request(LINE,(uintptr_t)dst,255);
    if (n<0 || n>255 || !nirmal_utf8(dst,(uint32_t)n)) input_error();
    *byte_len=(int32_t)n;
    return dst;
}
