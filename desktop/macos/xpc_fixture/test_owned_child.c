/* Portable owned direct-child reaping and pipe checks; no Darwin claim. */
#include "owned_child_io.h"
#include <assert.h>

enum behavior { NORMAL, NATURAL_EXIT, EXTRA_OUTPUT, IGNORE_TERM };

static struct owned_child fixture_child(enum behavior mode) {
    int cmd[2], trace[2];
    assert(pipe(cmd) == 0 && pipe(trace) == 0);
    pid_t child = fork();
    assert(child >= 0);
    if (child == 0) {
        alarm(4);
        close(cmd[1]);
        close(trace[0]);
        if (mode == IGNORE_TERM) (void)signal(SIGTERM, SIG_IGN);
        // The extra byte, if any, must already be buffered when Stop is sent.
        const char *ready = mode == EXTRA_OUTPUT ? CHILD_PROGRESS "X" : CHILD_PROGRESS;
        size_t len = mode == EXTRA_OUTPUT ? sizeof CHILD_PROGRESS : sizeof CHILD_PROGRESS - 1;
        if (write(trace[1], ready, len) != (ssize_t)len) _exit(1);
        if (mode == NATURAL_EXIT) _exit(0);
        if (mode == IGNORE_TERM) {
            for (;;) pause();
        }
        char command;
        if (read(cmd[0], &command, 1) != 1 || command != CHILD_FINISH) _exit(2);
        _exit(write(trace[1], CHILD_DONE, sizeof CHILD_DONE - 1) == sizeof CHILD_DONE - 1 ? 0 : 3);
    }
    close(cmd[0]);
    close(trace[1]);
    struct owned_child record = {.pid = child, .command = cmd[1], .evidence = trace[0]};
    assert(owned_trace(record.evidence, CHILD_PROGRESS, sizeof CHILD_PROGRESS - 1, false, 500));
    return record;
}

static void is_reaped(pid_t pid, struct owned_child record) {
    int status;
    assert(record.pid == -1 && record.command == -1 && record.evidence == -1);
    assert(waitpid(pid, &status, WNOHANG) == -1 && errno == ECHILD);
}

int main(void) {
    (void)signal(SIGPIPE, SIG_IGN);
    struct owned_child a = fixture_child(NORMAL);
    pid_t first = a.pid;
    assert(owned_terminal(&a, false, 500));
    is_reaped(first, a);

    struct owned_child b = fixture_child(NORMAL);
    pid_t second = b.pid;
    assert(owned_terminal(&b, true, 500));
    is_reaped(second, b);

    struct owned_child failed = fixture_child(NATURAL_EXIT);
    pid_t pid = failed.pid;
    /* For this negative only: wait for real EOF without reaping the child. */
    assert(owned_trace(failed.evidence, "", 0, true, 500));
    assert(!owned_terminal(&failed, false, 500));
    is_reaped(pid, failed);

    failed = fixture_child(EXTRA_OUTPUT);
    pid = failed.pid;
    assert(!owned_terminal(&failed, false, 500));
    is_reaped(pid, failed);

    failed = fixture_child(IGNORE_TERM);
    pid = failed.pid;
    assert(!owned_terminal(&failed, false, 60));
    is_reaped(pid, failed);

    // Even a valid process ID must not be signalled unless it is our child.
    struct owned_child foreign = OWNED_CHILD_EMPTY;
    foreign.pid = getpid();
    assert(!owned_terminal(&foreign, false, 100));
    assert(foreign.pid == -1);
    return 0;
}
