// SPDX-License-Identifier: Apache-2.0
// Linked only into hosted Linux builds that use the text I/O services.
#ifndef _GNU_SOURCE
#define _GNU_SOURCE 1
#endif
#ifndef _POSIX_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif
#include "utf8.h"
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum { MAX_LINE = 4096, TEXT_CAPACITY = 64 * 1024 };
static uint8_t storage[TEXT_CAPACITY];
static uint32_t used;

// Buffered stdout (E68): the self-hosted emitter makes ~350k
// tiny ਲਿਖੋ calls per self-emit; one write(2) plus two
// signal(2) calls each dominated stage1 compile time
// (strace: 349325 write + 698650 rt_sigaction). Buffer 64 KiB,
// flush when full, before line input (prompt ordering), and
// at normal exit via atexit. SIGPIPE is ignored once: a
// closed pipe still yields a write error, at flush time.
// Like C stdio, a trapping program may lose buffered output.
enum { WRITE_CAPACITY = 64 * 1024 };
static uint8_t write_buffer[WRITE_CAPACITY];
static uint32_t write_used;
static int write_ready;
#ifdef NIRMAL_EMITTER_SINK
static int discard_output;
static const char begin_validation[] = "; nirmal: validation-only begin\n";
static const char end_validation[] = "; nirmal: validation-only end\n";
#endif

// Caller holds stdout's POSIX stdio lock. Do not call this directly
// without the lock, including during exit.
static int flush_write_unlocked(void) {
    uint32_t done = 0;
    while (done < write_used) {
        ssize_t n = write(STDOUT_FILENO, write_buffer + done,
                          (size_t)(write_used - done));
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) break;
        done += (uint32_t)n;
    }
    int ok = done == write_used;
    write_used = 0;
    return ok;
}

static int flush_write(void) {
    flockfile(stdout);
    int ok = flush_write_unlocked();
    funlockfile(stdout);
    return ok;
}

// A buffered-output failure must not leave a successful compiler exit code.
static void flush_write_at_exit(void) {
    if (!flush_write()) _Exit(74);
}

int32_t nirmal_write(const uint8_t *data, int32_t len) {
    if (len < 0 || (!data && len)) return -1;
    if (!len) return 0;
    // Serialize the custom buffer and one-time signal/exit registration.
    // flockfile is provided by the existing hosted libc; no new link
    // dependency is needed for otherwise single-threaded applications.
    flockfile(stdout);
#ifdef NIRMAL_EMITTER_SINK
    if ((size_t)len == sizeof(begin_validation)-1 &&
        memcmp(data, begin_validation, sizeof(begin_validation)-1) == 0) {
        discard_output = 1;
        funlockfile(stdout);
        return len;
    }
    if (discard_output) {
        if ((size_t)len == sizeof(end_validation)-1 &&
            memcmp(data, end_validation, sizeof(end_validation)-1) == 0) {
            discard_output = 0;
        }
        funlockfile(stdout);
        return len;
    }
#endif
    if (!write_ready) {
        if (signal(SIGPIPE, SIG_IGN) == SIG_ERR ||
            atexit(flush_write_at_exit) != 0) {
            funlockfile(stdout);
            return -1;
        }
        write_ready = 1;
    }
    int32_t done = 0;
    while (done < len) {
        uint32_t room = WRITE_CAPACITY - write_used;
        uint32_t chunk = (uint32_t)(len - done);
        if (chunk > room) chunk = room;
        memcpy(write_buffer + write_used, data + done, chunk);
        write_used += chunk;
        done += (int32_t)chunk;
        if (write_used == WRITE_CAPACITY && !flush_write_unlocked()) {
            funlockfile(stdout);
            return -1;
        }
    }
    funlockfile(stdout);
    return len;
}

static _Noreturn void input_error(const char *reason) {
    fprintf(stderr, "ਪੜ੍ਹੋ: %s\n", reason);
    exit(65);
}

static _Noreturn void locked_input_error(const char *reason) {
    funlockfile(stdin);
    input_error(reason);
}

const uint8_t *nirmal_read(int32_t *byte_len) {
    // One extra byte permits exactly MAX_LINE data bytes followed by CRLF.
    uint8_t line[MAX_LINE + 1];
    uint32_t n = 0;
    if (!byte_len) input_error("invalid length pointer");
    (void)flush_write();
    // A whole logical line and its arena allocation are one operation.
    // This prevents interleaved fgetc calls and overlapping text views.
    // Never hold both stdin and stdout locks simultaneously.
    flockfile(stdin);
    for (;;) {
        int c = fgetc(stdin);
        if (c == EOF) {
            if (ferror(stdin)) {
                if (errno != EINTR) locked_input_error("input error");
                clearerr(stdin);
                continue;
            }
            if (!n) locked_input_error("end of input");
            break;
        }
        if (c == '\n') {
            if (n && line[n - 1] == '\r') --n;
            break;
        }
        if (n >= MAX_LINE && (n > MAX_LINE || c != '\r'))
            locked_input_error("line exceeds 4096 bytes");
        line[n++] = (uint8_t)c;
    }
    if (n > MAX_LINE) locked_input_error("line exceeds 4096 bytes");
    if (!nirmal_utf8(line, n)) locked_input_error("invalid UTF-8");
    if (n > TEXT_CAPACITY - used) locked_input_error("text storage exhausted");
    *byte_len = (int32_t)n;
    if (!n) {
        funlockfile(stdin);
        return (const uint8_t *)"";
    }
    // Values are immutable views. The arena never moves or reuses bytes.
    uint8_t *result = storage + used;
    memcpy(result, line, n);
    used += n;
    funlockfile(stdin);
    return result;
}

// Hosted argv for the self-hosting driver (ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ).
// The strong definition replaces the weak no-op in the main wrapper.
static int32_t arg_count;
static char **arg_values;

void nirmal_set_args(int32_t argc, char **argv) {
    arg_count = argc > 0 ? argc : 0;
    arg_values = argv;
}

int32_t nirmal_argc(void) { return arg_count; }

// Out of range or invalid UTF-8 yields empty text, never garbage.
// E165: argv bytes are returned as a direct view, not copied
// into the 64 KiB line arena. argv storage is immutable and
// program-lifetime, so the view is as stable as the arena;
// copying made the emitter reject ~784 input files when the
// arena filled with repeated path copies (stage0 has no cap).
const uint8_t *nirmal_arg(int32_t index, int32_t *byte_len) {
    *byte_len = 0;
    if (index < 0 || index >= arg_count || !arg_values[index])
        return (const uint8_t *)"";
    size_t n = strlen(arg_values[index]);
    if (n > INT32_MAX ||
        !nirmal_utf8((const uint8_t *)arg_values[index], (uint32_t)n))
        return (const uint8_t *)"";
    if (!n) return (const uint8_t *)"";
    *byte_len = (int32_t)n;
    return (const uint8_t *)arg_values[index];
}

// Whole-file read for the self-hosting driver (ਫਾਈਲਪੜ੍ਹੋ).
// Missing file, invalid UTF-8, embedded NUL in path, or a file
// above the hardware-bound cap yields empty text, never garbage.
// Bytes are malloc'd and never freed: text views are immutable
// and program-lifetime, like the arena above.
const uint8_t *nirmal_read_file(const uint8_t *path, int32_t path_len,
                                int32_t *byte_len) {
    *byte_len = 0;
    if (!path || path_len <= 0 || path_len > 4096) return (const uint8_t *)"";
    char name[4097];
    memcpy(name, path, (size_t)path_len);
    name[path_len] = '\0';
    if (strlen(name) != (size_t)path_len) return (const uint8_t *)"";
    FILE *f = fopen(name, "rb");
    if (!f) return (const uint8_t *)"";
    size_t cap = 64 * 1024, n = 0;
    uint8_t *buf = malloc(cap);
    if (!buf) { fclose(f); return (const uint8_t *)""; }
    for (;;) {
        if (n == cap) {
            if (cap >= (size_t)256 * 1024 * 1024) {
                free(buf); fclose(f); return (const uint8_t *)"";
            }
            cap *= 2;
            uint8_t *grown = realloc(buf, cap);
            if (!grown) { free(buf); fclose(f); return (const uint8_t *)""; }
            buf = grown;
        }
        size_t got = fread(buf + n, 1, cap - n, f);
        n += got;
        if (got == 0) break;
    }
    int bad = ferror(f);
    fclose(f);
    if (bad || n > (size_t)INT32_MAX || !nirmal_utf8(buf, (uint32_t)n)) {
        free(buf);
        return (const uint8_t *)"";
    }
    if (!n) { free(buf); return (const uint8_t *)""; }
    *byte_len = (int32_t)n;
    return buf;
}

// Atomic whole-file write (ਫਾਈਲਲਿਖੋ, C14). Bytes go to a fresh
// temp file in the same directory, are fsync'd, then rename(2)
// replaces the destination in one step and the directory is
// fsync'd, so a crash or failure never leaves a truncated old
// file: readers see the whole old file or the whole new one.
// Returns bytes written, or -1 on any failure (bad path,
// embedded NUL, non-regular existing destination such as a
// directory or symlink, I/O error). An existing regular file's
// permission bits are preserved; a new file is 0644. Ownership,
// ACLs, xattrs and hard links are not preserved across rename.
#include <fcntl.h>
#include <sys/stat.h>

int32_t nirmal_write_file(const uint8_t *path, int32_t path_len,
                          const uint8_t *data, int32_t len) {
    if (!path || path_len <= 0 || path_len > 4096 || len < 0 ||
        (!data && len))
        return -1;
    char name[4097];
    memcpy(name, path, (size_t)path_len);
    name[path_len] = '\0';
    if (strlen(name) != (size_t)path_len) return -1;
    mode_t mode = 0644;
    struct stat st;
    if (lstat(name, &st) == 0) {
        if (!S_ISREG(st.st_mode)) return -1;
        mode = st.st_mode & 0777;
    } else if (errno != ENOENT) {
        return -1;
    }
    static const char suffix[] = ".nirmal-XXXXXX";
    char *tmp = malloc((size_t)path_len + sizeof(suffix));
    if (!tmp) return -1;
    memcpy(tmp, name, (size_t)path_len);
    memcpy(tmp + path_len, suffix, sizeof(suffix));
    int fd = mkstemp(tmp);
    if (fd < 0) { free(tmp); return -1; }
    int bad = fchmod(fd, mode) != 0;
    int32_t done = 0;
    while (!bad && done < len) {
        ssize_t n = write(fd, data + done, (size_t)(len - done));
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) { bad = 1; break; }
        done += (int32_t)n;
    }
    if (!bad && fsync(fd) != 0) bad = 1;
    if (close(fd) != 0) bad = 1;
    if (!bad && rename(tmp, name) != 0) bad = 1;
    if (bad) { unlink(tmp); free(tmp); return -1; }
    free(tmp);
    // Make the rename itself durable.
    char *slash = strrchr(name, '/');
    const char *dir = ".";
    if (slash == name) dir = "/";
    else if (slash) { *slash = '\0'; dir = name; }
    int dfd = open(dir, O_RDONLY | O_DIRECTORY);
    if (dfd < 0) return -1;
    bad = fsync(dfd) != 0;
    if (close(dfd) != 0) bad = 1;
    return bad ? -1 : len;
}

// File append (ਫਾਈਲਜੋੜੋ, E109). O_APPEND|O_CREAT|O_NOFOLLOW|O_NONBLOCK:
// creates a 0644 file when missing, appends at the current
// end otherwise, rejects symlink/directory/non-regular
// destinations. Returns bytes appended, or -1 on any
// failure (bad path, embedded NUL, I/O error). NOT atomic:
// a failure mid-write may leave a partial append; callers
// needing all-or-nothing use ਫਾਈਲਲਿਖੋ. fsync before close
// makes a successful append durable.
int32_t nirmal_append_file(const uint8_t *path, int32_t path_len,
                           const uint8_t *data, int32_t len) {
    if (!path || path_len <= 0 || path_len > 4096 || len < 0 ||
        (!data && len))
        return -1;
    char name[4097];
    memcpy(name, path, (size_t)path_len);
    name[path_len] = '\0';
    if (strlen(name) != (size_t)path_len) return -1;
    // A FIFO must be rejected, not wait indefinitely for a reader before
    // fstat. O_NONBLOCK has no effect on regular-file writes.
    int fd = open(name, O_WRONLY | O_CREAT | O_APPEND | O_NOFOLLOW | O_NONBLOCK, 0644);
    if (fd < 0) return -1;
    struct stat st;
    int bad = fstat(fd, &st) != 0 || !S_ISREG(st.st_mode);
    int32_t done = 0;
    while (!bad && done < len) {
        ssize_t n = write(fd, data + done, (size_t)(len - done));
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) { bad = 1; break; }
        done += (int32_t)n;
    }
    if (!bad && fsync(fd) != 0) bad = 1;
    if (close(fd) != 0) bad = 1;
    return bad ? -1 : len;
}

// Hosted hooks (Phase 5): env/time/random/process.
// Fail-closed explicit results, never garbage: env ""/0 on
// missing or invalid name, time -1 on clock failure, sleep
// and random and process -1 on failure (-2 signalled).
#include <time.h>
#include <sys/random.h>
#include <sys/types.h>
#include <sys/wait.h>

static int env_name_ok(const uint8_t *name, int32_t len, char *buf) {
    if (!name || len <= 0 || len > 1024) return 0;
    memcpy(buf, name, (size_t)len);
    buf[len] = '\0';
    if (strlen(buf) != (size_t)len || strchr(buf, '=')) return 0;
    return 1;
}

const uint8_t *nirmal_env(const uint8_t *name, int32_t name_len,
                          int32_t *byte_len) {
    *byte_len = 0;
    char key[1025];
    if (!env_name_ok(name, name_len, key)) return (const uint8_t *)"";
    const char *value = getenv(key);
    if (!value) return (const uint8_t *)"";
    size_t n = strlen(value);
    if (!n) return (const uint8_t *)"";
    if (n > INT32_MAX || !nirmal_utf8((const uint8_t *)value, (uint32_t)n))
        return (const uint8_t *)"";
    // Copy: environ may be mutated by later setenv in C code;
    // text views are immutable and program-lifetime.
    uint8_t *copy = malloc(n);
    if (!copy) return (const uint8_t *)"";
    memcpy(copy, value, n);
    *byte_len = (int32_t)n;
    return copy;
}

int32_t nirmal_env_has(const uint8_t *name, int32_t name_len) {
    char key[1025];
    if (!env_name_ok(name, name_len, key)) return 0;
    return getenv(key) ? 1 : 0;
}

int64_t nirmal_time_unix(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_REALTIME, &ts) != 0) return -1;
    return (int64_t)ts.tv_sec;
}

int64_t nirmal_time_mono_ns(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC, &ts) != 0) return -1;
    __int128 ns = (__int128)ts.tv_sec * 1000000000 + ts.tv_nsec;
    if (ns > INT64_MAX) return -1;
    return (int64_t)ns;
}

// 0 on success, -1 on invalid range (0..3600000 ms) or
// failure. EINTR resumes with the remaining interval.
int32_t nirmal_sleep_ms(int32_t ms) {
    if (ms < 0 || ms > 3600000) return -1;
    struct timespec req;
    req.tv_sec = ms / 1000;
    req.tv_nsec = (long)(ms % 1000) * 1000000L;
    while (nanosleep(&req, &req) != 0) {
        if (errno != EINTR) return -1;
    }
    return 0;
}

// Kernel CSPRNG byte 0..255, or -1. No fallback to rand():
// a weak substitute would be a silent security downgrade.
int32_t nirmal_random_byte(void) {
    uint8_t byte;
    ssize_t got;
    do {
        got = getrandom(&byte, 1, 0);
    } while (got < 0 && errno == EINTR);
    if (got != 1) return -1;
    return byte;
}

int32_t nirmal_pid(void) { return (int32_t)getpid(); }

// Run path with at most one argument (empty arg = none).
// No shell and no PATH search: path is execve'd as given,
// so callers pass an explicit path. Returns the exit code
// 0..255, -1 when the child could not be spawned/exec'd
// (reported over a CLOEXEC pipe, never confused with a
// real exit 127), or -2 when killed by a signal. The
// child inherits stdio and the environment.
int32_t nirmal_process_run(const uint8_t *path, int32_t path_len,
                           const uint8_t *arg, int32_t arg_len) {
    if (!path || path_len <= 0 || path_len > 4096 || arg_len < 0 ||
        arg_len > 4096 || (!arg && arg_len))
        return -1;
    char name[4097], argument[4097];
    memcpy(name, path, (size_t)path_len);
    name[path_len] = '\0';
    if (strlen(name) != (size_t)path_len) return -1;
    memcpy(argument, arg, (size_t)arg_len);
    argument[arg_len] = '\0';
    if (strlen(argument) != (size_t)arg_len) return -1;
    (void)flush_write();
    int pipefd[2];
    if (pipe2(pipefd, O_CLOEXEC) != 0) return -1;
    pid_t pid = fork();
    if (pid < 0) {
        close(pipefd[0]);
        close(pipefd[1]);
        return -1;
    }
    if (pid == 0) {
        close(pipefd[0]);
        char *argv[3];
        argv[0] = name;
        argv[1] = arg_len ? argument : NULL;
        argv[2] = NULL;
        execve(name, argv, environ);
        int saved = errno;
        ssize_t ignored = write(pipefd[1], &saved, sizeof(saved));
        (void)ignored;
        _Exit(127);
    }
    close(pipefd[1]);
    int child_errno = 0;
    size_t read_done = 0;
    while (read_done < sizeof(child_errno)) {
        ssize_t n = read(pipefd[0], (char *)&child_errno + read_done,
                         sizeof(child_errno) - read_done);
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) break;
        read_done += (size_t)n;
    }
    close(pipefd[0]);
    int status;
    pid_t waited;
    do {
        waited = waitpid(pid, &status, 0);
    } while (waited < 0 && errno == EINTR);
    if (waited != pid) return -1;
    if (read_done == sizeof(child_errno)) return -1;
    if (WIFEXITED(status)) return WEXITSTATUS(status);
    if (WIFSIGNALED(status)) return -2;
    return -1;
}
