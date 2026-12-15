/* SPDX-License-Identifier: Apache-2.0 */
/* Private single-threaded Linux x86-64 host for the Dreamer experiment. */
#include <stdint.h>
#include <stddef.h>
#include <sys/stat.h>
#include "utf8.h"
#include <emmintrin.h>

#ifndef WINDOW_BYTES
#define WINDOW_BYTES 32768
#endif

enum {
    SYS_READ = 0, SYS_WRITE = 1, SYS_CLOSE = 3, SYS_LSEEK = 8, SYS_MMAP = 9, SYS_MUNMAP = 11,
    SYS_SIGACTION = 13, SYS_MREMAP = 25, SYS_MADVISE = 28, SYS_FCNTL = 72, SYS_OPENAT = 257,
    AT_CWD = -100, EINTR_CODE = 4, SIGPIPE_NUMBER = 13,
    GET_SEALS = 1034, IMMUTABLE_SEALS = 2 | 4 | 8, ADVICE_SEQUENTIAL = 2, ADVICE_DONTNEED = 4,
    RELEASE_WINDOW = WINDOW_BYTES,
    BINARY_LIMIT = 1024 * 1024, TEXT_LIMIT = 256 * 1024 * 1024
};

_Static_assert(RELEASE_WINDOW >= 4096 && (RELEASE_WINDOW & (RELEASE_WINDOW-1)) == 0,
               "release window must be a power of two and page aligned");

static long system_call(long n, long a, long b, long c, long d, long e, long f) {
    register long a4 __asm__("r10") = d;
    register long a5 __asm__("r8") = e;
    register long a6 __asm__("r9") = f;
    __asm__ volatile("syscall" : "+a"(n) :
                     "D"(a), "S"(b), "d"(c), "r"(a4), "r"(a5), "r"(a6) :
                     "rcx", "r11", "memory");
    return n;
}

__attribute__((noinline,minsize))
static long system_call3(long n, long a, long b, long c) {
    __asm__ volatile("syscall" : "+a"(n) : "D"(a), "S"(b), "d"(c)
                     : "rcx", "r11", "memory");
    return n;
}

/* These calls use exactly four arguments. The fifth argument of
   mremap is only used with MREMAP_FIXED, which is absent here. */
__attribute__((noinline,minsize))
static long system_call4(long n, long a, long b, long c, long d) {
    register long a4 __asm__("r10") = d;
    __asm__ volatile("syscall" : "+a"(n) :
                     "D"(a), "S"(b), "d"(c), "r"(a4) :
                     "rcx", "r11", "memory");
    return n;
}

__attribute__((noinline,minsize))
static void close_file(long fd) {
    long result = SYS_CLOSE;
    __asm__ volatile("syscall" : "+a"(result) : "D"(fd) : "rcx","r11","memory");
}

__attribute__((noinline,minsize))
static void unmap_file(const void *address, size_t length) {
    long result = SYS_MUNMAP;
    __asm__ volatile("syscall" : "+a"(result) : "D"(address),"S"(length)
                     : "rcx","r11","memory");
}

void *memcpy(void *dest, const void *source, size_t n) {
    uint8_t *d = dest;
    const uint8_t *s = source;
    __asm__ volatile("rep movsb" : "+D"(d), "+S"(s), "+c"(n) : : "memory");
    return dest;
}

void *memset(void *dest, int byte, size_t n) {
    uint8_t *d = dest;
    __asm__ volatile("rep stosb" : "+D"(d), "+c"(n) : "a"((uint8_t)byte) : "memory");
    return dest;
}

static int32_t argc_;
static char **argv_;
#ifndef OUTPUT_BYTES
#define OUTPUT_BYTES 16384
#endif
#ifndef ORDINARY_OUTPUT_BYTES
#define ORDINARY_OUTPUT_BYTES OUTPUT_BYTES
#endif
_Static_assert(ORDINARY_OUTPUT_BYTES >= 16 && ORDINARY_OUTPUT_BYTES <= OUTPUT_BYTES,
               "ordinary output fits shared storage");
#ifndef STREAM_WINDOW
#define STREAM_WINDOW 16384
#endif
_Static_assert(STREAM_WINDOW >= 8 && STREAM_WINDOW % 8 == 0, "whole records per window");
/* One CLI command owns this storage. Packed streaming writes its
   result window directly, while the remaining commands use buffered output. */
static _Alignas(16) __attribute__((section(".bss.dream_output"))) union {
    uint8_t buffered[OUTPUT_BYTES];
    int32_t stream[STREAM_WINDOW / sizeof(int32_t) + 2];
} storage;
#define output (storage.buffered)
#define stream_window (storage.stream)
static size_t used;
static size_t output_limit;
static int failed;

void nirmal_set_args(int32_t argc, char **argv) {
    argc_ = argc;
    argv_ = argv;
}

int32_t nirmal_argc(void) {
    return argc_;
}

/* Use one validator for both input paths, including their error handling. */
__attribute__((noinline))
__attribute__((minsize))
static int valid_utf8(const uint8_t *bytes, uint32_t size) {
    if (!bytes) return size == 0;
    while (size >= 64) {
        __m128i a = _mm_loadu_si128((const __m128i_u *)(bytes + 0));
        __m128i b = _mm_loadu_si128((const __m128i_u *)(bytes + 16));
        __m128i c = _mm_loadu_si128((const __m128i_u *)(bytes + 32));
        __m128i d = _mm_loadu_si128((const __m128i_u *)(bytes + 48));
        if (_mm_movemask_epi8(_mm_or_si128(_mm_or_si128(a,b),_mm_or_si128(c,d)))) break;
        bytes += 64;
        size -= 64;
    }
    return nirmal_utf8(bytes, size);
}

const uint8_t *nirmal_arg(int32_t index, int32_t *length) {
    *length = 0;
    if (index < 0 || index >= argc_ || !argv_[index]) return (const uint8_t *)"";
    const uint8_t *arg = (const uint8_t *)argv_[index];
    size_t n = 0;
    while (arg[n]) ++n;
    if (n > INT32_MAX || !valid_utf8(arg, (uint32_t)n)) return (const uint8_t *)"";
    *length = (int32_t)n;
    return arg;
}

__attribute__((noinline,minsize))
static long retry_read(long fd, uint8_t *buffer, size_t length) {
    for (;;) {
        long count = system_call3(SYS_READ,fd,(long)buffer,(long)length);
        if (count != -EINTR_CODE) return count;
    }
}

__attribute__((minsize))
static uint8_t *read_open_file(long fd, size_t first, size_t limit, size_t *size, size_t *mapping_size) {
    *size = 0;
    long mapped = system_call(SYS_MMAP, 0, (long)first, 3, 0x22, -1, 0);
    uint8_t *data = mapped < 0 ? NULL : (uint8_t *)mapped;
    size_t capacity = first;
    size_t n = 0;
    if (data) {
        for (;;) {
            if (n == capacity) {
                if (capacity == limit) break;
                long moved = system_call4(SYS_MREMAP,(long)data,(long)capacity,
                                          (long)(capacity * 2),1);
                if (moved < 0) break;
                data = (uint8_t *)moved;
                capacity *= 2;
            }
            long count = retry_read(fd,data+n,capacity-n);
            if (count < 0) break;
            if (count == 0) {
                close_file(fd);
                *size = n;
                *mapping_size = capacity;
                return data;
            }
            n += (size_t)count;
        }
        unmap_file(data,capacity);
    }
    close_file(fd);
    return NULL;
}

/* A private read-only text image. Pages already consumed can be refaulted
   from the immutable image if a fallback needs to revisit them. */
#define SNAPSHOT_MIN (64 * 1024)
#define SNAPSHOT_LIMIT (1024 * 1024)
#ifndef SNAPSHOT_WINDOW
#define SNAPSHOT_WINDOW (16 * 1024)
#endif
#define SNAPSHOT_PAGE 4096
#define SYS_FSTAT 5
#define SYS_SENDFILE 40
#define SYS_MEMFD_CREATE 319

static uint8_t *text_image;
static size_t text_image_size;
static size_t text_dropped;

static int drop_text_pages(uint8_t *image, size_t *dropped, size_t before) {
    size_t end = before & ~(size_t)(SNAPSHOT_PAGE - 1);
    if (end <= *dropped) return 1;
    if (system_call3(SYS_MADVISE,(long)(image + *dropped),(long)(end - *dropped),ADVICE_DONTNEED) != 0) return 0;
    *dropped = end;
    return 1;
}

static int validate_text_image(uint8_t *image, size_t count) {
    size_t start = 0;
    size_t dropped = 0;
    while (start < count) {
        size_t end = start + (count <= 32768 ? SMALL_VALIDATION : SNAPSHOT_WINDOW);
        if (end >= count) end = count;
        if (end < count) {
            /* A scalar may span this cut. Leave it for the next window. */
            for (unsigned back = 0; back < 3 && (image[end] & 0xc0) == 0x80; ++back)
                --end;
        }
        if (!valid_utf8(image + start, (uint32_t)(end - start))) return 0;
        drop_text_pages(image, &dropped, end);
        start = end;
    }
    return 1;
}

int32_t TEXT_RELEASE(int32_t before) {
    if (!text_image) return 0;
    if (before < 0) {
        /* Recovery may revisit pages dropped by the row parser. */
        size_t restart = (size_t)(-(int64_t)before - 1) & ~(size_t)(SNAPSHOT_PAGE - 1);
        if (restart < text_dropped) text_dropped = restart;
    } else if ((size_t)before <= text_image_size) {
        drop_text_pages(text_image, &text_dropped, (size_t)before);
    }
    return 0;
}

__attribute__((noinline,minsize))
static long map_readonly(long file, long length) {
    return system_call(SYS_MMAP,0,length,1,2,file,0);
}

static uint8_t *snapshot_text(long fd, size_t *size, size_t minimum) {
    struct stat info;
    if (system_call3(SYS_FSTAT,fd,(long)&info,0) != 0 ||
        !S_ISREG(info.st_mode) || info.st_size < (long)minimum ||
        info.st_size > SNAPSHOT_LIMIT) return NULL;

    long seal = system_call3(SYS_FCNTL,fd,GET_SEALS,0);
    long image_fd = fd;
    long length = info.st_size;
    if (seal >= 0 && (seal & IMMUTABLE_SEALS) == IMMUTABLE_SEALS) {
        /* The initial stat predates the seal check. Read the immutable length. */
        if (system_call3(SYS_FSTAT,fd,(long)&info,0) != 0 ||
            info.st_size < (long)minimum || info.st_size > SNAPSHOT_LIMIT) return NULL;
        length = info.st_size;
    } else {
        image_fd = system_call3(SYS_MEMFD_CREATE,(long)"dreamer-text",3,0);
        if (image_fd < 0) return NULL;
        length = 0;
        while (length <= SNAPSHOT_LIMIT) {
            /* An explicit offset leaves the source stream ready for fallback. */
            long copied = system_call4(SYS_SENDFILE,image_fd,fd,(long)&length,
                                       SNAPSHOT_LIMIT + 1 - length);
            if (copied == -EINTR_CODE) continue;
            if (copied < 0) goto close_image;
            if (copied == 0) break;
        }
        if (length <= 0 || length > SNAPSHOT_LIMIT ||
            system_call3(SYS_FCNTL,image_fd,1033,IMMUTABLE_SEALS) != 0)
            goto close_image;
    }

    long mapped = map_readonly(image_fd,length);
    if (image_fd != fd) close_file(image_fd);
    if (mapped < 0) return NULL;
    *size = (size_t)length;
    return (uint8_t *)mapped;

close_image:
    close_file(image_fd);
    return NULL;
}

static const uint8_t *read_terminated_text(const uint8_t *path, int last, int32_t *size) {
    *size = 0;
    size_t count, mapping_size;
    long fd = system_call3(SYS_OPENAT,AT_CWD,(long)path,0x80000);
    if (fd < 0) return (const uint8_t *)"";
    /* Only the final file argument can take the small snapshot path.
       A large rule file must leave the snapshot slot for the data file. */
    size_t minimum = SNAPSHOT_MIN;
    if (last) minimum = 8192;
    uint8_t *image = text_image ? NULL : snapshot_text(fd,&count,minimum);
    if (image) {
        close_file(fd);
        system_call3(SYS_MADVISE,(long)image,(long)count,1);
        if (!validate_text_image(image,count)) {
            unmap_file(image,count);
            return (const uint8_t *)"";
        }
        text_image = image;
        text_image_size = count;
        *size = (int32_t)count;
        return image;
    }
    const uint8_t *data = read_open_file(fd,65536,TEXT_LIMIT,&count,&mapping_size);
    if (!data) return (const uint8_t *)"";
    if (!count || !valid_utf8(data,(uint32_t)count)) {
        unmap_file(data,mapping_size);
        return (const uint8_t *)"";
    }
    *size = (int32_t)count;
    return data;
}

const uint8_t *nirmal_read_file(const uint8_t *path, int32_t length, int32_t *size) {
    *size = 0;
    if (!path || length <= 0 || length > 4096) return (const uint8_t *)"";
    char name[4097];
    for (int32_t i=0; i<length; ++i) {
        if (path[i] == 0) return (const uint8_t *)"";
        name[i] = (char)path[i];
    }
    name[length] = 0;
    return read_terminated_text((const uint8_t *)name,
                                argc_ >= 3 && path == (const uint8_t *)argv_[argc_ - 1],size);
}

static int32_t *facts;
static uint8_t *sealed_mapping;

/* The seals protect against mutation and truncation during lazy reads. */
__attribute__((minsize))
static uint8_t *map_sealed_facts(long fd, size_t *count) {
    long seals = system_call3(SYS_FCNTL,fd,GET_SEALS,0);
    if (seals < 0 || (seals & IMMUTABLE_SEALS) != IMMUTABLE_SEALS) return NULL;
    long length = system_call3(SYS_LSEEK,fd,0,2);
    if (length < 0) return NULL;
    if (system_call3(SYS_LSEEK,fd,0,0) != 0) return NULL;
    if (length <= 0 || length > BINARY_LIMIT) return NULL;
    long data = map_readonly(fd,length);
    if (data < 0) return NULL;
    *count = (size_t)length;
    #ifndef SEALED_READ_ADVICE
#define SEALED_READ_ADVICE ADVICE_SEQUENTIAL
#endif
    system_call3(SYS_MADVISE,data,length,SEALED_READ_ADVICE);
    return (uint8_t *)data;
}
static int32_t rows, columns;

/* Store one plus the descriptor so the inactive state is zero. */
static long stream_handle;
enum { FACTS_HEADER_BYTES = 8 };

static int has_facts_header(const uint8_t *data) {
    uint64_t header;
    __builtin_memcpy(&header, data, sizeof(header));
    /* The packed format and this x86-64 host are both little endian. */
    return header == UINT64_C(0x00000201464d5244);
}

static int read_exact(long fd, uint8_t *buffer, size_t length) {
    while (length) {
        long count = retry_read(fd,buffer,length);
        if (count <= 0) return 0;
        buffer += count;
        length -= (size_t)count;
    }
    return 1;
}

__attribute__((minsize))
static int32_t open_stream(long fd) {
    long length = system_call3(SYS_LSEEK,fd,0,2);
    uint8_t header[FACTS_HEADER_BYTES];
    if (length <= 8 || length > BINARY_LIMIT || length % 8 != 0 ||
        system_call3(SYS_LSEEK,fd,0,0) != 0 ||
        !read_exact(fd,header,sizeof(header)) || !has_facts_header(header)) {
        close_file(fd);
        return -1;
    }
    stream_handle = fd + 1;
    return (int32_t)((length-8)/8);
}

int32_t STREAM_NEXT(int32_t remaining) {
    if (!stream_handle || remaining < 0 || remaining >= BINARY_LIMIT / 8) return -1;
    if (remaining == 0) {
        uint8_t extra;
        long result = retry_read(stream_handle - 1,&extra,1);
        close_file(stream_handle - 1);
        stream_handle = 0;
        return result == 0 ? 0 : -1;
    }
    size_t count = (size_t)remaining;
    if (count > STREAM_WINDOW/8) count = STREAM_WINDOW/8;
    if (!read_exact(stream_handle - 1,(uint8_t *)(stream_window + 2),count*8)) return -1;
    facts = stream_window + 2;
    columns = 2;
    rows = (int32_t)count;
    return rows;
}

__attribute__((minsize))
int32_t FACTS_OPEN(int32_t index, int32_t fields) {
    if (fields != 2 && fields != 5 && fields != -2) return -1;
    int32_t length;
    const uint8_t *arg = nirmal_arg(index,&length);
    if (!length || facts || stream_handle) return -1;
    size_t count, mapping_size;
    const long flags = fields == -2 ? 0x80800 : 0x80000; /* O_NONBLOCK for streaming */
    long fd = system_call3(SYS_OPENAT,AT_CWD,(long)arg,flags);
    if (fd < 0) return -1;
    if (fields == -2) return open_stream(fd);
    uint8_t *data = fields == 2 ? map_sealed_facts(fd,&count) : NULL;
    if (data) {
        sealed_mapping = data;
        mapping_size = count;
        close_file(fd);
    } else {
        data = read_open_file(fd,BINARY_LIMIT+1,BINARY_LIMIT+1,&count,&mapping_size);
    }
    size_t skip = fields == 2 ? FACTS_HEADER_BYTES : 0;
    size_t width = (size_t)fields * 4;
    if (!data) return -1;
    if (count <= skip || count > BINARY_LIMIT || (count-skip) % width != 0 ||
        (skip && !has_facts_header(data))) {
        sealed_mapping = NULL;
        unmap_file(data,mapping_size);
        return -1;
    }
    facts = (int32_t *)(data+skip);
    columns=fields;
    rows=(int32_t)((count-skip)/width);
    return rows;
}

int64_t FACTS_VALUE(int32_t row, int32_t column) {
    if (row<0 || row>=rows || column<0 || column>=columns) return INT64_MIN;
    return facts[row*columns+column];
}

__attribute__((always_inline)) int64_t FACTS_PAIR(int32_t row) {
    if (row<0 || row>=rows || columns!=2) return 0;
    int64_t packed;
    __builtin_memcpy(&packed,facts+2*row,sizeof(packed));
    if (sealed_mapping && (row & (RELEASE_WINDOW/8 - 1)) == 0 && row > 0) {
        uint8_t *consumed = sealed_mapping + (size_t)row*8 - RELEASE_WINDOW;
        system_call3(SYS_MADVISE,(long)consumed,RELEASE_WINDOW,ADVICE_DONTNEED);
    }
    return packed;
}

static int32_t write_all(const uint8_t *buffer, size_t length) {
    if (failed) return -1;
    for (size_t offset=0; offset<length;) {
        long n = system_call3(SYS_WRITE,1,(long)(buffer+offset),(long)(length-offset));
        if (n == -EINTR_CODE) continue;
        if (n <= 0) {
            failed=1;
            return -1;
        }
        offset += (size_t)n;
    }
    return 0;
}

int32_t CHUNK_FLUSH(void) {
    if (write_all(output,used)<0) return -1;
    used=0;
    return 0;
}

__attribute__((always_inline))
int32_t STREAM_STORE(int32_t row, int64_t low, int64_t high, int32_t words) {
    if (!stream_handle || row < 0 || words < 1 || words > 2 || row > rows - words)
        return -1;
    int32_t *dst = stream_window + 2 + 2*row;
    __builtin_memcpy(dst, &low, sizeof(low));
    if (words == 2) __builtin_memcpy(dst + 2, &high, sizeof(high));
    return 0;
}

int32_t STREAM_COMMIT(int32_t header) {
    if (!stream_handle || rows <= 0) return -1;
    static const uint8_t result_header[] = {'D','R','M','R',1,2,0,0};
    if (header) {
        __builtin_memcpy(stream_window,result_header,sizeof(result_header));
        return write_all((const uint8_t *)stream_window,sizeof(result_header)+(size_t)rows*8);
    }
    return write_all((const uint8_t *)(stream_window+2),(size_t)rows*8);
}

/* Keep one buffer loop for text, decimal symbols, and packed words. */
__attribute__((noinline))
int32_t nirmal_write(const uint8_t *data, int32_t length) {
    if (failed || length < 0 || (!data && length)) return -1;
    size_t left=(size_t)length;
    while (left) {
        size_t available=output_limit-used;
        size_t part=left<available ? left : available;
        memcpy(output+used,data,part);
        used+=part;
        data+=part;
        left-=part;
        if (used==output_limit && CHUNK_FLUSH()<0) return -1;
    }
    return length;
}

__attribute__((noinline))
int32_t PACK_SYMBOL(int64_t low, int64_t high, int32_t length) {
    uint64_t words[2] = {(uint64_t)low,(uint64_t)high};
    if (failed || length < 1 || length > 16) return -1;
    /* Copy only into unused buffer space. Bytes beyond length are
       overwritten by the next append or excluded from the flush. */
    if (used <= output_limit - sizeof(words)) {
        __builtin_memcpy(output + used, words, sizeof(words));
        used += (size_t)length;
        return length;
    }
    return nirmal_write((const uint8_t *)words,length);
}

__attribute__((always_inline)) int32_t CHUNK_ADD(int64_t low, int64_t high, int32_t length) {
    return PACK_SYMBOL(low,high,length);
}

extern int main(int argc, char **argv);
int dreamer_entry(int argc, char **argv) {
    /* Multi-input modes may emit long streams of results. */
    output_limit = argc == 4 ? OUTPUT_BYTES : ORDINARY_OUTPUT_BYTES;
    /* Kernel sigaction layout on Linux x86-64. SIG_IGN is handler 1. */
    const unsigned long action[4] = {1,0,0,0};
    if (system_call4(SYS_SIGACTION,SIGPIPE_NUMBER,(long)action,0,8)<0) return 74;
    const int result=main(argc,argv);
    if (CHUNK_FLUSH() < 0) return 74;
    return result;
}
typedef struct { const uint8_t *text; int32_t size; } dream_text_result;

dream_text_result pub20818054(int32_t index) {
    int32_t length, size = 0;
    const uint8_t *path = nirmal_arg(index,&length);
    if (length <= 0 || length > 4096)
        return (dream_text_result){(const uint8_t *)"", 0};
    const uint8_t *text = read_terminated_text(path,argc_ >= 3 && index == argc_ - 1,&size);
    return (dream_text_result){text, size};
}
