#include "wire.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>

static int input(const char *dir, const char *name, char marker, const char *witness,
                 struct mp_identity *pin) {
    char path[1024], data[MP_FILE_LEN + 1];
    struct stat st;
    assert(snprintf(path, sizeof path, "%s/%s", dir, name) < (int)sizeof path);
    assert(snprintf(data, sizeof data, MP_MAGIC MP_BASE MP_SOURCE "%c\n%s\n",
                    marker, witness) == MP_FILE_LEN);
    int fd = open(path, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0600);
    assert(fd >= 0 && write(fd, data, MP_FILE_LEN) == MP_FILE_LEN);
    assert(fchmod(fd, 0400) == 0 && close(fd) == 0);
    fd = open(path, O_RDONLY | O_NOFOLLOW);
    assert(fd >= 0 && fstat(fd, &st) == 0);
    *pin = (struct mp_identity){(uint64_t)st.st_dev, (uint64_t)st.st_ino};
    return fd;
}

int main(int argc, char **argv) {
    assert(argc == 2); /* The harness owns and discards this temp directory. */
    const char *a_witness = "0123456789abcdef0123456789abcdef";
    const char *b_witness = "123456789abcdef0123456789abcdef0";
    struct mp_identity a, b, corrupt;
    int afd = input(argv[1], "a", 'A', a_witness, &a);
    int bfd = input(argv[1], "b", 'B', b_witness, &b);
    int bad = input(argv[1], "bad", 'B', "Z23456789abcdef0123456789abcdef0", &corrupt);
    struct mp_state pair = mp_group(1);
    struct mp_data result = {0};
    assert(mp_group_slot(1) && !mp_group_slot(2) && mp_group_slot(MP_SLOTS) &&
           !mp_group_slot(MP_SLOTS + 1));
    assert(!mp_ro_file(afd, b));
    int directory = open(argv[1], O_RDONLY | O_DIRECTORY);
    assert(directory >= 0 && !mp_ro_file(directory, a) && close(directory) == 0);
    assert(pwrite(afd, "z", 1, 0) == -1 && errno == EBADF);
    assert(mp_start(&pair, 2, bfd, b) == ESTALE);
    assert(mp_start(&pair, 1, bfd, a) == EINVAL && pair.fd == -1);
    assert(mp_start(&pair, 1, afd, a) == 0 && pair.phase == MP_RUNNING);
    assert(mp_terminal(&pair, 1, MP_FINISH, a, &result) == EINVAL && pair.fd == afd);
    assert(mp_terminal(&pair, 2, MP_STOP, b, &result) == ESTALE && pair.fd == afd);
    assert(mp_terminal(&pair, 1, MP_STOP, a, &result) == 0 && pair.phase == MP_STOPPED);
    assert(result.source == '\0' && pair.fd == -1 && fcntl(afd, F_GETFD) == -1 && errno == EBADF);
    assert(mp_terminal(&pair, 1, MP_STOP, a, &result) == EALREADY);
    assert(mp_terminal(&pair, 1, MP_FINISH, a, &result) == EALREADY);
    assert(mp_start(&pair, 2, bfd, b) == 0 && pair.fd == bfd);
    assert(mp_terminal(&pair, 1, MP_FINISH, a, &result) == ESTALE && pair.fd == bfd);
    assert(mp_terminal(&pair, 2, MP_FINISH, b, &result) == 0 && pair.phase == MP_FINISHED);
    assert(result.source == 'B' && strcmp(result.witness, b_witness) == 0);
    assert(pair.fd == -1 && fcntl(bfd, F_GETFD) == -1 && errno == EBADF);
    assert(mp_terminal(&pair, 2, MP_FINISH, b, &result) == EALREADY);
    struct mp_state other = mp_group(3);
    assert(mp_start(&other, 3, bad, corrupt) == 0);
    assert(mp_terminal(&other, 3, MP_FINISH, corrupt, &result) == EIO);
    assert(other.phase == MP_FAILED && other.fd == -1 && fcntl(bad, F_GETFD) == -1 && errno == EBADF);
    return 0;
}
