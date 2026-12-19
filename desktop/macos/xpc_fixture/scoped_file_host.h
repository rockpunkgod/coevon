/* Private to the fixed signed fixture host. Existing handshake is required
 * before this code creates a request containing any descriptor. */
struct scoped_fds { int material, output; };
#define SCOPED_FDS_EMPTY { .material = -1, .output = -1 }

static void scoped_close(struct scoped_fds *pair) {
    owned_close(&pair->material);
    owned_close(&pair->output);
}

static bool scoped_open(struct scoped_fds *pair, uint64_t attempt) {
    if (!scoped_marker(attempt)) return false;
    const struct scoped_pair *scope = &scoped_pairs[attempt - 1];
    const int safe = O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC;
    pair->material = open(scope->material.path, O_RDONLY | safe);
    pair->output = open(scope->output.path, O_WRONLY | safe);
    return scoped_pair_attempt(pair->material, pair->output) == attempt;
}

static bool scoped_checkpoint(bool first_written, bool second_written) {
    const char *const expected[] = {first_written ? SCOPE_ONE_MARKER : SCOPE_PRISTINE,
                                     second_written ? SCOPE_TWO_MARKER : SCOPE_PRISTINE};
    for (size_t i = 0; i < sizeof scoped_pairs / sizeof scoped_pairs[0]; ++i) {
        const struct scoped_object *output = &scoped_pairs[i].output;
        int fd = open(output->path, O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC);
        if (fd < 0) return false;
        char bytes[SCOPE_OUTPUT_BYTES];
        bool matches = scoped_bound(fd, output, O_RDONLY, SCOPE_OUTPUT_BYTES)
            && pread(fd, bytes, sizeof bytes, 0) == (ssize_t)sizeof bytes
            && memcmp(bytes, expected[i], sizeof bytes) == 0;
        if (close(fd) != 0 || !matches) return false;
    }
    return true;
}

static xpc_object_t scoped_begin(xpc_connection_t connection, uint64_t attempt, const struct scoped_fds *pair) {
    xpc_object_t request = lifecycle_request(LIFECYCLE_BEGIN, attempt, pair->material);
    if (!request) return NULL;
    xpc_dictionary_set_fd(request, "output_file", pair->output);
    return xpc_connection_send_message_with_reply_sync(connection, request);
}

static bool scoped_descriptor_controls(xpc_connection_t connection, const struct scoped_fds *left,
                                       const struct scoped_fds *right) {
    // Only these same two fixture pairs can be sent, even for refusal tests.
    // Distinct writable output in a cross-attempt refusal is never sent to a child.
    for (int i = 0; i < 5; ++i) {
        int material = i == 3 ? right->material : i == 4 ? left->output : left->material;
        xpc_object_t request = lifecycle_request(LIFECYCLE_BEGIN, 1, material);
        if (!request) return false;
        if (i == 1) xpc_dictionary_set_int64(request, "output_file", 0);
        if (i >= 2) xpc_dictionary_set_fd(request, "output_file",
                                          i == 2 ? right->output : i == 4 ? left->material : left->output);
        if (!lifecycle_error(xpc_connection_send_message_with_reply_sync(connection, request), EINVAL)
            || !scoped_checkpoint(false, false)) return false;
    }
    return true;
}

static bool scoped_stop_with_output_rejected(xpc_connection_t connection, const struct scoped_fds *pair) {
    xpc_object_t request = lifecycle_request(LIFECYCLE_STOP, 1, -1);
    if (!request) return false;
    xpc_dictionary_set_fd(request, "output_file", pair->output);
    return lifecycle_error(xpc_connection_send_message_with_reply_sync(connection, request), EINVAL)
        && scoped_checkpoint(true, false);
}
