// SPDX-License-Identifier: Apache-2.0
// K5 serial console. The shell runs at CPL 3. Only this supervisor adapter
// can poll COM1, modify file slots or select another address space.
#include "guest.h"
#include "shell.h"
#include "files.h"
#include "acpi.h"
#include "mmio.h"
#ifdef DISK
#include "volume.h"
#endif

extern const uint8_t shell_elf[],shell_end[],calc_elf[],calc_end[],greet_elf[],greet_end[];
static struct process shell,child;
static unsigned lines,changes,launches;
static int last_cr;


// Follow RSDP -> RSDT -> MADT once at boot (boot address space),
// mapping each table page read-only+NX through a typed MMIO
// capability into a scratch window slot, copying it out, then
// unmapping. Any validation failure yields 0, never a guess.
static unsigned acpi_cpus;
static uint8_t acpi_buf[4096];
static const uint8_t *acpi_table(uint64_t phys, unsigned *length) {
    if (!phys || phys > 0xffffffffull) return 0;
    for (unsigned page = 0; page < 2; ++page) {
        uint64_t at = (phys & ~4095ull) + page * 4096;
        struct mmio_cap cap = {400, at, MMIO_PRESENT};
        uint64_t pte = mmio_pte(&cap);
        if (!pte || window_pt[400]) return 0;
        map_page(400, pte);
        const volatile uint8_t *src =
            (const volatile uint8_t *)(uintptr_t)(0x400000 + 400 * 4096);
        unsigned off = page ? 0 : (unsigned)(phys & 4095);
        unsigned want = page ? 4096 : 4096 - off;
        unsigned room = 4096 - (page ? (4096 - (unsigned)(phys & 4095)) : 0);
        if (want > room) want = room;
        uint8_t *dst = acpi_buf + (page ? 4096 - (unsigned)(phys & 4095) : 0);
        for (unsigned i = 0; i < want; ++i) dst[i] = src[off + i];
        map_page(400, 0);
        if (!page) {
            const struct sdt_header *h = (const struct sdt_header *)acpi_buf;
            if (h->length < 36 || h->length > 4096) return 0;
            *length = h->length;
            if ((phys & 4095) + h->length <= 4096) break;
        }
    }
    return acpi_buf;
}
static void acpi_discover(void) {
    uintptr_t at = rsdp_scan(0xe0000, 0x100000);
    if (!at) return;
    const struct rsdp *r = (const struct rsdp *)at;
    unsigned length = 0;
    const uint8_t *rsdt = acpi_table(r->rsdt, &length);
    if (!rsdt || !sdt_valid((const struct sdt_header *)rsdt, "RSDT")) return;
    unsigned entries = (length - 36) / 4;
    uint32_t ptrs[64];
    if (entries > 64) entries = 64;
    for (unsigned i = 0; i < entries; ++i) {
        const uint8_t *e = rsdt + 36 + i * 4;
        ptrs[i] = e[0] | e[1] << 8 | (uint32_t)e[2] << 16 | (uint32_t)e[3] << 24;
    }
    for (unsigned i = 0; i < entries; ++i) {
        unsigned mlength = 0;
        const uint8_t *madt = acpi_table(ptrs[i], &mlength);
        if (!madt) continue;
        int count = madt_cpu_count((const struct sdt_header *)madt);
        if (count > 0) { acpi_cpus = (unsigned)count; return; }
    }
}

static void emit(uint8_t byte) {
    while (!(in(0x3fd)&0x20)) {}
    out(0x3f8,byte);
}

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
    }
    emit('\n');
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
    int rc=files_apply(shell.pid,r.op,r.path,r.plen,r.text,r.tlen,r.ordinal,result);
    if (rc<0) return rc;
    CHECK(rc<=FILES_TEXT);
    if (r.op==FILES_READ || r.op==FILES_LIST) {
        for (int i=0;i<rc;++i) user[offsetof(struct request,text)+i]=result[i];
    } else {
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
    return rc;
}

// Only the two linked programs may run. Keep the shell suspended until
// the child has exited, including while a greeting waits for user input.
static int launch(int greeting) {
    guest_leave();
    int before=nirmal_export_count(0);
    if (greeting) guest_prepare(&child,2,greet_elf,greet_end);
    else guest_prepare(&child,2,calc_elf,calc_end);
    CHECK(nirmal_export_count(0)==before-5);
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

static void dispatch(struct user_frame *f) {
    int result=-38;
    switch (f->rax) {
    case PRINT: result=guest_print(&shell,f->rdi,f->rsi); break;
    case LINE: result=get_line(&shell,f->rdi,f->rsi); break;
    case FILE_OP: result=file_request(f->rdi,f->rsi); break;
    case CALCULATE: result=launch(0); break;
    case GREET: result=launch(1); break;
    case INFO:
#ifdef DISK
        say("Nirmal K5.1 | x86_64 | ring 3 | IDE | 16 | abi=1 | acpi=");
#else
        say("Nirmal K5.1 | x86_64 | ring 3 | RAM | 16 | abi=1 | acpi=");
#endif
        decimal(acpi_cpus ? 1 : 0);
        say(" | cpus=");
        decimal(acpi_cpus);
        say("\n");
        result=0;
        break;
    case ABI_VERSION: result=NIRMAL_ABI_VERSION; break;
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
    acpi_discover();
    guest_start();
#ifdef DISK
    if (!volume_mount()) {
        say("NIRMAL_VOLUME_REJECTED\n");
        return 1;
    }
#endif
    guest_prepare(&shell,1,shell_elf,shell_end);
    CHECK(nirmal_export_count(0)==before-5);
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
