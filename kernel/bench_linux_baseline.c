// SPDX-License-Identifier: Apache-2.0
// Linux OS baseline micro-benchmarks (hosted, NOT a kernel test):
// raw getpid syscall, vDSO clock, pipe ping-pong IPC/context-switch
// round trip, sched_yield. Median of 9 reps. See
// OS-BENCHMARK-BASELINE.md for method, limits and recorded numbers.
// Build: gcc -O2 -o /tmp/bench_linux kernel/bench_linux_baseline.c
#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <sched.h>
static double now(){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec*1e-9;}
static int cmp(const void*a,const void*b){double x=*(double*)a,y=*(double*)b;return x<y?-1:x>y;}
int main(){
 // syscall: getpid via syscall() (no vDSO cache), 9 reps x 200k
 double s[9]; long acc=0;
 for(int r=0;r<9;r++){double t0=now(); for(int i=0;i<200000;i++) acc+=syscall(SYS_getpid); s[r]=(now()-t0)/200000*1e9;}
 qsort(s,9,8,cmp); printf("linux_syscall_getpid_ns median=%.1f min=%.1f max=%.1f acc=%ld\n",s[4],s[0],s[8],acc);
 // clock_gettime vDSO for reference
 for(int r=0;r<9;r++){double t0=now(); for(int i=0;i<200000;i++){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);acc+=t.tv_nsec;} s[r]=(now()-t0)/200000*1e9;}
 qsort(s,9,8,cmp); printf("linux_clock_gettime_vdso_ns median=%.1f min=%.1f max=%.1f\n",s[4],s[0],s[8]);
 // IPC + context switch: pipe ping-pong 1 byte, 9 reps x 20000 round trips
 for(int r=0;r<9;r++){
  int a[2],b[2]; if(pipe(a)||pipe(b)) return 1;
  pid_t p=fork();
  if(p==0){char c; for(int i=0;i<20000;i++){if(read(a[0],&c,1)!=1)_exit(1); if(write(b[1],&c,1)!=1)_exit(1);} _exit(0);}
  char c='x'; double t0=now();
  for(int i=0;i<20000;i++){if(write(a[1],&c,1)!=1)return 1; if(read(b[0],&c,1)!=1)return 1;}
  s[r]=(now()-t0)/20000*1e9; int st; waitpid(p,&st,0);
  close(a[0]);close(a[1]);close(b[0]);close(b[1]);
 }
 qsort(s,9,8,cmp); printf("linux_pipe_pingpong_roundtrip_ns median=%.0f min=%.0f max=%.0f (2 ctx switches + 4 syscalls per round trip)\n",s[4],s[0],s[8]);
 // scheduler tick granularity: nanosleep(0) yield-ish + getpid? sched_yield
 for(int r=0;r<9;r++){double t0=now(); for(int i=0;i<50000;i++) sched_yield(); s[r]=(now()-t0)/50000*1e9;}
 qsort(s,9,8,cmp); printf("linux_sched_yield_ns median=%.0f min=%.0f max=%.0f\n",s[4],s[0],s[8]);
 return 0;
}
