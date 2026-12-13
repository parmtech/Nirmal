// SPDX-License-Identifier: Apache-2.0
// Tests the real hosted C adapter, not a model. No user files are accessed.
#define _POSIX_C_SOURCE 200809L
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

int32_t nirmal_write(const uint8_t *, int32_t);
const uint8_t *nirmal_read(int32_t *);
int32_t nirmal_append_file(const uint8_t *, int32_t, const uint8_t *, int32_t);

enum { THREADS=8, WRITES=2048, RECORD=64, READS=64, INPUT_RECORD=11 };
static pthread_barrier_t start;
static const uint8_t *views[THREADS][READS];
static int32_t lengths[THREADS][READS];
struct worker { unsigned id; int failed; };
static int wait_start(void) {
    int rc=pthread_barrier_wait(&start);
    return rc==0 || rc==PTHREAD_BARRIER_SERIAL_THREAD;
}
static void *writer(void *arg) {
    struct worker *w=arg;
    uint8_t record[RECORD];
    memset(record, 'A'+w->id, sizeof record);
    record[RECORD-1]='\n';
    if (!wait_start()) { w->failed=1; return NULL; }
    for (unsigned i=0;i<WRITES;++i)
        if (nirmal_write(record, RECORD)!=RECORD) { w->failed=1; break; }
    return NULL;
}
static void *reader(void *arg) {
    struct worker *w=arg;
    if (!wait_start()) { w->failed=1; return NULL; }
    for (unsigned i=0;i<READS;++i)
        views[w->id][i]=nirmal_read(&lengths[w->id][i]);
    return NULL;
}
static int parallel(void *(*fn)(void *)) {
    pthread_t ids[THREADS];
    struct worker workers[THREADS];
    if (pthread_barrier_init(&start,NULL,THREADS)) return 1;
    for (unsigned i=0;i<THREADS;++i) {
        workers[i]=(struct worker){i,0};
        if (pthread_create(&ids[i],NULL,fn,&workers[i])) {
            fputs("thread creation failed\n",stderr); exit(2);
        }
    }
    int failed=0;
    for (unsigned i=0;i<THREADS;++i) {
        if (pthread_join(ids[i],NULL)) exit(2);
        failed |= workers[i].failed;
    }
    pthread_barrier_destroy(&start);
    return failed;
}
static int read_test(void) {
    if (parallel(reader)) return 1;
    unsigned seen[THREADS*READS]={0};
    for (unsigned t=0;t<THREADS;++t) for(unsigned i=0;i<READS;++i) {
        const uint8_t *p=views[t][i];
        if (!p || lengths[t][i]!=INPUT_RECORD || memcmp(p,"record-",7)) return 2;
        unsigned id=0;
        for (unsigned j=7;j<INPUT_RECORD;++j) {
            if (p[j]<'0'||p[j]>'9') return 3;
            id=id*10+p[j]-'0';
        }
        if (id>=THREADS*READS || seen[id]++) return 4;
    }
    return 0;
}
static int32_t append(const char *path, const char *data) {
    return nirmal_append_file((const uint8_t *)path,(int32_t)strlen(path),
        (const uint8_t *)data,(int32_t)strlen(data));
}
static int append_test(void) {
    if (mkfifo("fifo",0600)) return 1;
    if (append("fifo","x")!=-1) return 2;
    struct stat st;
    if (lstat("fifo",&st)||!S_ISFIFO(st.st_mode)) return 3;
    if (append("regular","ab")!=2||append("regular","cd")!=2) return 4;
    if (symlink("regular","link")||append("link","x")!=-1) return 5;
    if (append(".","x")!=-1) return 6;
    FILE *f=fopen("regular","rb");
    if (!f) return 7;
    char buf[5]={0};
    size_t n=fread(buf,1,sizeof buf,f);
    int err=fclose(f);
    return n==4&&!err&&!memcmp(buf,"abcd",4)?0:8;
}
int main(int argc,char **argv) {
    if (argc!=2) return 2;
    if (!strcmp(argv[1],"write")) return parallel(writer);
    if (!strcmp(argv[1],"read")) return read_test();
    if (!strcmp(argv[1],"append")) return append_test();
    return 2;
}
