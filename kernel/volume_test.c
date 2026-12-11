// SPDX-License-Identifier: Apache-2.0
// Test VOLUME_TEST builds only. All writes target a memory buffer.
// The sole on-disk input is a read-only image prepared by volume_init.py.
#include "volume.h"
#include "files.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

enum { SECTOR=512, USED=19*SECTOR, IDENTIFY=0xec, READ=0x20, WRITE=0x30, FLUSH=0xe7 };
static uint8_t initial[USED], disk[USED], identity[SECTOR], fs[FILES_SIZE];
static unsigned writes, flushes, torn, flush_failure, read_failure, mismatch;
static unsigned target;

// Model an atomic decoder that may reject a checksummed but invalid payload.
void files_save(uint8_t dst[FILES_SIZE]) { memcpy(dst,fs,FILES_SIZE); }
int files_load(const uint8_t src[FILES_SIZE]) {
    if (src[0]==255) return 0;
    memcpy(fs,src,FILES_SIZE);
    return 1;
}

int volume_test_io(unsigned command,unsigned lba,uint8_t *bytes) {
    assert(lba<=18);
    uint8_t *sector=disk+SECTOR*lba;
    switch (command) {
    case IDENTIFY:
        memcpy(bytes,identity,SECTOR);
        return 1;
    case READ:
        if (read_failure==lba+1) return 0;
        memcpy(bytes,sector,SECTOR);
        if (mismatch && flushes==2 && lba==target+1) bytes[0]^=1;
        return 1;
    case WRITE:
        assert(target==1 || target==10);
        // The payload must precede the header and touch only the inactive bank.
        assert(writes<9);
        assert(lba==(writes==8 ? target : target+1+writes));
        assert(flushes==(writes==8 ? 1u : 0u));
        ++writes;
        memcpy(sector,bytes,writes==torn ? 193 : SECTOR);
        return writes!=torn;
    case FLUSH:
        assert(writes==(flushes ? 9u : 8u));
        return ++flushes!=flush_failure;
    default:
        assert(0);
        return 0;
    }
}

static void arm(unsigned header) {
    writes=flushes=torn=flush_failure=read_failure=mismatch=0;
    target=header;
}
static void set_value(uint8_t value) {
    for (unsigned i=0; i<sizeof fs; ++i) fs[i]=(uint8_t)(value+i*37u);
}
static void restore(uint8_t value) {
    uint8_t expected[FILES_SIZE];
    set_value(value);
    memcpy(expected,fs,sizeof fs);
    memset(fs,0x77,sizeof fs);
    assert(volume_mount() && !memcmp(expected,fs,sizeof fs));
}
static void commit(uint8_t value,unsigned header) {
    arm(header);
    set_value(value);
    assert(volume_commit() && writes==9 && flushes==2);
    assert(!memcmp(disk,initial,SECTOR));
}
static void refuse(void) {
    arm(0);
    assert(!volume_mount() && !volume_commit() && !writes && !flushes);
}
static void test_device(void) {
    arm(0);
    assert(!volume_commit());
    assert(volume_mount() && !writes);
    for (unsigned i=0; i<sizeof fs; ++i) assert(!fs[i]);
    const unsigned fields[]={55,93,99,120,123,200,207};
    for (unsigned i=0; i<sizeof fields/sizeof fields[0]; ++i) {
        identity[fields[i]]^=2;
        refuse();
        identity[fields[i]]^=2;
    }
    for (unsigned i=0; i<SECTOR; ++i) {
        disk[i]^=1;
        refuse();
        disk[i]^=1;
    }
    assert(volume_mount());
    disk[511]^=1; // A valid marker must still be present at commit time.
    assert(!volume_commit() && !writes);
    disk[511]^=1;
    assert(!volume_commit() && !volume_commit());
    assert(volume_mount());
    read_failure=3;
    assert(!volume_commit() && !writes);
    read_failure=0;
    assert(!volume_commit());
}

static void test_recovery(void) {
    uint8_t steady[USED];
    assert(volume_mount());
    commit(1,10);
    commit(2,1);
    memcpy(steady,disk,sizeof disk);
    for (unsigned i=1; i<=9; ++i) {
        memcpy(disk,steady,sizeof disk);
        arm(10);
        restore(2);
        set_value(3);
        torn=i;
        assert(!volume_commit() && writes==i);
        assert(!volume_commit() && writes==i);
        assert(!memcmp(disk,steady,10*SECTOR));
        restore(2);
    }
    for (unsigned i=1; i<=2; ++i) {
        memcpy(disk,steady,sizeof disk);
        arm(10);
        restore(2);
        set_value(3);
        flush_failure=i;
        assert(!volume_commit() && !volume_commit() && flushes==i);
        // A failed second flush can still leave a fully written new bank.
        restore(i==1 ? 2 : 3);
    }
    memcpy(disk,steady,sizeof disk);
    arm(10);
    restore(2);
    set_value(3);
    mismatch=1;
    assert(!volume_commit() && !volume_commit());
    mismatch=0;
    restore(3);
    disk[10*SECTOR+16]^=2; // Generation change with stale header CRC.
    restore(2);
    disk[10*SECTOR+16]^=2;
    disk[11*SECTOR+199]^=1; // Corrupt data with a valid header.
    restore(2);
    // Reuse the damaged bank after falling back, then mount it again.
    commit(4,10);
    restore(4);
    disk[11*SECTOR+199]^=1;
    disk[2*SECTOR]^=1;
    refuse(); // Neither copy can be trusted. Never silently reformat.
    memcpy(disk,steady,sizeof disk);
    restore(2);
    commit(255,10);
    restore(2); // A syntactically valid bank rejected by the file decoder.
    commit(4,10);
    restore(4);
    arm(0);
    memcpy(disk,steady,sizeof disk);
    assert(!volume_commit() && !writes); // External replacement since mount.
    restore(2);
    for (unsigned i=3; i<35; ++i) {
        commit((uint8_t)i,(i&1) ? 10 : 1);
        restore((uint8_t)i);
    }
}

int main(int argc,char **argv) {
    assert(argc==2);
    FILE *f=fopen(argv[1],"rb");
    assert(f && !fseek(f,0,SEEK_END) && ftell(f)==2048*SECTOR);
    rewind(f);
    assert(fread(initial,1,sizeof initial,f)==sizeof initial);
    assert(fclose(f)==0);
    memcpy(disk,initial,sizeof disk);
    memset(identity+54,' ',40);
    const char model[]="QEMU HARDDISK";
    for (unsigned i=0; i<sizeof model-1; ++i) identity[54+(i^1)]=model[i];
    identity[99]=2;
    identity[121]=identity[201]=8;
    test_device();
    test_recovery();
    puts("volume PASS (device/marker, 9 torn sectors, flush failures, readback, CRC fallback, reload)");
    return 0;
}
