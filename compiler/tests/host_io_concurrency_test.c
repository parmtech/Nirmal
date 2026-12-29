// SPDX-License-Identifier: Apache-2.0
// Tests the real hosted C adapter, not a model. No user files are accessed.
#define _POSIX_C_SOURCE 200809L
#include <fcntl.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

int32_t nirmal_write(const uint8_t *, int32_t);
const uint8_t *nirmal_read(int32_t *);
int32_t nirmal_append_file(const uint8_t *, int32_t, const uint8_t *, int32_t);
int32_t nirmal_net_listen(int32_t);
int32_t nirmal_net_port(int32_t);
int32_t nirmal_net_accept(int32_t, int32_t);
int32_t nirmal_net_connect(int32_t, int32_t);
int32_t nirmal_net_send(int32_t, const uint8_t *, int32_t, int32_t);
int32_t nirmal_net_recv(int32_t, int32_t, int32_t);
int32_t nirmal_net_byte(int32_t);
int32_t nirmal_net_close(int32_t);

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
struct receiver { unsigned id; int32_t conn; int failed; };
static void *net_reader(void *arg) {
    struct receiver *r=arg;
    // Read in order, then check both views before either thread clears its view.
    if (r->id==0 && nirmal_net_recv(r->conn,1,500)!=1) r->failed=1;
    if (!wait_start()) exit(2);
    if (r->id==1 && nirmal_net_recv(r->conn,1,500)!=1) r->failed=1;
    if (!wait_start()) exit(2);
    if (nirmal_net_byte(0)!='A'+(int32_t)r->id || nirmal_net_byte(1)!=-1)
        r->failed=1;
    if (!wait_start()) exit(2);
    if (r->id==1 && (nirmal_net_recv(r->conn,1,0)!=-1 || nirmal_net_byte(0)!=-1))
        r->failed=1;
    if (!wait_start()) exit(2);
    if (r->id==0 && nirmal_net_byte(0)!='A') r->failed=1;
    return NULL;
}
static int net_receive_test(void) {
    int32_t listener=nirmal_net_listen(0), port=nirmal_net_port(listener);
    if (listener<0 || port<1) return 1;
    struct receiver workers[2];
    int32_t peers[2];
    pthread_t ids[2];
    for (unsigned i=0;i<2;++i) {
        peers[i]=nirmal_net_connect(port,500);
        workers[i]=(struct receiver){i,nirmal_net_accept(listener,500),0};
        uint8_t marker=(uint8_t)('A'+i);
        if (peers[i]<0 || workers[i].conn<0 ||
            nirmal_net_send(peers[i],&marker,1,500)!=1) return 2;
    }
    if (pthread_barrier_init(&start,NULL,2)) return 3;
    for (unsigned i=0;i<2;++i)
        if (pthread_create(&ids[i],NULL,net_reader,&workers[i])) exit(2);
    for (unsigned i=0;i<2;++i)
        if (pthread_join(ids[i],NULL)) exit(2);
    pthread_barrier_destroy(&start);
    int failed=workers[0].failed || workers[1].failed || nirmal_net_byte(0)!=-1;
    for (unsigned i=0;i<2;++i) {
        if (nirmal_net_close(workers[i].conn)!=0) failed=1;
        if (nirmal_net_close(peers[i])!=0) failed=1;
    }
    if (nirmal_net_close(listener)!=0) failed=1;
    if (failed) fputs("receive views must belong to their calling threads\n",stderr);
    return failed;
}
struct accepter { int32_t listener, conn; };
static void *net_accepter(void *arg) {
    struct accepter *a=arg;
    if (!wait_start()) exit(2);
    a->conn=nirmal_net_accept(a->listener,150);
    return NULL;
}
static int64_t monotonic_ms(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC,&ts)) return -1;
    return (int64_t)ts.tv_sec*1000+ts.tv_nsec/1000000;
}
static int net_accept_test(void) {
    int32_t listener=nirmal_net_listen(0), port=nirmal_net_port(listener);
    int flags=fcntl(listener,F_GETFL);
    if (port<1 || flags<0 || !(flags&O_NONBLOCK)) return 1;

    int64_t before=monotonic_ms();
    if (before<0 || nirmal_net_accept(listener,0)!=-1 ||
        nirmal_net_accept(listener,40)!=-1) return 2;
    int64_t elapsed=monotonic_ms()-before;
    if (elapsed<20 || elapsed>1500) return 3;

    // Bounded poll-once when a client is already waiting; do not use a
    // blocking foreign listener even though it is loopback.
    int32_t peer=nirmal_net_connect(port,500);
    if (peer<0 || fcntl(listener,F_SETFL,flags&~O_NONBLOCK) ||
        nirmal_net_accept(listener,0)!=-1 ||
        fcntl(listener,F_SETFL,flags)) return 4;
    int32_t conn=nirmal_net_accept(listener,0);
    if (conn<0 || nirmal_net_close(conn) || nirmal_net_close(peer)) return 5;

    peer=nirmal_net_connect(port,500);
    if (peer<0 || pthread_barrier_init(&start,NULL,2)) return 6;
    pthread_t ids[2];
    struct accepter workers[2]={{listener,-1},{listener,-1}};
    for (unsigned i=0;i<2;++i)
        if (pthread_create(&ids[i],NULL,net_accepter,&workers[i])) exit(2);
    for (unsigned i=0;i<2;++i)
        if (pthread_join(ids[i],NULL)) exit(2);
    pthread_barrier_destroy(&start);
    int successes=0;
    for (unsigned i=0;i<2;++i)
        if (workers[i].conn>=0) {
            ++successes;
            if (nirmal_net_close(workers[i].conn)) return 7;
        }
    if (successes!=1 || nirmal_net_close(peer) || nirmal_net_close(listener)) return 8;
    return 0;
}
int main(int argc,char **argv) {
    if (argc!=2) return 2;
    if (!strcmp(argv[1],"write")) return parallel(writer);
    if (!strcmp(argv[1],"read")) return read_test();
    if (!strcmp(argv[1],"append")) return append_test();
    if (!strcmp(argv[1],"net-receive")) return net_receive_test();
    if (!strcmp(argv[1],"net-accept")) return net_accept_test();
    return 2;
}
