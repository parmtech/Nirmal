// SPDX-License-Identifier: Apache-2.0
// Exercise the native decoder, CPL 3 adapter, supervisor allowlist and
// store together. Substitute serial input, page checks and disk commits.
#include "guest.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint8_t serial_in(unsigned port);
// Include the private dispatcher for direct syscall tests. The hosted
// linker discards the unused hardware boot path with --gc-sections.
#define in serial_in
#define DISK
#include "console.c"
#undef in

extern void shell_main(void);
extern int32_t nirmal_export_edit(int32_t);
extern int32_t nirmal_export_pathlen(int32_t);
unsigned volume_error,volume_command,volume_sector,volume_status;

#define STEP(s,r) {s "\n",r,sizeof(s),0}
#define OK(s) {s "\n","OK\n",sizeof(s),1}
#define BAD(s) STEP(s,"ERR\n")
#define HIST(x) STEP("H","H:" x "\n")
#define TEA "e0a89ae0a8bee0a8b9"
#define TEXT "20e0a8aee0a987e0a8b0e0a8be20f09f988020"
#define NAME "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
#define HEX "6161616161616161616161616161616161616161616161616161616161616161"
static const struct step {
    const char *input,*output;
    size_t length;
    unsigned commit;
} steps[]={
    HIST(""), STEP("L","END\n"),
    OK("D09ਚਾਹ"), OK("N13ਚਾਹ/ਆ"), STEP("R01","T:\n"), HIST("01"),
    OK("W13ਚਾਹ/ਆ ਮੇਰਾ 😀 "), HIST("01"), STEP("R01","T:" TEXT "\n"),
    BAD("M09ਚਾਹfoo"), BAD("C09ਚਾਹbar"), BAD("W09ਚਾਹwrong"), HIST("01"),
    OK("C13ਚਾਹ/ਆਚਾਹ/ਅ"), HIST(""), STEP("R02","T:" TEXT "\n"), HIST("02"),
    BAD("M13ਚਾਹ/ਅਚਾਹ/ਆ"), BAD("C13ਚਾਹ/ਆਚਾਹ/ਅ"), HIST("02"),
    OK("M13ਚਾਹ/ਅਚਾਹ/ੲ"), HIST(""),
    STEP("L","D00:" TEA "\nF01:" TEA "2fe0a886\nF02:" TEA "2fe0a9b2\nEND\n"),
    STEP("R02","T:" TEXT "\n"), OK("W13ਚਾਹ/ਆ"), HIST("02"),
    STEP("R01","T:\n"), HIST("0102"), STEP("R02","T:" TEXT "\n"),
    OK("N01a"), HIST(""), STEP("R03","T:\n"), OK("D01d"), HIST(""),
    STEP("R03","T:\n"), BAD("N01a"), BAD("D01d"), BAD("N01d"),
    BAD("C01a"), BAD("M01a"), BAD("C01ad"), BAD("C01zb"),
    BAD("W01zno file"), BAD("N03x/y"), BAD("N02.."), BAD("N02 a"),
    BAD("N00"), BAD("N00a"), BAD("N0a"), BAD("N01"), BAD("N02b"),
    BAD("N01bc"), BAD("D01bc"), BAD("N+1b"), BAD("N1/b"), BAD("N0:b"),
    BAD("N੦੧b"), BAD("n01b"), BAD("X01a"), BAD("rm \"a\""), BAD("R03x"),
    BAD("N01\xc0"), BAD("N03\xe0\x80\x80"), BAD("W01a\xc2\x80"),
    BAD("N01b\b"), BAD("N01b\x7f"), BAD("N01b\0"), BAD("W01a\t"),
    BAD("W01ਅ"), BAD("C01a\xe0"), BAD("M01a\xe0"), HIST("03"),
    OK("C01ab"), HIST(""), STEP("R05","T:\n"), STEP("Z","OK\n"), HIST(""),
    BAD("N65" NAME "b"), OK("N64" NAME), OK("W64" NAME NAME NAME),
    STEP("R06","T:" HEX HEX HEX HEX "\n"), HIST("06"),
    BAD("W64" NAME NAME NAME "z"), BAD("M01a" NAME "b"), BAD("C01a" NAME "b"),
    BAD("W01a" NAME NAME NAME NAME), HIST("06"), STEP("R06","T:" HEX HEX HEX HEX "\n"),
    STEP("Q","")
};

static unsigned step,commits,wanted;
static size_t position,used;
static uint8_t disk[FILES_SIZE];
static char reply[4096];
static uint8_t serial_in(unsigned port) {
    if (port==0x3fd) return 1;
    assert(port==0x3f8 && step && position<steps[step-1].length);
    return (uint8_t)steps[step-1].input[position++];
}

int volume_commit(void) {
    files_save(disk);
    ++commits;
    return 1;
}
_Noreturn void guest_failure(const char *file,unsigned line) {
    fprintf(stderr,"editor supervisor failed at %s:%u\n",file,line);
    abort();
}
int guest_buffer(const struct process *p,uint64_t a,uint64_t n,int writable) {
    assert(p==&shell && writable && n);
    return a!=0;
}
int guest_print(const struct process *p,uint64_t a,uint64_t n) {
    assert(p==&shell && a && n && n<=128 && used+n<=sizeof reply);
    memcpy(reply+used,(void *)(uintptr_t)a,n);
    used+=n;
    return (int)n;
}

static void check_reply(void) {
    const char *expected=step ? steps[step-1].output : "NIRMAL_EDITOR_V3\n";
    assert(!step || position==steps[step-1].length);
    if (used!=strlen(expected) || memcmp(reply,expected,used)) {
        fprintf(stderr,"editor line %u expected [%s] received [%.*s]\n",step,expected,(int)used,reply);
        abort();
    }
    if (step) wanted+=steps[step-1].commit;
    assert(wanted==changes && changes==commits && !launches && lines==step);
    uint8_t live[FILES_SIZE];
    files_save(live);
    assert(!memcmp(disk,live,sizeof disk));
    used=position=0;
}

long service(long nr,void *addr,unsigned len) {
    if (nr==LINE) {
        check_reply();
        assert(step<sizeof steps/sizeof *steps);
        ++step;
    }
    struct user_frame f={.rax=nr,.rdi=(uintptr_t)addr,.rsi=len};
    dispatch(&f);
    if (nr==QUIT) {
        check_reply();
        assert(step==sizeof steps/sizeof *steps && shell.exited);
    }
    return (long)f.rax;
}

static void check_headers(void) {
    // Every possible first byte and every pair of length bytes.
    // Only 01..64 in ASCII are legal lengths.
    int ops[256]={['N']=FILES_CREATE,['W']=FILES_WRITE,['D']=FILES_MKDIR,
                  ['C']=FILES_COPY,['M']=FILES_MOVE};
    for (int c=0;c<256;++c) assert(nirmal_export_edit(c)==(ops[c] ? ops[c] : -1));
    for (int a=0;a<256;++a) for (int b=0;b<256;++b) {
        int length=(a-'0')*10+b-'0',expected=-1;
        if (a>='0' && a<='9' && b>='0' && b<='9' && length>=1 && length<=64)
            expected=length;
        assert(nirmal_export_pathlen(a*256+b)==expected);
    }
}

int main(void) {
    check_headers();
    shell.pid=1;
    assert(files_apply(2,FILES_CREATE,(const uint8_t *)"z",1,NULL,0,0,NULL)==0);
    files_save(disk);
    assert(service(GREET,NULL,0)==-38 && service(CALCULATE,NULL,0)==-38 && service(INFO,NULL,0)==-38);
    struct request r={.plen=1,.path={'a'}};
    for (unsigned op=0;op<256;++op) {
        if (op==FILES_READ || op==FILES_LIST || op==FILES_WRITE || op==FILES_CREATE ||
            op==FILES_MKDIR || op==FILES_COPY || op==FILES_MOVE) continue;
        r.op=op;
        assert(service(FILE_OP,&r,sizeof r)==-13);
    }
    shell_main();
    assert(shell.exited && commits && !launches);
    printf("editor PASS (%u lines, %u commits, framed UTF-8, read history, supervisor restrictions)\n",
           lines,changes);
    return 0;
}
