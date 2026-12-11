// SPDX-License-Identifier: Apache-2.0
// Hosted transcript tests with the actual compiled decoder and K5 store.
#include "files.h"
#include "shell.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

extern void shell_main(void);
extern int32_t nirmal_export_decode(int32_t);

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
    const char *want=line ? script[line-1].expected : "NIRMAL_READER_V1\n";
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
#define QUIT_STEP {"Q","",0}
#define PATH "ਚਾਹ/ਮੇਰੀ ਆ"
#define NAME "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
#define HEX "6161616161616161616161616161616161616161616161616161616161616161"

static void put(unsigned pid,unsigned op,const char *name,const char *text) {
    assert(!files_apply(pid,op,(const uint8_t *)name,strlen(name),
                        (const uint8_t *)text,strlen(text),0,NULL));
}

int main(void) {
    // Every possible pair of bytes following R, including embedded zeros,
    // and all one-byte commands. Only ASCII decimal digits are accepted.
    for (int a=0;a<256;++a) {
        assert(nirmal_export_decode(256+a)==(a=='L' ? 16 : a=='Q' ? 17 : -1));
        for (int b=0;b<256;++b) {
            int want=-1;
            if (a=='0' && b>='0' && b<='9') want=b-'0';
            if (a=='1' && b>='0' && b<='5') want=b-'0'+10;
            assert(nirmal_export_decode(((256+'R')*256+a)*256+b)==want);
        }
    }
    static const struct step invalid[]={
        BAD(""), BAD(NULL), BAD(" L"), BAD("L "), BAD("l"), BAD("Q!"), BAD("LL"),
        BAD("L00"), BAD("R"), BAD("R0"), BAD("R16"), BAD("R99"), BAD("R000"),
        BAD("R-1"), BAD("R:0"), BAD("R1/"), BAD("R੦੦"), BAD("R0\b"),
        BAD("rm"), BAD("info"), BAD("new \"a\""), BAD(NAME NAME NAME NAME),
        {"L","END\n",1}, {"R00","ERR\n",1}, QUIT_STEP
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
        {"R00","ERR\n",1}, {"R02","T:\n",2}, {"R03","ERR\n",1}, QUIT_STEP
    };
    RUN(visible);
    static const struct step bad_list[]={{"L","ERR\n",2},{"R01","ERR\n",1},QUIT_STEP};
    static const struct step bad_read[]={{"R01","ERR\n",2},QUIT_STEP};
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
        {"R15","T:" HEX HEX HEX HEX "\n",2}, QUIT_STEP
    };
    RUN(full);
    puts("reader PASS (decoder, visible ordinals, UTF-8 hex, malformed replies, limits, unchanged store)");
    return 0;
}
