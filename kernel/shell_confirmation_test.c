// SPDX-License-Identifier: Apache-2.0
// Focused host regression. Uses real kernel/shell.c; mock vocabulary and syscalls.
// No real file is removed. The FILE_OP count is the authorization oracle.
#include "shell.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

void shell_main(void);
struct step { const char *input; long error; unsigned deletes; };
static const struct step *steps;
static size_t step_count, next_step;
static unsigned actual_deletes, errors;
static const char *case_name;
static char command[128];
static size_t used;
static void check_previous(void) {
    if (!next_step) return;
    unsigned expect=steps[next_step-1].deletes;
    if (actual_deletes != expect) {
        fprintf(stderr,"FAIL %s step %zu: expected deletes=%u actual=%u\n",case_name,next_step,expect,actual_deletes);
        ++errors;
    }
}
int32_t nirmal_export_op(int32_t byte) {
    if (byte) {
        if (used < sizeof(command)-1) command[used++]=(char)byte;
        return 0;
    }
    command[used]=0; used=0;
    if (!strcmp(command,"rm") || !strcmp(command,"ਮਿਟਾਓ")) return 5;
    if (!strcmp(command,"cat")) return 4;
    if (!strcmp(command,"help")) return 7;
    if (!strcmp(command,"exit")) return 8;
    return -1;
}
long service(long nr,void *addr,unsigned length) {
    if (nr==LINE) {
        check_previous();
        if (next_step>=step_count) {
            fputs("test input exhausted\n",stderr); exit(2);
        }
        const struct step *s=&steps[next_step++];
        if (!s->input) return s->error;
        size_t n=strlen(s->input);
        if (n>length) { fputs("test string too long\n",stderr); exit(2); }
        memcpy(addr,s->input,n); return (long)n;
    }
    if (nr==FILE_OP) {
        struct request *req=addr;
        if (length!=sizeof(*req)) exit(2);
        if (req->op==5) ++actual_deletes;
        return 0;
    }
    if (nr==QUIT) {check_previous(); return 0;}
    if (nr==PRINT) return 0;
    fprintf(stderr,"unexpected syscall %ld\n",nr); exit(2);
}
#define S(s,n) {s,0,n}
#define ERR(e,n) {NULL,e,n}
#define ASK S("rm \"keep\"",0)
#define AGAIN S("rm \"keep\"",0)
#define CONFIRM S("rm \"keep\"",1)
#define EXIT(n) S("exit",n)
static void run_case(const char *name,const struct step *seq,size_t count) {
    unsigned before=errors;
    case_name=name; steps=seq; step_count=count; next_step=0; actual_deletes=0; used=0;
    shell_main();
    if(next_step!=count) { fprintf(stderr,"FAIL %s incomplete input\n",name); ++errors; }
    printf("%s %s\n",errors==before?"PASS":"FAIL",name);
}
#define CASE(name,...) do {const struct step seq[]={__VA_ARGS__}; run_case(name,seq,sizeof(seq)/sizeof(*seq));} while(0)
int main(void) {
    CASE("adjacent confirmation",ASK,CONFIRM,EXIT(1));
    CASE("blank cancels",ASK,S("",0),AGAIN,CONFIRM,EXIT(1));
    CASE("spaces cancel",ASK,S("   ",0),AGAIN,CONFIRM,EXIT(1));
    CASE("unknown cancels",ASK,S("unknown",0),AGAIN,CONFIRM,EXIT(1));
    CASE("negated command cancels",ASK,S("ਨਾ ਮਿਟਾਓ \"keep\"",0),AGAIN,CONFIRM,EXIT(1));
    CASE("missing quote cancels",ASK,S("rm \"keep",0),AGAIN,CONFIRM,EXIT(1));
    CASE("extra argument cancels",ASK,S("rm \"keep\" \"other\"",0),AGAIN,CONFIRM,EXIT(1));
    CASE("valid help cancels",ASK,S("help",0),AGAIN,CONFIRM,EXIT(1));
    CASE("valid read cancels",ASK,S("cat \"keep\"",0),AGAIN,CONFIRM,EXIT(1));
    CASE("read error cancels",ASK,ERR(-1,0),AGAIN,CONFIRM,EXIT(1));
    CASE("oversized reported length cancels",ASK,ERR(256,0),AGAIN,CONFIRM,EXIT(1));
    CASE("different path replaces confirmation",ASK,S("rm \"other\"",0),AGAIN,CONFIRM,EXIT(1));
    CASE("confirmation is consumed",ASK,CONFIRM,S("rm \"keep\"",1),S("rm \"keep\"",2),EXIT(2));
    printf("13 cases; %u assertion errors\n",errors);
    return errors?1:0;
}
