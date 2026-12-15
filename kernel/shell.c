// SPDX-License-Identifier: Apache-2.0
// User-side syscall adapter, quoted arguments and console formatting.
// Nirmal owns the command vocabulary and exact byte matching.
#include "shell.h"
extern int32_t nirmal_export_op(int32_t);
#ifdef HOST_SHELL
extern long service(long,void *,unsigned);
#else
static long service(long nr,void *addr,unsigned length) {
    __asm__ volatile("int $0x80" : "+a"(nr) : "D"(addr),"S"((uint64_t)length) : "memory","cc");
    return nr;
}
#endif
static void print_bytes(const void *data, unsigned n) {
    const uint8_t *s=data;
    while (n) {
        unsigned chunk=print_chunk(s,n);
        if (service(PRINT,(void *)s,chunk)!=chunk) return;
        s+=chunk;
        n-=chunk;
    }
}
static void print(const char *s) {
    unsigned n=0;
    while (s[n]) ++n;
    print_bytes(s,n);
}
static int equal(const uint8_t *arg,unsigned n,const char *literal) {
    unsigned i=0;
    while (i<n && literal[i] && arg[i]==(unsigned char)literal[i]) ++i;
    return i==n && !literal[i];
}
static unsigned char *spaces(unsigned char *s) {
    while (*s==' ') ++s;
    return s;
}
static unsigned char *quoted(unsigned char *s,uint8_t *out,uint8_t *length,unsigned limit) {
    if (*s!='"') return 0;
    ++s;
    unsigned n=0;
    while (*s && *s!='"') {
        if (n==limit) return 0;
        out[n++]=*s++;
    }
    if (!*s) return 0;
    *length=n;
    return s+1;
}

// Negation anywhere in the command words means: do not execute, ask.
// A guessed execution after ਨਾ/ਨਹੀਂ/ਮਤ is exactly the error to avoid.
static int negated(const unsigned char *s) {
    static const char *const words[] = {"ਨਾ", "ਨਹੀਂ", "ਮਤ"};
    while (*s && *s != '"') {
        while (*s == ' ') ++s;
        const unsigned char *start = s;
        while (*s && *s != ' ' && *s != '"') ++s;
        for (unsigned i = 0; i < 3; ++i)
            if (equal(start, (unsigned)(s - start), words[i])) return 1;
    }
    return 0;
}

static uint8_t pending_delete[64];
static unsigned pending_delete_len;
static int execute(unsigned char *s) {
    struct request req={0};
    // Confirmation is single-use and valid only for the next input.
    // Preserve the preceding path for comparison, but invalidate its
    // authority before any blank/negated/unknown/malformed early return.
    unsigned previous_delete_len=pending_delete_len;
    pending_delete_len=0;
    s=spaces(s);
    if (!*s) return 0;
    if (negated(s)) {
        print("ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ? ਮਦਦ ਲਿਖੋ\n");
        return 0;
    }
    int separated=0;
    while (*s && *s!='"') {
        if (*s==' ') {
            s=spaces(s);
            if (!*s || *s=='"') { separated=1; break; }
            nirmal_export_op(' ');
        } else {
            nirmal_export_op(*s++);
        }
    }
    int op=nirmal_export_op(0);
    if (op<0) return -23; // unknown spelling: clarify, never guess
    int two_paths=op==10 || op==11;
    if (op==0 || (op>=2 && op<=6) || two_paths) {
        if (!separated) return -22;
        s=quoted(s,req.path,&req.plen,sizeof req.path);
        if (!s || !req.plen) return -22;
        if (op==3 || two_paths) {
            if (*s!=' ') return -22;
            unsigned limit=two_paths ? sizeof req.path : sizeof req.text;
            s=quoted(spaces(s),req.text,&req.tlen,limit);
            if (!s || (two_paths && !req.tlen)) return -22;
        }
    }
    if (*spaces(s)) return -22;
    if (op==7) {
        print("ਫਾਈਲਾਂ ਵਿਖਾਓ | ਫੋਲਡਰ ਬਣਾਓ | ਫਾਈਲ ਬਣਾਓ | ਲਿਖੋ\n");
        print("ਪੜ੍ਹੋ | ਮਿਟਾਓ | ਚਲਾਓ | ਜਾਣਕਾਰੀ | ਬੰਦ ਕਰੋ\n");
        print("ਨਾਂ ਬਦਲੋ | ਲਿਜਾਓ | ਕਾਪੀ ਕਰੋ | ਚਲਾਓ \"ਸਲਾਮ\"\n");
        print("ls mkdir new write cat rm mv cp run info exit\n");
        return 0;
    }
    if (op==8) return 1;
    if (op==9) return service(INFO,0,0);
    if (op==0) {
        if (equal(req.path,req.plen,"ਸਲਾਮ") || equal(req.path,req.plen,"greet")) {
            long status=service(GREET,0,0);
            if (status==65) {
                print("ਨਾਂ ਪੜ੍ਹਿਆ ਨਹੀਂ ਗਿਆ | UTF-8, 255 bytes\n");
                return 0;
            }
            return status==0 ? 0 : -22;
        }
        if (!equal(req.path,req.plen,"ਹਿਸਾਬ") && !equal(req.path,req.plen,"calc")) return -2;
        long result=service(CALCULATE,0,0);
        if (result<0) return (int)result;
        char digits[24]={0};
        unsigned i=22;
        digits[i]='\n';
        do { digits[--i]='0'+result%10; result/=10; } while (result);
        print(digits+i);
        return 0;
    }
    // Destructive delete needs the same command twice: first asks,
    // second confirms. Any other command clears the pending delete,
    // so a stray repeat later can never execute an old intent.
    if (op==5) {
        int same=previous_delete_len==req.plen;
        for (unsigned i=0;same && i<req.plen;++i) same=pending_delete[i]==req.path[i];
        if (!same) {
            for (unsigned i=0;i<req.plen;++i) pending_delete[i]=req.path[i];
            pending_delete_len=req.plen;
            print("ਪੱਕਾ ਮਿਟਾਵਾਂ? ਉਹੀ ਹੁਕਮ ਫਿਰ ਲਿਖੋ\n");
            return 0;
        }
        pending_delete_len=0;
    }
    req.op=(uint8_t)op;
    for (;;) {
        long rc=service(FILE_OP,&req,sizeof req);
        if (rc<0) return (int)rc;
        if (op==1 && !rc) {
            if (!req.ordinal) print("ਖਾਲੀ\n");
            return 0;
        }
        if (rc) print_bytes(req.text,(unsigned)rc);
        if (op!=1) break;
        ++req.ordinal;
    }
    if (op==4) print("\n");
    else print("ਠੀਕ\n");
    return 0;
}

void shell_main(void) {
    unsigned char input[256];
    pending_delete_len=0; // no confirmation may survive a shell session
    print("ਨਿਰਮਲ K5.1 | ਮਦਦ | help\n");
    for (;;) {
        print("ਨਿਰਮਲ> ");
        long n=service(LINE,input,sizeof input-1);
        int rc=-22;
        if (n>=0 && n<(long)sizeof input) {
            input[n]=0;
            rc=execute(input);
        } else {
            pending_delete_len=0; // failed/oversized input also cancels
        }
        if (rc==1) {
            print("ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ\n");
            service(QUIT,0,0);
            return;
        }
        if (rc<0) {
            if (rc==-23) print("ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ? ਮਦਦ ਲਿਖੋ\n");
            else if (rc==-2) print("ਨਹੀਂ ਮਿਲਿਆ\n");
            else if (rc==-17) print("ਪਹਿਲਾਂ ਹੀ ਹੈ\n");
            else if (rc==-28) print("ਥਾਂ ਨਹੀਂ\n");
            else if (rc==-39) print("ਫੋਲਡਰ ਖਾਲੀ ਨਹੀਂ\n");
            else print("ਗਲਤ ਹੁਕਮ | ਮਦਦ\n");
        }
    }
}
