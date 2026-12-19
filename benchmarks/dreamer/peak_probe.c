#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <sys/ptrace.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

static int snapshot(pid_t child, const char *phase)
{
    char path[64], line[256];
    snprintf(path, sizeof(path), "/proc/%ld/status", (long)child);
    FILE *file = fopen(path, "r");
    if (!file) return -1;
    long rss = -1, hwm = -1;
    while (fgets(line, sizeof(line), file)) {
        if (sscanf(line, "VmRSS: %ld kB", &rss) == 1) continue;
        if (sscanf(line, "VmHWM: %ld kB", &hwm) == 1) continue;
    }
    int valid = !ferror(file) && rss >= 0 && hwm >= 0;
    fclose(file);
    if (!valid) return -1;
    fprintf(stderr, "peak %s %ld %ld\n", phase, rss, hwm);
    return 0;
}

static pid_t collect(pid_t child, int *status, struct rusage *usage)
{
    pid_t waited;
    do {
        waited = wait4(child, status, 0, usage);
    } while (waited < 0 && errno == EINTR);
    return waited;
}

int main(int argc, char **argv)
{
    if (argc < 2) return 125;
    pid_t child = fork();
    if (child < 0) return 125;
    if (child == 0) {
        if (ptrace(PTRACE_TRACEME, 0, 0, 0) < 0) _exit(125);
        if (raise(SIGSTOP) != 0) _exit(125);
        execv(argv[1], argv + 1);
        _exit(127);
    }

    int status;
    struct rusage usage;
    if (collect(child, &status, &usage) != child || !WIFSTOPPED(status) ||
        ptrace(PTRACE_SETOPTIONS, child, 0,
               PTRACE_O_TRACEEXEC | PTRACE_O_TRACEEXIT | PTRACE_O_EXITKILL) < 0)
        goto fail;

    int deliver = 0, exec_seen = 0, exit_seen = 0;
    while (ptrace(PTRACE_CONT, child, 0, deliver) == 0 &&
           collect(child, &status, &usage) == child) {
        if (WIFEXITED(status) || WIFSIGNALED(status)) {
            if (exec_seen && !exit_seen) return 125;
            fprintf(stderr, "wait4 %ld\n", usage.ru_maxrss);
            return WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
        }
        if (!WIFSTOPPED(status)) goto fail;
        deliver = 0;
        switch ((unsigned)status >> 16) {
        case PTRACE_EVENT_EXEC:
            if (exec_seen || snapshot(child, "exec") < 0) goto fail;
            exec_seen = 1;
            break;
        case PTRACE_EVENT_EXIT:
            if (exec_seen && snapshot(child, "exit") < 0) goto fail;
            exit_seen = 1;
            break;
        default:
            deliver = WSTOPSIG(status);
        }
    }
fail:
    fprintf(stderr, "probe failure\n");
    kill(child, SIGKILL);
    collect(child, &status, &usage);
    return 125;
}
