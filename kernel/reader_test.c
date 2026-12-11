// SPDX-License-Identifier: Apache-2.0
// Hosted transcript tests with the actual compiled decoder and K5 store.
#include "files.h"
#include "shell.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

extern void shell_main(void);
extern int32_t nirmal_export_decode(int32_t);
extern int32_t nirmal_export_remember(int32_t);
extern int32_t nirmal_export_recent(int32_t);
extern int32_t nirmal_export_forget(int32_t);

struct step {
    const char *command, *expected;
    unsigned calls;
};
static const struct step *script;
static unsigned line,count,calls,quits;
static size_t used;
static char reply[4096];
static uint8_t before[FILES_SIZE],after[FILES_SIZE];
static int fault;

static void check(void) {
    const char *want=line ? script[line-1].expected : "NIRMAL_READER_V3\n";
    assert(used==strlen(want) && !memcmp(reply,want,used));
    assert(calls==(line ? script[line-1].calls : 0));
    files_save(after);
    assert(!memcmp(before,after,sizeof before));
    calls=used=0;
}

long service(long nr,void *address,unsigned n) {
    if (nr==PRINT) {
        assert(address && n && n<=128 && used+n<=sizeof reply);
        memcpy(reply+used,address,n);
        used+=n;
        return n;
    }
    if (nr==LINE) {
        assert(address && n==255 && line<count);
        check();
        const char *s=script[line++].command;
        if (!s || strlen(s)>n) return -22;
        memcpy(address,s,strlen(s)); // no terminator
        return strlen(s);
    }
    if (nr==FILE_OP) {
        struct request *r=address;
        assert(r && n==sizeof *r && !r->tlen);
        ++calls;
        if (r->op==FILES_LIST) {
            assert(!r->plen && r->ordinal<FILES_SLOTS);
            // Fail the second entry, after a valid first entry was read.
            if (r->ordinal==1) {
                switch (fault) {
                case 1: return -13;
                case 2: return FILES_TEXT+1;
                case 3: memcpy(r->text,"xy",2); return 2;
                case 4: memcpy(r->text,"/\n",2); return 2;
                case 5: memcpy(r->text,"a//\n",4); return 4;
                case 6: memcpy(r->text,"\xc0\xaf\n",3); return 3;
                case 7: memset(r->text,'x',65); r->text[65]='\n'; return 66;
                case 8: memcpy(r->text,"x\0y\n",4); return 4;
                }
            }
        } else {
            assert(r->op==FILES_READ && !r->ordinal && r->plen && r->plen<=FILES_PATH);
            if (fault==9) return -2;
            if (fault==10) return FILES_TEXT+1;
        }
        return files_apply(1,r->op,r->path,r->plen,NULL,0,r->ordinal,r->text);
    }
    assert(nr==QUIT && !address && !n && line==count);
    check();
    ++quits;
    return 0;
}

static void run(const struct step *s,unsigned total) {
    script=s;
    count=total;
    line=quits=0;
    files_save(before);
    shell_main();
    assert(quits==1 && line==count);
}
#define RUN(a) run(a,sizeof(a)/sizeof(*(a)))
#define BAD(x) {x,"ERR\n",0}
#define HISTORY(x) {"H","H:" x "\n",0}
#define RESET {"Z","OK\n",0}
#define EMPTY_FILE(x) {"R" x,"T:\n",2}
#define QUIT_STEP {"Q","",0}
#define PATH "ਚਾਹ/ਮੇਰੀ ਆ"
#define NAME "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
#define HEX "6161616161616161616161616161616161616161616161616161616161616161"

static void put(unsigned pid,unsigned op,const char *name,const char *text) {
    assert(!files_apply(pid,op,(const uint8_t *)name,strlen(name),
                        (const uint8_t *)text,strlen(text),0,NULL));
}

// Compare the compiled ring with a shifting array over many complete laps.
static void check_history(void) {
    int expected[FILES_SLOTS];
    for (int i=0;i<FILES_SLOTS;++i) expected[i]=-1;
    assert(!nirmal_export_forget(0));
    uint32_t seed=1;
    for (unsigned step=0;step<4096;++step) {
        seed=1664525u*seed+1013904223u;
        int ordinal=seed>>28;
        int push=expected[0]!=ordinal;
        assert(nirmal_export_remember(ordinal)==push);
        if (push) {
            for (int i=FILES_SLOTS-1;i>0;--i) expected[i]=expected[i-1];
            expected[0]=ordinal;
        }
        assert(nirmal_export_forget(1)==-1);
        assert(nirmal_export_remember(-1)==-1 && nirmal_export_remember(16)==-1);
        assert(nirmal_export_recent(-1)==-1 && nirmal_export_recent(16)==-1);
        for (int i=0;i<FILES_SLOTS;++i) assert(nirmal_export_recent(i)==expected[i]);
    }
}

int main(void) {
    check_history();
    // Every possible pair of bytes following R and S, including embedded zeros,
    // and all one-byte commands. Only ASCII decimal digits are accepted.
    for (int a=0;a<256;++a) {
        int command=a=='L' ? 16 : a=='Q' ? 17 : a=='H' ? 18 : a=='Z' ? 19 : -1;
        assert(nirmal_export_decode(256+a)==command);
        for (int b=0;b<256;++b) {
            int want=-1;
            if (a=='0' && b>='0' && b<='9') want=b-'0';
            if (a=='1' && b>='0' && b<='5') want=b-'0'+10;
            assert(nirmal_export_decode(((256+'R')*256+a)*256+b)==want);
            assert(nirmal_export_decode(((256+'S')*256+a)*256+b)==(want<0 ? -1 : 32+want));
        }
    }
    assert(nirmal_export_decode(INT32_MIN)==-1);
    assert(nirmal_export_decode(INT32_MAX)==-1);
    for (int c=0;c<256;++c) {
        if (c=='R' || c=='S') continue;
        assert(nirmal_export_decode(((256+c)*256+'0')*256+'0')==-1);
        assert(nirmal_export_decode(((256+c)*256+'1')*256+'5')==-1);
    }
    static const struct step invalid[]={
        BAD(""), BAD(NULL), BAD(" L"), BAD("L "), BAD("l"), BAD("Q!"), BAD("LL"),
        BAD("L00"), BAD("R"), BAD("R0"), BAD("R16"), BAD("R99"), BAD("R000"),
        BAD("R-1"), BAD("R:0"), BAD("R1/"), BAD("R੦੦"), BAD("R0\b"),
        BAD("rm"), BAD("info"), BAD("new \"a\""), BAD(NAME NAME NAME NAME),
        BAD("HH"), BAD("H00"), BAD("h"), BAD("z"), BAD(" Z"), BAD("Z00"),
        BAD("S"), BAD("S0"), BAD("S16"), BAD("S99"), BAD("s01"),
        {"L","END\n",1}, {"R00","ERR\n",1}, {"S00","ERR\n",1}, HISTORY(""), RESET, HISTORY(""), QUIT_STEP
    };
    RUN(invalid);
    put(2,FILES_CREATE,"hidden","");
    put(1,FILES_MKDIR,"ਚਾਹ","");
    put(1,FILES_CREATE,PATH,"");
    put(1,FILES_WRITE,PATH," ਮੇਰਾ 😀  ");
    put(1,FILES_CREATE,"empty","");
    static const struct step visible[]={
        {"R01","T:20e0a8aee0a987e0a8b0e0a8be20f09f98802020\n",2},
        {"L","D00:e0a89ae0a8bee0a8b9\n"
             "F01:e0a89ae0a8bee0a8b92fe0a8aee0a987e0a8b0e0a98020e0a886\n"
             "F02:656d707479\nEND\n",4},
        {"R00","ERR\n",1}, {"S00","ERR\n",1}, {"S02","T:\n",2}, HISTORY("01"), EMPTY_FILE("02"), {"R03","ERR\n",1}, {"S03","ERR\n",1},
        BAD("Z "), HISTORY("0201"), EMPTY_FILE("02"), HISTORY("0201"), QUIT_STEP
    };
    RUN(visible);
    static const struct step bad_list[]={
        HISTORY(""), EMPTY_FILE("02"), {"L","ERR\n",2}, {"R01","ERR\n",1}, HISTORY("02"), QUIT_STEP
    };
    static const struct step bad_read[]={{"R01","ERR\n",2},{"S01","ERR\n",2},HISTORY(""),QUIT_STEP};
    for (fault=1;fault<=8;++fault) RUN(bad_list);
    for (fault=9;fault<=10;++fault) RUN(bad_read);
    fault=0;

    static const uint8_t empty[FILES_SIZE]={0};
    assert(files_load(empty));
    for (unsigned i=0;i<15;++i) {
        char path[]={'a'+i,0};
        put(1,FILES_CREATE,path,"");
    }
    put(1,FILES_CREATE,NAME,"");
    put(1,FILES_WRITE,NAME,NAME NAME);
    static const struct step full[]={
        {"L","F00:61\nF01:62\nF02:63\nF03:64\nF04:65\nF05:66\nF06:67\nF07:68\n"
             "F08:69\nF09:6a\nF10:6b\nF11:6c\nF12:6d\nF13:6e\nF14:6f\n"
             "F15:" HEX HEX "\nEND\n",16},
        HISTORY(""), {"S15","T:" HEX HEX HEX HEX "\n",2}, HISTORY(""), EMPTY_FILE("03"), EMPTY_FILE("01"), EMPTY_FILE("02"),
        HISTORY("020103"), HISTORY("020103"), EMPTY_FILE("01"), HISTORY("01020103"),
        RESET, HISTORY(""), EMPTY_FILE("00"), EMPTY_FILE("00"), HISTORY("00"),
        EMPTY_FILE("01"), EMPTY_FILE("02"), EMPTY_FILE("03"), EMPTY_FILE("04"),
        EMPTY_FILE("05"), EMPTY_FILE("06"), EMPTY_FILE("07"), EMPTY_FILE("08"),
        EMPTY_FILE("09"), EMPTY_FILE("10"), EMPTY_FILE("11"), EMPTY_FILE("12"),
        EMPTY_FILE("13"), EMPTY_FILE("14"), {"R15","T:" HEX HEX HEX HEX "\n",2},
        HISTORY("15141312111009080706050403020100"), EMPTY_FILE("03"),
        HISTORY("03151413121110090807060504030201"), RESET, HISTORY(""),
        EMPTY_FILE("03"), HISTORY("03"), QUIT_STEP
    };
    RUN(full);
    puts("reader PASS (decoder, visible ordinals, UTF-8 hex, malformed replies, history, limits, unchanged store)");
    return 0;
}
