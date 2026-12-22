#ifndef COEVON_XPC_FIXTURE_LIFECYCLE_H
#define COEVON_XPC_FIXTURE_LIFECYCLE_H

/* This state machine is only for the signed synthetic fixture. A caller owns
 * a candidate FD until begin succeeds. The fixture then owns just that FD.
 * A serial XPC queue orders every transition; there is no background worker
 * or subprocess to race the terminal state. */
#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include <unistd.h>

enum {
    LIFECYCLE_CHUNK = 16,
    LIFECYCLE_SIZE = 2 * LIFECYCLE_CHUNK,
    LIFECYCLE_BEGIN = 1,
    LIFECYCLE_STOP = 2,
    LIFECYCLE_FINISH = 3,
};

enum lifecycle_phase {
    LIFECYCLE_EMPTY,
    LIFECYCLE_RUNNING,
    LIFECYCLE_STOPPED,
    LIFECYCLE_FINISHED,
    LIFECYCLE_FAILED,
};

struct lifecycle_state {
    enum lifecycle_phase phase;
    uint64_t attempt;
    int fd;
    unsigned bytes;
    unsigned completed;
};

static inline int lifecycle_read_chunk(int fd, off_t offset, const char *expected) {
    char chunk[LIFECYCLE_CHUNK];
    return pread(fd, chunk, sizeof chunk, offset) == (ssize_t)sizeof chunk
        && memcmp(chunk, expected + offset, sizeof chunk) == 0 ? 0 : EIO;
}

static inline int lifecycle_begin(struct lifecycle_state *state, uint64_t attempt,
                                  int fd, const char *expected) {
    if (!((state->phase == LIFECYCLE_EMPTY && attempt == 1)
          || (state->phase == LIFECYCLE_STOPPED && state->attempt == 1 && attempt == 2)))
        return state->attempt != attempt ? ESTALE : EALREADY;
    if (fd < 0 || lifecycle_read_chunk(fd, 0, expected)) return EIO;
    state->attempt = attempt;
    state->fd = fd;
    state->bytes = LIFECYCLE_CHUNK;
    state->phase = LIFECYCLE_RUNNING;
    return 0;
}

static inline int lifecycle_release(struct lifecycle_state *state) {
    int fd = state->fd;
    state->fd = -1;  /* Never close a number twice, including on an error. */
    if (fd < 0) return EIO;
    int live = fcntl(fd, F_GETFD);
    int closed = close(fd);
    if (live < 0 || closed != 0 || fcntl(fd, F_GETFD) != -1 || errno != EBADF) return EIO;
    return 0;
}

static inline int lifecycle_end(struct lifecycle_state *state, uint64_t attempt,
                                bool finish, const char *expected) {
    if (attempt != state->attempt) return ESTALE;
    if (state->phase != LIFECYCLE_RUNNING) return EALREADY;
    int read_error = finish ? lifecycle_read_chunk(state->fd, LIFECYCLE_CHUNK, expected) : 0;
    state->phase = LIFECYCLE_FAILED;
    if (lifecycle_release(state) || read_error) return EIO;
    if (finish) {
        state->bytes = LIFECYCLE_SIZE;
        state->completed++;
        state->phase = LIFECYCLE_FINISHED;
    } else {
        state->phase = LIFECYCLE_STOPPED;
    }
    return 0;  /* The terminal reply must not be populated or sent until after this. */
}

#endif
