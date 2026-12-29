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

// Run path with bounded explicit argv entries. No shell
// and no PATH search: path is execve'd as given, so
// callers pass an explicit path, and each argument is one
// argv entry exactly as given (spaces/metacharacters are
// data, never split or interpreted). Returns the exit
// code 0..255, -1 when the child could not be
// spawned/exec'd (reported over a CLOEXEC pipe, never
// confused with a real exit 127) or when any input is
// invalid, or -2 when killed by a signal. The child
// inherits stdio and the environment.
//
// Validation, all before fork (fail closed, no spawn):
// path must be 1..4096 bytes, each argument 0..4096
// bytes, no embedded NUL in path or any argument (a text
// view can carry one even though literals cannot), and
// no null pointer with a non-zero length. Trailing empty
// arguments are absent; an empty argument before a
// non-empty one is a gap and is rejected (-1) rather
// than silently shifting later arguments, so an empty
// argv entry cannot be passed in this subset.
static int32_t process_run_slots(const uint8_t *path, int32_t path_len,
                                 const uint8_t *const *args,
                                 const int32_t *arg_lens, int slots) {
    if (!path || path_len <= 0 || path_len > 4096 || slots < 0 ||
        slots > 4)
        return -1;
    int argc = 0;
    int seen_empty = 0;
    for (int i = 0; i < slots; i++) {
        if (arg_lens[i] < 0 || arg_lens[i] > 4096 ||
            (!args[i] && arg_lens[i]))
            return -1;
        if (arg_lens[i] == 0) {
            seen_empty = 1;
        } else {
            if (seen_empty) return -1;
            argc = i + 1;
        }
    }
    char name[4097];
    char arguments[4][4097];
    memcpy(name, path, (size_t)path_len);
    name[path_len] = '\0';
    if (strlen(name) != (size_t)path_len) return -1;
    for (int i = 0; i < argc; i++) {
        memcpy(arguments[i], args[i], (size_t)arg_lens[i]);
        arguments[i][arg_lens[i]] = '\0';
        if (strlen(arguments[i]) != (size_t)arg_lens[i]) return -1;
    }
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
        char *argv[6];
        argv[0] = name;
        for (int i = 0; i < argc; i++) argv[i + 1] = arguments[i];
        argv[argc + 1] = NULL;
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

// ਹੁਕਮਚਲਾਓ(path, arg): at most one argument, empty = none.
int32_t nirmal_process_run(const uint8_t *path, int32_t path_len,
                           const uint8_t *arg, int32_t arg_len) {
    const uint8_t *args[1] = {arg};
    const int32_t lens[1] = {arg_len};
    return process_run_slots(path, path_len, args, lens, 1);
}

// ਹੁਕਮਚਲਾਓ੪(path, arg1, arg2, arg3, arg4) (v0.12-15,
// spelling PROPOSED): up to four arguments, trailing
// empty = absent, empty-before-non-empty = -1 no spawn.
int32_t nirmal_process_run4(const uint8_t *path, int32_t path_len,
                            const uint8_t *arg1, int32_t arg1_len,
                            const uint8_t *arg2, int32_t arg2_len,
                            const uint8_t *arg3, int32_t arg3_len,
                            const uint8_t *arg4, int32_t arg4_len) {
    const uint8_t *args[4] = {arg1, arg2, arg3, arg4};
    const int32_t lens[4] = {arg1_len, arg2_len, arg3_len, arg4_len};
    return process_run_slots(path, path_len, args, lens, 4);
}

// Networking loopback hooks (v0.12-13, spellings PROPOSED):
// TCP on 127.0.0.1 only. There is deliberately no address
// parameter, no DNS, no TLS, no UDP and no IPv6 in this
// slice, so nothing here can reach a non-loopback peer.
// Fail-closed explicit results: invalid fd/port/length/
// timeout, timeout expiry and every socket error are -1
// (errno is not exposed); receive EOF is 0. A descriptor is
// accepted only when it is a SOCK_STREAM socket whose local
// address is 127.0.0.1, so ਜਾਲਬੰਦਕਰੋ cannot close stdio or
// an unrelated inherited descriptor. Timeouts are bounded
// 0..3600000 ms like ਸੌਂਵੋ; 0 polls once. Send/recv payloads
// are bounded to 65536 bytes per call.
#include <arpa/inet.h>
#include <netinet/in.h>
#include <poll.h>
#include <sys/socket.h>

enum { NET_MAX_PAYLOAD = 64 * 1024, NET_MAX_TIMEOUT_MS = 3600000 };
// Per-thread receive buffer: ਜਾਲਬਾਈਟ reads that thread's
// latest receive, regardless of socket. Failed/EOF receives
// clear only that thread's view.
static _Thread_local uint8_t net_buffer[NET_MAX_PAYLOAD];
static _Thread_local int32_t net_received;

static int net_timeout_ok(int32_t timeout_ms) {
    return timeout_ms >= 0 && timeout_ms <= NET_MAX_TIMEOUT_MS;
}

static int64_t net_now_ms(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC, &ts) != 0) return -1;
    return (int64_t)ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
}

// The initial attempt may poll with interval zero. Retries, including
// repeated readiness lost to another caller, consume the same deadline.
static int net_can_retry(int64_t deadline_ms) {
    int64_t now = net_now_ms();
    return now >= 0 && now < deadline_ms;
}

// Wait until fd is ready for events or the deadline passes.
// Returns 1 ready, 0 timeout, -1 error. EINTR resumes with
// the remaining interval; the deadline never extends.
static int net_wait_until(int fd, short events, int64_t deadline_ms) {
    for (;;) {
        int64_t now = net_now_ms();
        if (now < 0) return -1;
        int64_t remain = deadline_ms - now;
        struct pollfd pfd;
        pfd.fd = fd;
        pfd.events = events;
        pfd.revents = 0;
        int rc = poll(&pfd, 1, remain > 0 ? (int)remain : 0);
        if (rc < 0 && errno == EINTR) {
            if (!net_can_retry(deadline_ms)) return 0;
            continue;
        }
        if (rc < 0) return -1;
        if (rc == 0) return 0;
        if (pfd.revents & POLLNVAL) return -1;
        if (pfd.revents & (events | POLLERR | POLLHUP)) return 1;
        if (remain <= 0) return 0;
    }
}

static int net_deadline(int32_t timeout_ms, int64_t *deadline_ms) {
    int64_t now = net_now_ms();
    if (now < 0) return 0;
    *deadline_ms = now + timeout_ms;
    return 1;
}

// Only a stream socket bound/connected on 127.0.0.1 is a
// net descriptor in this slice; anything else is invalid.
static int net_socket_ok(int32_t fd) {
    if (fd < 0) return 0;
    int type = 0;
    socklen_t type_len = sizeof(type);
    if (getsockopt(fd, SOL_SOCKET, SO_TYPE, &type, &type_len) != 0 ||
        type != SOCK_STREAM)
        return 0;
    struct sockaddr_in addr;
    socklen_t addr_len = sizeof(addr);
    if (getsockname(fd, (struct sockaddr *)&addr, &addr_len) != 0 ||
        addr_len != sizeof(addr) || addr.sin_family != AF_INET ||
        addr.sin_addr.s_addr != htonl(INADDR_LOOPBACK))
        return 0;
    return 1;
}

static void net_loopback_addr(struct sockaddr_in *addr, int32_t port) {
    memset(addr, 0, sizeof(*addr));
    addr->sin_family = AF_INET;
    addr->sin_port = htons((uint16_t)port);
    addr->sin_addr.s_addr = htonl(INADDR_LOOPBACK);
}

// Listener fd bound to 127.0.0.1:port (0 = ephemeral, read
// it back with nirmal_net_port), or -1. No SO_REUSEADDR:
// a port already in use fails closed.
int32_t nirmal_net_listen(int32_t port) {
    if (port < 0 || port > 65535) return -1;
    int fd = socket(AF_INET, SOCK_STREAM | SOCK_CLOEXEC | SOCK_NONBLOCK, 0);
    if (fd < 0) return -1;
    struct sockaddr_in addr;
    net_loopback_addr(&addr, port);
    if (bind(fd, (struct sockaddr *)&addr, sizeof(addr)) != 0 ||
        listen(fd, 16) != 0) {
        close(fd);
        return -1;
    }
    return fd;
}

// Bound local port of a net descriptor, or -1.
int32_t nirmal_net_port(int32_t fd) {
    if (!net_socket_ok(fd)) return -1;
    struct sockaddr_in addr;
    socklen_t addr_len = sizeof(addr);
    if (getsockname(fd, (struct sockaddr *)&addr, &addr_len) != 0 ||
        addr_len != sizeof(addr))
        return -1;
    int32_t port = ntohs(addr.sin_port);
    return port > 0 ? port : -1;
}

// Connection fd accepted within timeout_ms, or -1 on
// timeout/invalid/error. The peer address is not exposed:
// the listener is loopback-only by construction.
int32_t nirmal_net_accept(int32_t fd, int32_t timeout_ms) {
    if (!net_socket_ok(fd) || !net_timeout_ok(timeout_ms)) return -1;
    int flags = fcntl(fd, F_GETFL);
    int listening = 0;
    socklen_t listening_len = sizeof(listening);
    if (flags < 0 || !(flags & O_NONBLOCK) ||
        getsockopt(fd, SOL_SOCKET, SO_ACCEPTCONN, &listening,
                   &listening_len) != 0 || !listening)
        return -1;
    int64_t deadline;
    if (!net_deadline(timeout_ms, &deadline)) return -1;
    do {
        if (net_wait_until(fd, POLLIN, deadline) != 1) return -1;
        int conn = accept4(fd, NULL, NULL, SOCK_CLOEXEC);
        if (conn >= 0) return conn;
        if (errno != EINTR && errno != EAGAIN && errno != EWOULDBLOCK)
            return -1;
    } while (net_can_retry(deadline));
    return -1;
}

// Connected fd to 127.0.0.1:port within timeout_ms, or -1.
// Nonblocking connect + poll, so a silent peer cannot block
// past the deadline; the fd is blocking again on return.
int32_t nirmal_net_connect(int32_t port, int32_t timeout_ms) {
    if (port < 1 || port > 65535 || !net_timeout_ok(timeout_ms))
        return -1;
    int fd = socket(AF_INET, SOCK_STREAM | SOCK_CLOEXEC, 0);
    if (fd < 0) return -1;
    int flags = fcntl(fd, F_GETFL, 0);
    if (flags < 0 || fcntl(fd, F_SETFL, flags | O_NONBLOCK) != 0) {
        close(fd);
        return -1;
    }
    struct sockaddr_in addr;
    net_loopback_addr(&addr, port);
    int rc = connect(fd, (struct sockaddr *)&addr, sizeof(addr));
    if (rc != 0) {
        int64_t deadline;
        if (errno != EINPROGRESS || !net_deadline(timeout_ms, &deadline) ||
            net_wait_until(fd, POLLOUT, deadline) != 1) {
            close(fd);
            return -1;
        }
        int error = 0;
        socklen_t error_len = sizeof(error);
        if (getsockopt(fd, SOL_SOCKET, SO_ERROR, &error, &error_len) != 0 ||
            error != 0) {
            close(fd);
            return -1;
        }
    }
    if (fcntl(fd, F_SETFL, flags) != 0 || !net_socket_ok(fd)) {
        close(fd);
        return -1;
    }
    return fd;
}

// Send all len bytes (1..65536) within timeout_ms; returns
// len, or -1. On -1 a prefix may already have been sent:
// the caller cannot assume nothing reached the peer.
// MSG_NOSIGNAL: a closed peer is -1, never a SIGPIPE death.
int32_t nirmal_net_send(int32_t fd, const uint8_t *data, int32_t len,
                        int32_t timeout_ms) {
    if (!net_socket_ok(fd) || !data || len < 1 ||
        len > NET_MAX_PAYLOAD || !net_timeout_ok(timeout_ms))
        return -1;
    int64_t deadline;
    if (!net_deadline(timeout_ms, &deadline)) return -1;
    int32_t done = 0;
    while (done < len) {
        if (net_wait_until(fd, POLLOUT, deadline) != 1) return -1;
        ssize_t n = send(fd, data + done, (size_t)(len - done),
                         MSG_NOSIGNAL | MSG_DONTWAIT);
        if (n < 0 && (errno == EINTR || errno == EAGAIN ||
                      errno == EWOULDBLOCK)) {
            if (!net_can_retry(deadline)) return -1;
            continue;
        }
        if (n <= 0) return -1;
        done += (int32_t)n;
        if (done < len && !net_can_retry(deadline)) return -1;
    }
    return len;
}

// One bounded receive (max 1..65536) within timeout_ms:
// bytes received (>0, may be fewer than max; read them with
// nirmal_net_byte), 0 on orderly EOF, -1 on timeout,
// invalid input or error. A failed/EOF receive clears the
// current thread's buffer so stale bytes are never readable.
int32_t nirmal_net_recv(int32_t fd, int32_t max, int32_t timeout_ms) {
    net_received = 0;
    if (!net_socket_ok(fd) || max < 1 || max > NET_MAX_PAYLOAD ||
        !net_timeout_ok(timeout_ms))
        return -1;
    int64_t deadline;
    if (!net_deadline(timeout_ms, &deadline)) return -1;
    for (;;) {
        if (net_wait_until(fd, POLLIN, deadline) != 1) return -1;
        ssize_t n = recv(fd, net_buffer, (size_t)max, MSG_DONTWAIT);
        if (n < 0 && (errno == EINTR || errno == EAGAIN ||
                      errno == EWOULDBLOCK)) {
            if (!net_can_retry(deadline)) return -1;
            continue;
        }
        if (n < 0) return -1;
        net_received = (int32_t)n;
        return (int32_t)n;
    }
}

// Byte i of the calling thread's last successful receive, or -1.
int32_t nirmal_net_byte(int32_t index) {
    if (index < 0 || index >= net_received) return -1;
    return net_buffer[index];
}

// Close a net descriptor: 0, or -1 when fd is not a
// loopback stream socket (then nothing is closed) or the
// close itself fails. Double close is -1 unless the fd
// number has been reused by a new net socket meanwhile;
// the plain i32 fd carries no ownership proof (documented).
int32_t nirmal_net_close(int32_t fd) {
    if (!net_socket_ok(fd)) return -1;
    return close(fd) == 0 ? 0 : -1;
}
