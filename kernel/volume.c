// SPDX-License-Identifier: Apache-2.0
// K5 persistent fixture. Primary IDE master on the QEMU PC only.
// Sector 0 is immutable. Banks occupy sectors 1..9 and 10..18.
// Each bank has one header and eight sectors of serialized files.
#include "volume.h"
#include "files.h"

// Retain the failing operation without exposing user data in diagnostics.
unsigned volume_error,volume_command,volume_sector,volume_status;
static int failed(unsigned line) {
    volume_error=line;
    return 0;
}
#define REJECT() return failed(__LINE__)

enum { SECTOR=512, SECTORS=2048, SIZE=4096, LAST=18,
       IDENTIFY=0xec, READ=0x20, WRITE=0x30, FLUSH=0xe7 };

#ifdef VOLUME_TEST
// The host tests link no port access instructions.
extern int volume_test_io(unsigned command, unsigned lba, uint8_t *bytes);
#define transfer volume_test_io
#else
enum { PORT=0x1f0, ALT=0x3f6, BSY=0x80, READY=0x40, DF=0x20, DRQ=8, ERR=1 };

static inline void put8(uint16_t port, uint8_t byte) {
    __asm__ volatile("outb %0,%1" :: "a"(byte),"d"(port) : "memory");
}
static inline uint8_t get8(uint16_t port) {
    uint8_t byte;
    __asm__ volatile("inb %1,%0" : "=a"(byte) : "d"(port) : "memory");
    return byte;
}

static int wait_status(unsigned data) {
    for (unsigned i=0; i<4; ++i) (void)get8(ALT);
    // Let the emulator's I/O worker complete a pending write or flush.
    // Bound the poll and never replay an operation with uncertain outcome.
    for (unsigned i=0; i<2000000; ++i) {
        uint8_t status=get8(PORT+7);
        volume_status=status;
        if (status==0 || status==0xff) REJECT();
        if (!(status & BSY)) {
            if (status & (DF|ERR)) REJECT();
            if ((status & (READY|DRQ))==(READY|data)) return 1;
        }
        if ((i & 15)==15) __asm__ volatile("pause");
    }
    REJECT();
}

static int transfer(unsigned command, unsigned lba, uint8_t *bytes) {
    volume_command=command;
    volume_sector=lba;
    uintptr_t flags;
    __asm__ volatile("pushfq; popq %0" : "=r"(flags) :: "memory");
#ifdef READER
    if ((flags & 512) || lba>LAST || (command!=IDENTIFY && command!=READ)) REJECT();
#else
    if ((flags & 512) || lba>LAST || (command==WRITE && !lba)) REJECT();
#endif
    put8(ALT,2);                   // Poll with IDE interrupts masked.
    put8(PORT+6,0xe0);             // Primary master, LBA28, high bits zero.
    if (!wait_status(0)) return 0;
    put8(PORT+2,command==READ || command==WRITE ? 1 : 0);
    put8(PORT+3,(uint8_t)lba);
    put8(PORT+4,0);
    put8(PORT+5,0);
    put8(PORT+7,(uint8_t)command);
    if (command==FLUSH) return wait_status(0);
    if (!wait_status(DRQ)) return 0;
    for (unsigned i=0; i<SECTOR; i+=2) {
        uint16_t word;
#ifndef READER
        if (command==WRITE) {
            word=bytes[i] | (uint16_t)bytes[i+1]<<8;
            __asm__ volatile("outw %0,%1" :: "a"(word),"d"((uint16_t)PORT) : "memory");
            continue;
        }
#endif
        __asm__ volatile("inw %1,%0" : "=a"(word) : "d"((uint16_t)PORT) : "memory");
        bytes[i]=(uint8_t)word;
        bytes[i+1]=(uint8_t)(word>>8);
    }
    return wait_status(0);
}
#endif

static uint64_t little(const uint8_t *p,unsigned n) {
    uint64_t v=0;
    for (unsigned i=0; i<n; ++i) v|=(uint64_t)p[i]<<(8*i);
    return v;
}
static void store(uint8_t *p,unsigned n,uint64_t v) {
    for (unsigned i=0; i<n; ++i) p[i]=(uint8_t)(v>>(8*i));
}
static int equal(const uint8_t *a,const uint8_t *b,unsigned n) {
    for (unsigned i=0; i<n; ++i) if (a[i]!=b[i]) return 0;
    return 1;
}
static uint32_t crc(const uint8_t *p,unsigned n) {
    uint32_t v=UINT32_MAX;
    for (unsigned i=0; i<n; ++i) {
        v^=p[i];
        for (unsigned bit=0; bit<8; ++bit)
            v=(v>>1) ^ ((v & 1) ? UINT32_C(0xedb88320) : 0);
    }
    return ~v;
}

static int eligible(void) {
    static const uint8_t marker[SECTOR]="NIRMAL-K5-PRIVATE-QEMU-IDE-v1:2048x512\n";
    static const char model[]="QEMU HARDDISK";
    uint8_t id[SECTOR];
    if (!transfer(IDENTIFY,0,id) || (id[1]&0x80) || !(id[99]&2) ||
        little(id+120,4)!=SECTORS || little(id+200,8)!=SECTORS) return 0;
    // IDENTIFY model words put the first ASCII byte in the high half.
    for (unsigned i=0; i<40; ++i)
        if (id[54+(i^1)]!=(i<sizeof model-1 ? model[i] : ' ')) return 0;
    return transfer(READ,0,id) && equal(id,marker,SECTOR);
}

struct version { uint64_t generation; uint32_t digest; };
static struct version mounted[2];
static unsigned active;
static int enabled;
static uint8_t data[2][SIZE];

static unsigned sector(unsigned bank) { return 1+9*bank; }
static void header(uint8_t *h,unsigned bank,struct version v) {
    static const uint8_t tag[8]="NK5BANK1";
    for (unsigned i=0; i<SECTOR; ++i) h[i]=i<8 ? tag[i] : 0;
    store(h+8,4,bank);
    store(h+12,4,v.digest);
    store(h+16,8,v.generation);
    store(h+508,4,crc(h,508));
}

// An unreadable device aborts the operation. A torn bank instead returns
// generation zero, so the previous committed snapshot can still be used.
static int read_bank(unsigned bank,struct version *v,uint8_t *dst) {
    uint8_t h[SECTOR], expected[SECTOR];
    *v=(struct version){0,0};
    if (!transfer(READ,sector(bank),h)) return 0;
    struct version candidate={little(h+16,8),(uint32_t)little(h+12,4)};
    if (!candidate.generation || (candidate.generation&1)==bank) return 1;
    header(expected,bank,candidate);
    if (!equal(h,expected,SECTOR)) return 1;
    for (unsigned i=0; i<SIZE/SECTOR; ++i)
        if (!transfer(READ,sector(bank)+1+i,dst+SECTOR*i)) return 0;
    if (crc(dst,SIZE)==candidate.digest) *v=candidate;
    return 1;
}

int volume_mount(void) {
    enabled=0;
    if (!eligible()) return 0;
    for (unsigned b=0; b<2; ++b)
        if (!read_bank(b,&mounted[b],data[b])) return 0;
    unsigned newer=mounted[1].generation>mounted[0].generation;
    for (unsigned i=0; i<2; ++i) {
        unsigned b=newer^i;
        if (mounted[b].generation && files_load(data[b])) {
            active=b;
            enabled=1;
            return 1;
        }
    }
    return 0;
}

#ifndef READER
int volume_commit(void) {
    volume_error=0;
    if (!enabled) REJECT();
    enabled=0;
    if (mounted[active].generation==UINT64_MAX) REJECT();
    if (!eligible()) { if (!volume_error) volume_error=__LINE__; return 0; }
    // Refuse to replace banks changed since this session mounted them.
    for (unsigned b=0; b<2; ++b) {
        struct version now;
        if (!read_bank(b,&now,data[b])) return 0;
        if (now.generation!=mounted[b].generation || now.digest!=mounted[b].digest) REJECT();
    }

    unsigned b=active^1;
    files_save(data[b]);
    struct version next={mounted[active].generation+1,crc(data[b],SIZE)};
    uint8_t h[SECTOR];
    header(h,b,next);
    for (unsigned i=0; i<SIZE/SECTOR; ++i)
        if (!transfer(WRITE,sector(b)+1+i,data[b]+SECTOR*i)) return 0;
    if (!transfer(FLUSH,0,0) || !transfer(WRITE,sector(b),h) ||
        !transfer(FLUSH,0,0)) return 0;

    struct version check;
    if (!read_bank(b,&check,data[active])) return 0;
    if (check.generation!=next.generation || check.digest!=next.digest) REJECT();
    if (!equal(data[b],data[active],SIZE)) REJECT();
    mounted[b]=next;
    active=b;
    enabled=1;
    return 1;
}
#endif
