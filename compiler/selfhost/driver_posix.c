// SPDX-License-Identifier: Apache-2.0
// Generic POSIX services; no compiler grammar or option parsing.
#define _XOPEN_SOURCE 700
#include <errno.h>
#include <fcntl.h>
#include <spawn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

extern char **environ;
extern const uint8_t *nirmal_arg(int32_t, int32_t *);

/* Private selfhost public-name hashes; verified against emitted IR. */
#define nh_begin pub2914340
#define nh_byte pub1110518
#define nh_sibling pub1313965
#define nh_stage pub23607443
#define nh_slot pub1707140
#define nh_run pub7050956
#define nh_readbyte pub27327632
#define nh_publish pub28545236
#define nh_show pub1702787
#define nh_native pub520115
#define nh_publish_dir pub5791977
#define nh_same pub1695080

int32_t nh_native(void) { return 0; }

static char **args;
static size_t argc_, cap, length, capacity;
static const char *slot_names[33] = {"input.ll", "product", "emitter.ll", "emitter-linux.ll", "emitter.o", "emitter-linux.o", "emitter-start.o", "emitter-system.o", "nirmal-emitter", "native-link.ll", "native.ll", "native-link-runtime.o", "native-runtime.o", "native-link.o", "native.o", "nirmal-link", "nirmal-native", "driver.ll", "driver-host.ll", "driver-arguments.ll", "driver-process.ll", "driver-files.ll", "driver.o", "driver-host.o", "driver-arguments.o", "driver-process.o", "driver-files.o", "driver-start.o", "driver-host-system.o", "driver-process-system.o", "driver-file-system.o", "nirmal-self", "rebuilt-emitter.ll"};
static char *directory, *destination, *slots[33];

static void clear_args(void) {
    for (size_t i=0;i<argc_;++i) free(args[i]);
    free(args); args=NULL; argc_=cap=length=capacity=0;
}
static void cleanup(void) {
    clear_args();
    for (int i=0;i<33;++i) {
        if (slots[i]) { unlink(slots[i]); free(slots[i]); slots[i]=NULL; }
    }
    if (directory) { rmdir(directory); free(directory); directory=NULL; }
    free(destination); destination=NULL;
}
static int error(const char *what) { perror(what); return 1; }
static char *join(const char *a,const char *b) {
    size_t x=strlen(a), y=strlen(b);
    if (x>SIZE_MAX-y-2) return NULL;
    char *p=malloc(x+y+2);
    if(p){ memcpy(p,a,x); p[x]='/'; memcpy(p+x+1,b,y+1); }
    return p;
}
int32_t nh_begin(void) {
    if (argc_+2>cap) {
        if(cap>SIZE_MAX/2/sizeof(*args)) return 1;
        size_t n=cap?cap*2:16;
        char **p=realloc(args,n*sizeof(*args));
        if(!p)return 1;
        args=p;cap=n;
    }
    char *p=malloc(32);if(!p)return 1;
    p[0]=0;args[argc_++]=p;args[argc_]=NULL;length=0;capacity=32;
    return 0;
}
int32_t nh_byte(int32_t b) {
    if(!argc_||b<=0||b>255)return 1;
    if(length+2>capacity){
        if(capacity>SIZE_MAX/2)return 1;
        char *p=realloc(args[argc_-1],capacity*2);
        if(!p)return 1;
        args[argc_-1]=p;capacity*=2;
    }
    args[argc_-1][length++]=(char)b;args[argc_-1][length]=0;return 0;
}
static int replace_last(char *p){
    if(!p||!argc_){free(p);return 1;}
    free(args[argc_-1]);args[argc_-1]=p;length=strlen(p);capacity=length+1;return 0;
}
int32_t nh_sibling(void){
    if(!argc_||!length||strchr(args[argc_-1],'/')||!strcmp(args[argc_-1],".")||!strcmp(args[argc_-1],".."))return 1;
    size_t n=256;char *self=NULL;
    for(;;){
        char *p=realloc(self,n);
        if(!p){free(self);return 1;}self=p;
        ssize_t k=readlink("/proc/self/exe",self,n-1);
        if(k<0){free(self);return error("readlink");}
        if((size_t)k<n-1){self[k]=0;break;}
        if(n>SIZE_MAX/2){free(self);return 1;}n*=2;
    }
    char *slash=strrchr(self,'/');
    if(!slash){free(self);return 1;}
    *slash=0;char *p=join(self,args[argc_-1]);free(self);
    return replace_last(p);
}
int32_t nh_stage(int32_t out){
    if(directory)return 1;
    char *parent=NULL;
    if(out>=0){
        int32_t n=0;const uint8_t *raw=nirmal_arg(out,&n);
        if(n<=0||memchr(raw,0,(size_t)n))return 1;
        char *name=malloc((size_t)n+1);if(!name)return 1;
        memcpy(name,raw,(size_t)n);name[n]=0;
        char *slash=strrchr(name,'/');const char *base=slash?slash+1:name;
        if(!*base||!strcmp(base,".")||!strcmp(base,"..")){free(name);return 1;}
        char *part=slash?strndup(name,(size_t)(slash-name)):strdup(".");
        if(part&&!*part){free(part);part=strdup("/");}
        if(part)parent=realpath(part,NULL);
        free(part);
        if(parent)destination=join(parent,base);
        free(name);
        if(!parent||!destination){free(parent);return 1;}
        struct stat st;
        if(lstat(destination,&st)==0){fprintf(stderr,"refusing to overwrite output\n");free(parent);return 1;}
        if(errno!=ENOENT){free(parent);return error("output");}
    }else parent=strdup("/tmp");
    if(!parent)return 1;
    char *pattern=join(parent,".nirmal-self-XXXXXX");free(parent);
    if(!pattern)return 1;
    if(!mkdtemp(pattern)){free(pattern);return error("mkdtemp");}
    directory=pattern;
    for (int i=0;i<33;++i) {
        slots[i]=join(directory,slot_names[i]);
        if(!slots[i]){cleanup();return 1;}
    }
    if(atexit(cleanup)!=0){cleanup();return 1;}
    return 0;
}
int32_t nh_slot(int32_t slot){
    if(slot<0||slot>32||!slots[slot]||nh_begin())return 1;
    return replace_last(strdup(slots[slot]));
}

/* A rejected emitter can leave partial IR. Only relay its final diagnostic. */
static void report_emitter_rejection(const char *path) {
    static const char prefix[] = "; nirmal-diagnostic: ";
    char tail[512];
    ssize_t size = 0;
    int fd = open(path, O_RDONLY | O_NOFOLLOW | O_NONBLOCK);
    if (fd >= 0) {
        struct stat st;
        if (fstat(fd, &st) == 0 && S_ISREG(st.st_mode) && st.st_size > 0) {
            off_t start = st.st_size > (off_t)sizeof(tail)
                ? st.st_size - (off_t)sizeof(tail) : 0;
            do {
                size = pread(fd, tail, (size_t)(st.st_size - start), start);
            } while (size < 0 && errno == EINTR);
        }
        close(fd);
    }
    if (size > 1 && tail[size - 1] == '\n') {
        ssize_t start = size - 1;
        while (start > 0 && tail[start - 1] != '\n') --start;
        size_t length = (size_t)(size - start);
        size_t prefix_length = sizeof(prefix) - 1;
        if (start > 0 && length > prefix_length &&
            memcmp(tail + start, prefix, prefix_length) == 0) {
            fwrite(tail + start + prefix_length, 1, length - prefix_length, stderr);
            return;
        }
    }
    fputs("nirmal-self: emitter rejected the source without a diagnostic\n", stderr);
}

/* Modes: ordinary output, native executable, native object, native link. */
int32_t nh_run(int32_t slot,int32_t output_mode){
    if(!argc_||!args[0][0]||slot< -1||slot>32||
       output_mode<0||output_mode>3||(output_mode!=0&&slot<0))return 1;
    posix_spawn_file_actions_t actions;
    int rc=posix_spawn_file_actions_init(&actions);
    if(rc){errno=rc;error("spawn init");return -1;}
    if(slot>=0){
        if(!slots[slot])rc=EINVAL;
        else rc=posix_spawn_file_actions_addopen(&actions,STDOUT_FILENO,slots[slot],O_WRONLY|O_CREAT|O_EXCL,
                                               (output_mode == 1 || output_mode == 3) ? 0700 : 0600);
    }
    pid_t child=0;
    if(!rc)rc=posix_spawnp(&child,args[0],&actions,NULL,args,environ);
    posix_spawn_file_actions_destroy(&actions);
    clear_args();
    if(rc){errno=rc;error("spawn");return -1;}
    int status;
    while(waitpid(child,&status,0)<0){if(errno==EINTR)continue;return -1;}
    int code = WIFEXITED(status) ? WEXITSTATUS(status) : -1;
    if (slot == 0 && code == 1) report_emitter_rejection(slots[slot]);
    if (slot == 0 && code != 1 && code != 42)
        fprintf(stderr, "nirmal-self: emitter exited unexpectedly (%d)\n", code);
    if (code == 2) {
        if (output_mode == 3)
            fputs("nirmal-self: native linker rejected the objects or could not resolve their symbols\n", stderr);
        else if (output_mode != 0)
            fputs("nirmal-self: native backend does not support this IR\n", stderr);
    }
    return code;
}
int32_t nh_readbyte(int32_t slot,int32_t offset){
    if(slot<0||slot>32||offset<0||!slots[slot])return -1;
    int fd=open(slots[slot],O_RDONLY|O_NOFOLLOW|O_NONBLOCK);
    if(fd<0)return -1;
    struct stat st;unsigned char byte;ssize_t n=-1;
    if(fstat(fd,&st)==0&&S_ISREG(st.st_mode)){
        do { n=pread(fd,&byte,1,offset); } while(n<0&&errno==EINTR);
    }
    close(fd);return n==1?byte:-1;
}
int32_t nh_publish(int32_t slot){
    if(slot<0||slot>32||!slots[slot]||!destination)return 1;
    struct stat st;
    if(lstat(slots[slot],&st)||!S_ISREG(st.st_mode))return 1;
    // Atomic create-only publication, including races.
    if(link(slots[slot],destination))return error("publish");
    return 0;
}
int32_t nh_show(int32_t slot){
    if(slot<0||slot>32||!slots[slot])return 1;
    int fd=open(slots[slot],O_RDONLY|O_NOFOLLOW|O_NONBLOCK);if(fd<0)return 1;
    struct stat st;
    if(fstat(fd,&st)||!S_ISREG(st.st_mode)){close(fd);return 1;}
    char buf[16384];int result=0;
    for(;;){
        ssize_t n=read(fd,buf,sizeof(buf));
        if(n<0&&errno==EINTR)continue;
        if(n<0){result=1;break;}if(!n)break;
        ssize_t off=0;
        while(off<n){
            ssize_t k=write(STDOUT_FILENO,buf+off,(size_t)(n-off));
            if(k<0&&errno==EINTR)continue;
            if(k<=0){result=1;break;}off+=k;
        }
        if(result)break;
    }
    if(close(fd))result=1;
    return result;
}

/* Publish every existing slot file into a new destination
   directory (create-only mkdir + link). Partial directory is
   left for inspection on failure. */
int32_t nh_publish_dir(void){
    if(!destination||!directory)return 1;
    if(mkdir(destination,0700))return error("publish dir");
    int published=0;
    for(int i=0;i<33;++i){
        struct stat st;
        if(lstat(slots[i],&st))continue;
        if(!S_ISREG(st.st_mode))return 1;
        char *target=join(destination,slot_names[i]);
        if(!target)return 1;
        int rc=link(slots[i],target);
        free(target);
        if(rc)return error("publish");
        ++published;
    }
    return published?0:1;
}
/* Byte-identical comparison of two slot files, streamed. */
int32_t nh_same(int32_t first,int32_t second){
    if(first<0||first>32||second<0||second>32)return 1;
    int a=open(slots[first],O_RDONLY|O_NOFOLLOW|O_NONBLOCK);
    if(a<0)return 1;
    int b=open(slots[second],O_RDONLY|O_NOFOLLOW|O_NONBLOCK);
    if(b<0){close(a);return 1;}
    struct stat st;
    int result=0;
    if(fstat(a,&st)||!S_ISREG(st.st_mode))result=1;
    if(fstat(b,&st)||!S_ISREG(st.st_mode))result=1;
    char left[8192],right[8192];
    while(!result){
        ssize_t ga,gb;
        do{ga=read(a,left,sizeof(left));}while(ga<0&&errno==EINTR);
        do{gb=read(b,right,sizeof(right));}while(gb<0&&errno==EINTR);
        if(ga<0||gb<0||ga!=gb||memcmp(left,right,(size_t)ga))result=1;
        else if(!ga)break;
    }
    close(a);close(b);
    return result;
}
