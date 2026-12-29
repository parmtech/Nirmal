// SPDX-License-Identifier: Apache-2.0
#include <assert.h>
#include <stdint.h>

static unsigned volume_status, polls, busy, alt_reads;
static uint8_t final_status;
static uint8_t get8(uint16_t port);
#define REJECT() return 0
#include "volume_poll.h"

static uint8_t get8(uint16_t port) {
    if (port==ALT) { ++alt_reads; return 0; }
    assert(port==PORT+7);
    return polls++ < busy ? BSY|READY : final_status;
}

static void check(unsigned delay, uint8_t last, unsigned data, unsigned limit,
                  int expected, unsigned reads) {
    polls=alt_reads=0;
    busy=delay;
    final_status=last;
    assert(wait_status(data,limit)==expected);
    assert(alt_reads==4 && polls==reads);
    assert(volume_status==(reads<=busy ? (BSY|READY) : last));
}

int main(void) {
    check(PIO_POLLS,READY,0,PIO_POLLS,0,PIO_POLLS);
    check(PIO_POLLS,READY,0,FLUSH_POLLS,1,PIO_POLLS+1);
    check(FLUSH_POLLS,READY,0,FLUSH_POLLS,0,FLUSH_POLLS);
    check(0,READY|ERR,0,FLUSH_POLLS,0,1);
    check(1,READY|DF,0,FLUSH_POLLS,0,2);
    check(0,0,0,FLUSH_POLLS,0,1);
    check(0,255,0,FLUSH_POLLS,0,1);
    check(0,READY|DRQ,0,3,0,3);
    check(0,READY|DRQ,DRQ,3,1,1);
    return 0;
}
