// SPDX-License-Identifier: Apache-2.0
// K5 serial console. The shell runs at CPL 3. Only this supervisor adapter
// can poll COM1, modify file slots or select another address space.
#include "guest.h"
#include "shell.h"
#include "files.h"
#ifdef DISK
#include "volume.h"
#endif

#if defined(READER) && defined(EDITOR)
#error Reader and editor are separate guests
#endif
#if defined(READER) || defined(EDITOR)
#define WIRE
#ifndef DISK
#error The serial protocol requires a mounted disk
#endif
#endif

extern const uint8_t shell_elf[],shell_end[];
static struct process shell;
#ifndef WIRE
extern const uint8_t calc_elf[],calc_end[],greet_elf[],greet_end[];
static struct process child;
#endif
static unsigned lines,changes,launches;
static int last_cr;

#ifndef WIRE
static void emit(uint8_t byte) {
    while (!(in(0x3fd)&0x20)) {}
    out(0x3f8,byte);
}
#endif

// Drain a malformed or oversized line to its delimiter. In particular,
// an embedded NUL cannot turn an invalid command into a shorter valid one.
static int get_line(const struct process *caller,uint64_t address,uint64_t length) {
    if (length!=255 || !guest_buffer(caller,address,length,1)) return -14;
    uint8_t bytes[255];
    unsigned n=0;
    int bad=0;
    for (;;) {
        uint8_t state;
        do { state=in(0x3fd); } while (!(state&1));
        uint8_t c=in(0x3f8);
        if (state&0x1e) bad=1;
        if (last_cr && c=='\n') { last_cr=0; continue; }
        last_cr=c=='\r';
        if (last_cr || c=='\n') break;
        if (bad) continue;
#ifdef WIRE
        // The wire protocol has no terminal editing. Never echo commands
        // or let backspace/DEL turn malformed input into a valid request.
#ifdef READER
        if (c>127) { bad=1; continue; }
#endif
        if (c<32 || c==127 || n==sizeof bytes) bad=1;
        else bytes[n++]=c;
#else
        if (c==8 || c==127) {
            if (n) {
                do { --n; } while (n && (bytes[n]&0xc0)==0x80);
                say(caller==&shell ? "\r\033[Kਨਿਰਮਲ> " : "\r\033[K");
                for (unsigned i=0;i<n;++i) emit(bytes[i]);
            }
        } else if (c<32 || n==sizeof bytes) {
            bad=1;
        } else {
            bytes[n++]=c;
            emit(c);
        }
#endif
    }
#ifndef WIRE
    emit('\n');
#endif
    ++lines;
    if (bad) return -22;
    volatile uint8_t *dst=(volatile uint8_t *)(uintptr_t)address;
    for (unsigned i=0;i<n;++i) dst[i]=bytes[i];
    return (int)n;
}

static int file_request(uint64_t address,uint64_t length) {
    if (length!=sizeof(struct request) || !guest_buffer(&shell,address,length,1)) return -14;
    struct request r;
    volatile uint8_t *user=(volatile uint8_t *)(uintptr_t)address;
    for (unsigned i=0;i<sizeof r;++i) ((uint8_t *)&r)[i]=user[i];
    uint8_t result[FILES_TEXT];
    // Enforce capabilities before touching the store, even for a guest
    // that bypasses the command decoder and issues its own FILE_OP.
#ifdef READER
    if (r.op!=FILES_LIST && r.op!=FILES_READ) return -13;
#elif defined(EDITOR)
    switch (r.op) {
    case FILES_LIST: case FILES_READ: case FILES_CREATE: case FILES_MKDIR: case FILES_WRITE:
        break;
    case FILES_COPY: case FILES_MOVE:
        // Reject subtree transfers. A regular file is readable even if
        // empty. No guest code or other writer can run between these calls.
        if (files_apply(shell.pid,FILES_READ,r.path,r.plen,NULL,0,0,result)<0) return -13;
        break;
    default: return -13;
    }
#endif
    int rc=files_apply(shell.pid,r.op,r.path,r.plen,r.text,r.tlen,r.ordinal,result);
    if (rc<0) return rc;
    CHECK(rc<=FILES_TEXT);
    if (r.op==FILES_READ || r.op==FILES_LIST) {
        for (int i=0;i<rc;++i) user[offsetof(struct request,text)+i]=result[i];
    }
#ifndef READER
    else {
        // A failed commit stops the session before reporting success or
        // accepting further changes. Only a remount can resolve that case.
#ifdef DISK
        if (!volume_commit()) {
            say("VOLUME_FAIL line="); decimal(volume_error);
            say(" operation="); decimal(volume_command);
            say(" sector="); decimal(volume_sector);
            say(" status="); decimal(volume_status); say("\n");
            CHECK(0);
        }
#endif
        ++changes;
    }
#endif
    return rc;
}

#ifndef WIRE
// Only the two linked programs may run. Keep the shell suspended until
// the child has exited, including while a greeting waits for user input.
static int launch(int greeting) {
    guest_leave();
    int before=nirmal_export_count(0);
    if (greeting) guest_prepare(&child,2,greet_elf,greet_end);
    else guest_prepare(&child,2,calc_elf,calc_end);
    CHECK(nirmal_export_count(0)==before-4);
    guest_activate(&child);
    for (;;) {
        guest_trap(&child);
        struct user_frame *f=&child.regs;
        CHECK(f->vector==128 && !f->error);
        if (f->rax==QUIT) break;
        // The calculator has only exit. Neither child has file access
        // or the ability to start another process.
        int rc=-38;
        if (greeting && f->rax==PRINT) rc=guest_print(&child,f->rdi,f->rsi);
        if (greeting && f->rax==LINE) rc=get_line(&child,f->rdi,f->rsi);
        f->rax=(uint64_t)(int64_t)rc;
    }
    CHECK(child.regs.rdi<=INT32_MAX);
    int result=(int)child.regs.rdi;
    child.exited=1;
    guest_leave();
    guest_destroy(&child);
    CHECK(nirmal_export_count(0)==before);
    ++launches;
    guest_activate(&shell);
    return result;
}
#endif

static void dispatch(struct user_frame *f) {
    int result=-38;
    switch (f->rax) {
    case PRINT: result=guest_print(&shell,f->rdi,f->rsi); break;
    case LINE: result=get_line(&shell,f->rdi,f->rsi); break;
    case FILE_OP: result=file_request(f->rdi,f->rsi); break;
#ifndef WIRE
    case CALCULATE: result=launch(0); break;
    case GREET: result=launch(1); break;
    case INFO:
#ifdef DISK
        say("Nirmal K5.1 | x86_64 | ring 3 | IDE | 16\n");
#else
        say("Nirmal K5.1 | x86_64 | ring 3 | RAM | 16\n");
#endif
        result=0;
        break;
#endif
    case QUIT:
        CHECK(!f->rdi);
        shell.exited=1;
        return;
    }
    f->rax=(uint64_t)(int64_t)result;
}

int console_probe(void) {
    int before=nirmal_export_count(0);
    CHECK(before>=8);
    guest_start();
#ifdef DISK
    if (!volume_mount()) {
        say("NIRMAL_VOLUME_REJECTED\n");
        return 1;
    }
#endif
    guest_prepare(&shell,1,shell_elf,shell_end);
    CHECK(nirmal_export_count(0)==before-4);
    guest_activate(&shell);
    while (!shell.exited) {
        guest_trap(&shell);
        CHECK(shell.regs.vector==128 && !shell.regs.error);
        dispatch(&shell.regs);
    }
    guest_leave();
    guest_destroy(&shell);
    CHECK(nirmal_export_count(0)==before && !window_pt[SCRATCH]);
    say("NIRMAL_SHELL_OK lines="); decimal(lines);
    say(" changes="); decimal(changes);
    say(" apps="); decimal(launches);
    say(" frames_restored=1\n");
    return 0;
}
