// SPDX-License-Identifier: Apache-2.0
// CPL 3 serial reader and editor. The editor's extra decoder sees only
// the three-byte frame header, never a path or the contents of a file.
#include "files.h"
#include "shell.h"
#include "../compiler/src/utf8.h"

extern int32_t nirmal_export_decode(int32_t);
extern int32_t nirmal_export_remember(int32_t);
extern int32_t nirmal_export_recent(int32_t);
extern int32_t nirmal_export_forget(int32_t);
#ifdef EDITOR
extern int32_t nirmal_export_edit(int32_t);
extern int32_t nirmal_export_pathlen(int32_t);
#endif
#ifdef HOST_READER
extern long service(long,void *,unsigned);
#else
static long service(long nr,void *addr,unsigned length) {
    __asm__ volatile("int $0x80" : "+a"(nr) : "D"(addr),"S"((uint64_t)length) : "memory","cc");
    return nr;
}
#endif

enum { LIST=16, EXIT=17, HISTORY=18, CLEAR=19 };
_Static_assert(FILES_SLOTS==16, "reader.nirmal uses indices 00..15");
struct entry {
    uint8_t path[FILES_PATH], length, directory;
};

#define PRINT_LITERAL(s) service(PRINT,(void *)(s),sizeof(s)-1)

// Guest PRINT accepts at most 128 bytes. A full text slot needs two calls.
static void hex_line(const uint8_t *data,unsigned length) {
    static const char digits[]="0123456789abcdef";
    char chunk[128];
    while (length) {
        unsigned n=length>64 ? 64 : length;
        for (unsigned i=0;i<n;++i) {
            chunk[2*i]=digits[data[i]>>4];
            chunk[2*i+1]=digits[data[i]&15];
        }
        service(PRINT,chunk,2*n);
        data+=n;
        length-=n;
    }
    PRINT_LITERAL("\n");
}

// LIST appends LF and marks directories with a slash. Neither marker
// belongs to the path returned to the host or passed back to READ.
static int lookup(unsigned ordinal,struct entry *e) {
    struct request req={.op=FILES_LIST,.ordinal=ordinal};
    long n=service(FILE_OP,&req,sizeof req);
    if (!n) return 0;
    if (n<2 || n>FILES_PATH+2 || req.text[n-1]!='\n') return -1;
    --n;
    e->directory=req.text[n-1]=='/';
    n-=e->directory;
    if (!n || n>FILES_PATH || req.text[n-1]=='/' || !nirmal_utf8(req.text,n)) return -1;
    for (long i=0;i<n;++i) {
        uint8_t c=req.text[i];
        if (c<32 || c==127 || c=='"' || (c==0xc2 && req.text[i+1]<0xa0)) return -1;
        if (c=='/' && (!i || req.text[i-1]=='/')) return -1;
        e->path[i]=c;
    }
    e->length=n;
    return 1;
}

static int list(void) {
    // Stage the bounded listing on the private data page. A malformed
    // later reply must result in ERR alone, with no partial listing.
    static struct entry entries[FILES_SLOTS];
    unsigned count=0;
    while (count<FILES_SLOTS) {
        int result=lookup(count,&entries[count]);
        if (result<0) return 0;
        if (!result) break;
        ++count;
    }
    for (unsigned i=0;i<count;++i) {
        const struct entry *e=&entries[i];
        char prefix[]={e->directory?'D':'F','0'+i/10,'0'+i%10,':'};
        service(PRINT,prefix,sizeof prefix);
        hex_line(e->path,e->length);
    }
    PRINT_LITERAL("END\n");
    return 1;
}

static int read_file(unsigned ordinal,int remember) {
    struct entry e;
    if (lookup(ordinal,&e)!=1 || e.directory) return 0;
    struct request req={.op=FILES_READ,.plen=e.length};
    for (unsigned i=0;i<e.length;++i) req.path[i]=e.path[i];
    long n=service(FILE_OP,&req,sizeof req);
    if (n<0 || n>FILES_TEXT) return 0;
    if (remember) nirmal_export_remember(ordinal);
    PRINT_LITERAL("T:");
    hex_line(req.text,n);
    return 1;
}

static void history(void) {
    char reply[2+2*FILES_SLOTS+1]={'H',':'};
    unsigned n=2;
    for (int i=0;i<FILES_SLOTS;++i) {
        int ordinal=nirmal_export_recent(i);
        if (ordinal<0) break;
        reply[n++]='0'+ordinal/10;
        reply[n++]='0'+ordinal%10;
    }
    reply[n++]='\n';
    service(PRINT,reply,n);
}

#ifdef EDITOR
static int edit(const uint8_t *input,unsigned length) {
    int op=nirmal_export_edit(input[0]);
    if (op<0) return 0;
    unsigned path=nirmal_export_pathlen(input[1]*256+input[2]);
    if (!path || path>FILES_PATH || path+3>length) return 0;
    unsigned tail=length-3-path;
    if (op==FILES_COPY || op==FILES_MOVE) {
        if (!tail || tail>FILES_PATH) return 0;
    } else if (tail>(op==FILES_WRITE ? FILES_TEXT : 0)) return 0;

    // The supervisor validates both UTF-8 fields separately, checks that
    // transfers have a regular source, and commits before returning success.
    struct request req={.op=op,.plen=path,.tlen=tail};
    for (unsigned i=0;i<path;++i) req.path[i]=input[3+i];
    for (unsigned i=0;i<tail;++i) req.text[i]=input[3+path+i];
    if (service(FILE_OP,&req,sizeof req)!=0) return 0;
    if (op!=FILES_WRITE) nirmal_export_forget(0);
    return 1;
}
#endif

void shell_main(void) {
    uint8_t input[255];
    nirmal_export_forget(0);
#ifdef EDITOR
    PRINT_LITERAL("NIRMAL_EDITOR_V3\n");
#else
    PRINT_LITERAL("NIRMAL_READER_V3\n");
#endif
    for (;;) {
        long length=service(LINE,input,sizeof input);
#ifdef EDITOR
        if (length>3 && length<=(long)sizeof input && edit(input,length)) {
            PRINT_LITERAL("OK\n");
            continue;
        }
#endif
        if (length>0 && length<=3) {
            int32_t word=1;
            for (long i=0;i<length;++i) word=word*256+input[i];
            int32_t cmd=nirmal_export_decode(word);
            if (cmd==EXIT) {
                service(QUIT,0,0);
                return;
            }
            if (cmd==HISTORY) {
                history();
                continue;
            }
            if (cmd==CLEAR) {
                nirmal_export_forget(0);
                PRINT_LITERAL("OK\n");
                continue;
            }
            if (cmd==LIST && list()) continue;
            if (cmd>=0 && cmd<FILES_SLOTS && read_file(cmd,1)) continue;
            if (cmd>=32 && cmd<32+FILES_SLOTS && read_file(cmd-32,0)) continue;
        }
        PRINT_LITERAL("ERR\n");
    }
}
