#ifndef COEVON_OWNED_CHILD_FIXTURE_IO_H
#define COEVON_OWNED_CHILD_FIXTURE_IO_H

/* Local synthetic child only. There is no PID or command in the XPC request. */
#include <errno.h>
#include <poll.h>
#include <signal.h>
#include <stdbool.h>
#include <stdint.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

enum { CHILD_CANARY_FD = 3, CHILD_LIMIT_MS = 3000, CHILD_CLEANUP_MS = 1000 };
#define CHILD_PROGRESS "RP"
#define CHILD_DONE "D"
#define CHILD_FINISH 'F'

struct owned_child {
    /* This PID is populated only by the fixture owner's successful spawn. */
    pid_t pid;
    int command;
    int evidence;
};
#define OWNED_CHILD_EMPTY { .pid = -1, .command = -1, .evidence = -1 }

static inline int64_t owned_ms(void) {
    struct timespec now;
    if (clock_gettime(CLOCK_MONOTONIC, &now) != 0) return -1;
    return (int64_t)now.tv_sec * 1000 + now.tv_nsec / 1000000;
}

static inline void owned_close(int *fd) {
    if (*fd >= 0) (void)close(*fd);
    *fd = -1;
}

static inline bool owned_trace(int fd, const char *expected, size_t len, bool eof, int limit) {
    if (fd < 0) return false;
    int64_t now = owned_ms();
    if (now < 0) return false;
    int64_t deadline = now + limit;
    for (size_t i = 0; i < len || eof; ) {
        now = owned_ms();
        if (now < 0 || now >= deadline) return false;
        struct pollfd item = { .fd = fd, .events = POLLIN };
        int ready = poll(&item, 1, (int)(deadline - now));
        if (ready < 0 && errno == EINTR) continue;
        if (ready != 1 || (item.revents & (POLLERR | POLLNVAL))) return false;
        char byte;
        ssize_t n = read(fd, &byte, 1);
        if (n < 0 && errno == EINTR) continue;
        if (i == len) return n == 0;  /* EOF, not merely a quiet pipe. */
        if (n != 1 || byte != expected[i]) return false;
        ++i;
    }
    return true;
}

static inline bool owned_live(struct owned_child *child) {
    if (child->pid <= 1) return false;
    int status;
    pid_t got = waitpid(child->pid, &status, WNOHANG);
    if (got == child->pid || (got < 0 && errno == ECHILD)) child->pid = -1;
    return got == 0;
}

static inline bool owned_reap(struct owned_child *child, int *status, int limit) {
    if (child->pid <= 1) return false;
    int64_t now = owned_ms();
    if (now < 0) return false;
    int64_t deadline = now + limit;
    for (;;) {
        pid_t got = waitpid(child->pid, status, WNOHANG);
        if (got == child->pid) {
            child->pid = -1;
            return true;
        }
        if (got < 0 && errno != EINTR) {
            if (errno == ECHILD) child->pid = -1;
            return false;
        }
        now = owned_ms();
        if (now < 0 || now >= deadline) return false;
        const struct timespec tick = {.tv_nsec = 10000000};
        (void)nanosleep(&tick, NULL);
    }
}

static inline void owned_abandon(struct owned_child *child) {
    // Closure also releases a canary blocked on its command pipe even if the
    // fixture process itself is interrupted. Cleanup is never success evidence.
    owned_close(&child->command);
    if (owned_live(child)) {
        (void)kill(child->pid, SIGKILL);
        int ignored;
        (void)owned_reap(child, &ignored, CHILD_CLEANUP_MS);
    }
    owned_close(&child->evidence);
}

static inline bool owned_terminal(struct owned_child *child, bool finish, int limit) {
    // Only a still-live, unreaped direct child may be signalled. No signal is
    // ever sent to a peer-supplied PID, group, or PID already reaped by us.
    if (!owned_live(child)) {
        owned_abandon(child);
        return false;
    }
    char command = CHILD_FINISH;
    bool requested = finish ? write(child->command, &command, 1) == 1
                            : kill(child->pid, SIGTERM) == 0;
    // Keep the command pipe open on the Stop path until the signal is
    // observed; EOF would be a natural failure, not SIGTERM evidence.
    int status = 0;
    bool ended = requested && owned_reap(child, &status, limit);
    bool exact_status = ended && (finish ? (WIFEXITED(status) && WEXITSTATUS(status) == 0)
                                        : (WIFSIGNALED(status) && WTERMSIG(status) == SIGTERM));
    bool exact_output = exact_status && owned_trace(child->evidence, finish ? CHILD_DONE : "",
                                                   finish ? 1U : 0U, true, limit);
    owned_abandon(child);
    return exact_output;
}

#endif
