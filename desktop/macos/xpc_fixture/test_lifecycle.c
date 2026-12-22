/* Portable state control only: not a macOS sandbox, peer, or workflow test. */
#include "lifecycle_state.h"
#include <assert.h>
#include <stdlib.h>

static const char canary[] = "0123456789abcdef" "fedcba9876543210";
_Static_assert(sizeof canary - 1 == LIFECYCLE_SIZE, "unexpected test input");

int main(void) {
    char name[] = "/tmp/coevon-xpc-lifecycle.XXXXXX";
    int writer = mkstemp(name);
    assert(writer >= 0);
    assert(write(writer, canary, sizeof canary - 1) == sizeof canary - 1);
    int original = open(name, O_RDONLY);
    assert(original >= 0);
    assert(unlink(name) == 0);
    struct lifecycle_state state = {.fd = -1};
    int first = dup(original);
    assert(first >= 0);
    assert(lifecycle_begin(&state, 2, first, canary) == ESTALE);
    assert(state.phase == LIFECYCLE_EMPTY && state.fd == -1);
    assert(lifecycle_begin(&state, 1, first, canary) == 0);
    assert(state.phase == LIFECYCLE_RUNNING && state.bytes == LIFECYCLE_CHUNK && !state.completed);
    assert(pwrite(writer, "?", 1, LIFECYCLE_CHUNK) == 1);
    /* STOP must not consume the remainder, which is now intentionally wrong. */
    assert(lifecycle_end(&state, 1, false, canary) == 0);
    assert(fcntl(first, F_GETFD) == -1 && errno == EBADF);
    assert(state.phase == LIFECYCLE_STOPPED && state.bytes == LIFECYCLE_CHUNK && !state.completed);
    assert(lifecycle_end(&state, 1, false, canary) == EALREADY);
    assert(lifecycle_end(&state, 1, true, canary) == EALREADY);
    assert(pwrite(writer, canary + LIFECYCLE_CHUNK, 1, LIFECYCLE_CHUNK) == 1);
    int second = dup(original);
    assert(second >= 0 && lifecycle_begin(&state, 2, second, canary) == 0);
    assert(state.phase == LIFECYCLE_RUNNING && state.bytes == LIFECYCLE_CHUNK && !state.completed);
    assert(lifecycle_end(&state, 1, false, canary) == ESTALE);
    assert(lifecycle_end(&state, 1, true, canary) == ESTALE);
    assert(state.fd == second && fcntl(second, F_GETFD) >= 0);
    assert(lifecycle_end(&state, 2, true, canary) == 0);
    assert(fcntl(second, F_GETFD) == -1 && errno == EBADF);
    assert(state.phase == LIFECYCLE_FINISHED && state.bytes == LIFECYCLE_SIZE && state.completed == 1);
    assert(lifecycle_end(&state, 2, true, canary) == EALREADY);

    /* FINISH does consume that remainder, and a bad read still frees the FD
     * and cannot be converted into evidence for either retry or completion. */
    state = (struct lifecycle_state){.fd = -1};
    first = dup(original);
    assert(first >= 0 && lifecycle_begin(&state, 1, first, canary) == 0);
    assert(pwrite(writer, "?", 1, LIFECYCLE_CHUNK) == 1);
    assert(lifecycle_end(&state, 1, true, canary) == EIO);
    assert(fcntl(first, F_GETFD) == -1 && errno == EBADF);
    assert(state.phase == LIFECYCLE_FAILED && state.bytes == LIFECYCLE_CHUNK && !state.completed);
    assert(close(original) == 0 && close(writer) == 0);
    return 0;
}
