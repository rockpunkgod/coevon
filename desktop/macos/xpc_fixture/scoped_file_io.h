#ifndef COEVON_SCOPED_FILE_FIXTURE_IO_H
#define COEVON_SCOPED_FILE_FIXTURE_IO_H

/* Compile-time synthetic paths and identity pins, never an XPC path or selection. */
#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/stat.h>
#include <unistd.h>

#define SCOPE_A FIXTURE_ROOT "/worktree-a"
#define SCOPE_B FIXTURE_ROOT "/worktree-b"
#define SCOPE_GIT_INDEX FIXTURE_ROOT "/scope-repo/.git/index"
#define SCOPE_PRISTINE ".\n"
#define SCOPE_ONE_MARKER "A\n"
#define SCOPE_TWO_MARKER "B\n"
enum { SCOPE_OUTPUT_FD = 4, SCOPE_MATERIAL_BYTES = 32, SCOPE_OUTPUT_BYTES = 2 };

struct scoped_object {
    const char *path;
    uint64_t device, inode;
};
struct scoped_pair { struct scoped_object material, output; };
static const struct scoped_pair scoped_pairs[] = {
    {{SCOPE_A "/material", FIXTURE_MATERIAL_A_DEV, FIXTURE_MATERIAL_A_INO},
     {SCOPE_A "/output", FIXTURE_OUTPUT_A_DEV, FIXTURE_OUTPUT_A_INO}},
    {{SCOPE_B "/material", FIXTURE_MATERIAL_B_DEV, FIXTURE_MATERIAL_B_INO},
     {SCOPE_B "/output", FIXTURE_OUTPUT_B_DEV, FIXTURE_OUTPUT_B_INO}},
};

static inline bool scoped_bound(int fd, const struct scoped_object *object, int mode, off_t size) {
    struct stat st;
    int flags = fcntl(fd, F_GETFL);
    return flags >= 0 && (flags & O_ACCMODE) == mode && !(flags & O_APPEND)
        && fstat(fd, &st) == 0 && S_ISREG(st.st_mode) && st.st_nlink == 1
        && st.st_uid == geteuid() && st.st_size == size
        && (uint64_t)st.st_dev == object->device && (uint64_t)st.st_ino == object->inode;
}

static inline uint64_t scoped_pair_attempt(int material, int output) {
    for (size_t i = 0; i < sizeof scoped_pairs / sizeof scoped_pairs[0]; ++i) {
        if (scoped_bound(material, &scoped_pairs[i].material, O_RDONLY, SCOPE_MATERIAL_BYTES)
            && scoped_bound(output, &scoped_pairs[i].output, O_WRONLY, SCOPE_OUTPUT_BYTES))
            return i + 1;
    }
    return 0;
}

static inline const char *scoped_marker(uint64_t attempt) {
    return attempt == 1 ? SCOPE_ONE_MARKER : attempt == 2 ? SCOPE_TWO_MARKER : NULL;
}

static inline bool scoped_complement_denied(int material, int output) {
    char byte;
    return pwrite(material, "!", 1, 0) == -1 && errno == EBADF
        && pread(output, &byte, 1, 0) == -1 && errno == EBADF;
}

static inline bool scoped_write_marker(int output, uint64_t attempt) {
    const char *marker = scoped_marker(attempt);
    return marker && pwrite(output, marker, SCOPE_OUTPUT_BYTES, 0) == SCOPE_OUTPUT_BYTES;
}

#endif
