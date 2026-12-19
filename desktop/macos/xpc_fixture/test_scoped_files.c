/* Real portable FD semantics only; this never emulates Darwin or XPC. */
#include "scoped_file_io.h"
#include <stdio.h>
#include <string.h>

#define REQUIRE(expression) do { if (!(expression)) return __LINE__; } while (0)

int main(void) {
    int in[2], out[2];
    for (size_t i = 0; i < 2; ++i) {
        in[i] = open(scoped_pairs[i].material.path, O_RDONLY | O_NOFOLLOW);
        out[i] = open(scoped_pairs[i].output.path, O_WRONLY | O_NOFOLLOW);
        REQUIRE(in[i] >= 0 && out[i] >= 0);
        REQUIRE(scoped_pair_attempt(in[i], out[i]) == i + 1);
        REQUIRE(scoped_pair_attempt(out[i], in[i]) == 0);
        REQUIRE(scoped_pair_attempt(-1, out[i]) == 0);
        int alias = dup(out[i]);
        REQUIRE(alias >= 0 && scoped_pair_attempt(in[i], alias) == i + 1 && close(alias) == 0);
        int same_inode_wrong_mode = open(scoped_pairs[i].output.path, O_RDONLY | O_NOFOLLOW);
        REQUIRE(same_inode_wrong_mode >= 0 && scoped_pair_attempt(in[i], same_inode_wrong_mode) == 0
                && close(same_inode_wrong_mode) == 0);
        int append = open(scoped_pairs[i].output.path, O_WRONLY | O_APPEND | O_NOFOLLOW);
        REQUIRE(append >= 0 && scoped_pair_attempt(in[i], append) == 0 && close(append) == 0);
        REQUIRE(scoped_complement_denied(in[i], out[i]));
        char marker[SCOPE_MATERIAL_BYTES];
        REQUIRE(pread(in[i], marker, sizeof marker, 0) == (ssize_t)sizeof marker
                && memcmp(marker, FIXTURE_NONCE, sizeof marker) == 0);
    }
    REQUIRE(scoped_pair_attempt(in[0], out[1]) == 0 && scoped_pair_attempt(in[1], out[0]) == 0);
    REQUIRE(link(scoped_pairs[0].output.path, SCOPE_A "/extra-link") == 0);
    REQUIRE(scoped_pair_attempt(in[0], out[0]) == 0);
    REQUIRE(unlink(SCOPE_A "/extra-link") == 0 && scoped_pair_attempt(in[0], out[0]) == 1);
    REQUIRE(scoped_write_marker(out[0], 1) && scoped_write_marker(out[1], 2));
    for (size_t i = 0; i < 2; ++i) {
        REQUIRE(close(in[i]) == 0 && close(out[i]) == 0);
    }
    return 0;
}
