#ifndef COEVON_MANUAL_PROPOSAL_WIRE_H
#define COEVON_MANUAL_PROPOSAL_WIRE_H

/* Closed public-synthetic file format and linear read-FD life. No paths, jobs,
 * commands, network, or producer authorization in this layer. */
#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <unistd.h>

#define MP_MAGIC "COEVON-PROPOSAL/1\n"
#define MP_BASE "same target in both worktrees\n"
#define MP_SOURCE "synthetic source: "
enum {
    MP_PREFIX_LEN = sizeof MP_MAGIC - 1 + sizeof MP_BASE - 1,
    MP_SOURCE_LEN = sizeof MP_SOURCE - 1,
    MP_WITNESS_LEN = 32,
    MP_TAIL_LEN = MP_SOURCE_LEN + 2 + MP_WITNESS_LEN + 1,
    MP_FILE_LEN = MP_PREFIX_LEN + MP_TAIL_LEN,
    MP_SLOTS = 7,
    MP_BEGIN = 1, MP_STOP = 2, MP_FINISH = 3, MP_END_GROUP = 4,
};
enum {
    MP_IDLE = 0, MP_RUNNING = 1, MP_STOPPED = 2, MP_FINISHED = 3, MP_FAILED = 4,
};

struct mp_identity { uint64_t dev, ino; };
struct mp_state {
    unsigned first, last, slot, phase;
    int fd;
};
struct mp_data {
    char source;
    char witness[MP_WITNESS_LEN + 1];
};

static inline struct mp_state mp_group(unsigned first) {
    return (struct mp_state){
        .first = first, .last = first == 1 ? 2 : first, .slot = 0, .phase = MP_IDLE, .fd = -1
    };
}

static inline bool mp_slot(unsigned n) {
    return n >= 1 && n <= MP_SLOTS;
}

static inline bool mp_group_slot(unsigned n) {
    return mp_slot(n) && n != 2;
}

static inline bool mp_ro_file(int fd, struct mp_identity identity) {
    struct stat st;
    int flags = fcntl(fd, F_GETFL);
    return flags >= 0 && (flags & O_ACCMODE) == O_RDONLY && fstat(fd, &st) == 0 &&
        S_ISREG(st.st_mode) && st.st_uid == geteuid() && st.st_nlink == 1 &&
        (uint64_t)st.st_dev == identity.dev && (uint64_t)st.st_ino == identity.ino &&
        st.st_size == MP_FILE_LEN && !(st.st_mode & (S_IWUSR | S_IWGRP | S_IWOTH));
}

static inline bool mp_exact_read(int fd, char *out, size_t count, off_t position) {
    size_t length = 0;
    while (length < count) {
        ssize_t n = pread(fd, out + length, count - length, position + (off_t)length);
        if (n <= 0) return false;
        length += (size_t)n;
    }
    return true;
}

static inline int mp_start(struct mp_state *state, unsigned n, int fd,
                           struct mp_identity identity) {
    if (!mp_slot(n) || n < state->first || n > state->last) return ESTALE;
    if (state->phase == MP_RUNNING) return n == state->slot ? EALREADY : EBUSY;
    if (!((state->phase == MP_IDLE && n == state->first) ||
          (state->phase == MP_STOPPED && state->slot == 1 && n == 2)))
        return n == state->slot ? EALREADY : ESTALE;
    if (!mp_ro_file(fd, identity)) return EINVAL;
    char received[MP_PREFIX_LEN];
    if (!mp_exact_read(fd, received, sizeof received, 0) ||
        memcmp(received, MP_MAGIC MP_BASE, sizeof received) != 0) return EIO;
    state->fd = fd;  /* Ownership transfers only on a successful Begin. */
    state->slot = n;
    state->phase = MP_RUNNING;
    return 0;
}

static inline int mp_release(struct mp_state *state) {
    int fd = state->fd;
    state->fd = -1;
    if (fd < 0) return EIO;
    int alive = fcntl(fd, F_GETFD);
    int closed = close(fd);
    return alive >= 0 && closed == 0 && fcntl(fd, F_GETFD) == -1 && errno == EBADF ? 0 : EIO;
}

static inline void mp_abandon(struct mp_state *state) {
    if (state->fd >= 0) (void)mp_release(state);
    state->phase = MP_FAILED;
}

static inline bool mp_witness(const char *s) {
    for (unsigned i = 0; i < MP_WITNESS_LEN; i++)
        if (!((s[i] >= '0' && s[i] <= '9') || (s[i] >= 'a' && s[i] <= 'f'))) return false;
    return true;
}

static inline int mp_terminal(struct mp_state *state, unsigned n, unsigned op,
                              struct mp_identity identity, struct mp_data *out) {
    if (n != state->slot) return ESTALE;
    if (state->phase != MP_RUNNING) return EALREADY;
    if (!(op == MP_STOP || op == MP_FINISH) || (n == 1 && op != MP_STOP) ||
        (n != 1 && op != MP_FINISH)) return EINVAL;
    char tail[MP_TAIL_LEN];
    bool finish = op == MP_FINISH;
    bool response_valid = !finish || (out && mp_ro_file(state->fd, identity) &&
        mp_exact_read(state->fd, tail, sizeof tail, MP_PREFIX_LEN) &&
        memcmp(tail, MP_SOURCE, MP_SOURCE_LEN) == 0 &&
        tail[MP_SOURCE_LEN] == (n == 2 ? 'B' : 'A') && tail[MP_SOURCE_LEN + 1] == '\n' &&
        mp_witness(tail + MP_SOURCE_LEN + 2) && tail[MP_TAIL_LEN - 1] == '\n');
    state->phase = MP_FAILED;
    if (mp_release(state) || !response_valid) return EIO;
    if (finish) {
        out->source = tail[MP_SOURCE_LEN];
        memcpy(out->witness, tail + MP_SOURCE_LEN + 2, MP_WITNESS_LEN);
        out->witness[MP_WITNESS_LEN] = '\0';
    }
    state->phase = finish ? MP_FINISHED : MP_STOPPED;
    return 0;
}
#endif
