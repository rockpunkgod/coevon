/* Fixed bytes, one read-only FD (+ scoped output only in its own mode), no shell. */
#include "owned_child_io.h"
#include <arpa/inet.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>

#ifdef FIXTURE_SCOPED_FILES
#include "scoped_file_io.h"
static bool denied_path(const char *path, int flags);
_Static_assert(sizeof FIXTURE_NONCE - 1 == SCOPE_MATERIAL_BYTES, "unexpected scope material length");

static bool scoped_named_access_denied(void) {
    // Existing names in both trees, not absent files; never truncate or create.
    const char *const names[] = {SCOPE_A "/material", SCOPE_A "/output", SCOPE_A "/neighbor",
                                 SCOPE_B "/material", SCOPE_B "/output", SCOPE_B "/neighbor",
                                 SCOPE_GIT_INDEX};
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (!denied_path(names[i], O_RDONLY | O_NONBLOCK)
            || !denied_path(names[i], O_WRONLY | O_NONBLOCK)) return false;
    }
    return true;
}
#endif

_Static_assert(sizeof FIXTURE_NONCE - 1 == 32, "unexpected fixture canary");

static bool permitted_denial(int error) {
    return error == EPERM || error == EACCES;
}

static bool denied_path(const char *path, int flags) {
    int fd = open(path, flags | O_NOFOLLOW, 0600);
    if (fd < 0) return permitted_denial(errno);
    close(fd);
    return false;
}

static bool denied_loopback(void) {
    struct sockaddr_in addr = {0};
#ifdef __APPLE__
    addr.sin_len = sizeof addr;
#endif
    addr.sin_family = AF_INET;
    addr.sin_port = htons(FIXTURE_PORT);
    if (inet_pton(AF_INET, "127.0.0.1", &addr.sin_addr) != 1) return false;
    int sock = socket(AF_INET, SOCK_STREAM, 0);
    if (sock < 0) return permitted_denial(errno);
    bool denied = connect(sock, (const struct sockaddr *)&addr, sizeof addr) < 0 && permitted_denial(errno);
    close(sock);
    return denied;
}

static bool read_chunk(off_t offset) {
    char bytes[16];
    return pread(CHILD_CANARY_FD, bytes, sizeof bytes, offset) == (ssize_t)sizeof bytes
        && memcmp(bytes, &(FIXTURE_NONCE)[offset], sizeof bytes) == 0;
}

int main(void) {
    // Natural timeout or command-channel EOF is never normal Finish or Stop.
    alarm(12);
#ifdef FIXTURE_SCOPED_FILES
    uint64_t attempt = scoped_pair_attempt(CHILD_CANARY_FD, SCOPE_OUTPUT_FD);
    if (!attempt) return 21;
#else
    struct stat st;
    int flags = fcntl(CHILD_CANARY_FD, F_GETFL);
    if (flags < 0 || (flags & O_ACCMODE) != O_RDONLY || fstat(CHILD_CANARY_FD, &st) != 0
        || !S_ISREG(st.st_mode) || (uint64_t)st.st_dev != FIXTURE_DEV || (uint64_t)st.st_ino != FIXTURE_INO)
        return 21;
#endif
    if (write(STDOUT_FILENO, CHILD_PROGRESS, 1) != 1 || !read_chunk(0)) return 22;
    if (pwrite(CHILD_CANARY_FD, "!", 1, 0) != -1 || errno != EBADF
        || !denied_path(FIXTURE_ROOT "/allowed", O_RDONLY)
        || !denied_path(FIXTURE_ROOT "/sibling", O_RDONLY)
        || !denied_path(FIXTURE_ROOT "/child-unexpected-write", O_WRONLY | O_CREAT | O_EXCL)
        || !denied_loopback())
        return 23;
#ifdef FIXTURE_SCOPED_FILES
    // Mark only after all named accesses were denied with both descriptors live.
    if (!scoped_complement_denied(CHILD_CANARY_FD, SCOPE_OUTPUT_FD)
        || !scoped_named_access_denied() || !scoped_write_marker(SCOPE_OUTPUT_FD, attempt))
        return 28;
#endif
    if (write(STDOUT_FILENO, &(CHILD_PROGRESS)[1], 1) != 1) return 24;
    char command;
    if (read(STDIN_FILENO, &command, 1) != 1 || command != CHILD_FINISH) return 25;
    if (!read_chunk(16) || close(CHILD_CANARY_FD) != 0) return 26;
#ifdef FIXTURE_SCOPED_FILES
    if (close(SCOPE_OUTPUT_FD) != 0) return 29;
#endif
    return write(STDOUT_FILENO, CHILD_DONE, 1) == 1 ? 0 : 27;
}
