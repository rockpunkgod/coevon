/* Included only by the signed synthetic lifecycle fixture modes. */
#ifdef FIXTURE_OWNED_CHILD
#include "owned_child_macos.h"
#endif

#ifdef FIXTURE_SERVICE

static bool parse_lifecycle_request(xpc_object_t request, uint64_t *operation, uint64_t *attempt) {
    xpc_object_t op = xpc_dictionary_get_value(request, "operation");
    xpc_object_t run = xpc_dictionary_get_value(request, "attempt");
    if (!op || xpc_get_type(op) != XPC_TYPE_UINT64 || !run || xpc_get_type(run) != XPC_TYPE_UINT64)
        return false;
    *operation = xpc_uint64_get_value(op);
    *attempt = xpc_uint64_get_value(run);
    const char *token = attempt_token(*attempt);
    if (!token || !has_exact_token(request, "attempt_nonce", token, sizeof FIXTURE_NONCE - 1))
        return false;
    size_t count = xpc_dictionary_get_count(request);
    if (*operation == LIFECYCLE_BEGIN) {
        xpc_object_t descriptor = xpc_dictionary_get_value(request, "granted_file");
#ifdef FIXTURE_SCOPED_FILES
        xpc_object_t output = xpc_dictionary_get_value(request, "output_file");
        return count == 6 && descriptor && xpc_get_type(descriptor) == XPC_TYPE_FD
            && output && xpc_get_type(output) == XPC_TYPE_FD;
#else
        return count == 5 && descriptor && xpc_get_type(descriptor) == XPC_TYPE_FD;
#endif
    }
    return count == 4 && (*operation == LIFECYCLE_STOP || *operation == LIFECYCLE_FINISH);
}

static bool lifecycle_service_request(xpc_connection_t peer, xpc_object_t request,
                                      struct lifecycle_state *state
#ifdef FIXTURE_OWNED_CHILD
                                      , struct owned_child *child
#endif
                                      ) {
    uint64_t operation, attempt;
    if (!parse_lifecycle_request(request, &operation, &attempt)) {
        send_request_error(peer, request, EINVAL);
        return false;
    }
    // Obtain the reply context before changing any state.
    xpc_object_t reply = xpc_dictionary_create_reply(request);
    if (!reply) return false;
    int error;
#ifdef FIXTURE_OWNED_CHILD
    pid_t child_pid = child->pid;  // Capture before exact waitpid can clear it.
#endif
    if (operation == LIFECYCLE_BEGIN) {
        int fd = xpc_dictionary_dup_fd(request, "granted_file");
#ifdef FIXTURE_SCOPED_FILES
        int output = xpc_dictionary_dup_fd(request, "output_file");
        bool exact_pair = fd >= 0 && output >= 0 && scoped_pair_attempt(fd, output) == attempt;
#else
        bool exact_pair = fd >= 0 && is_bound_read_only(fd);
#endif
        error = exact_pair ? lifecycle_begin(state, attempt, fd, FIXTURE_NONCE) : EINVAL;
        if (error && fd >= 0) close(fd);  // Begin did not take ownership.
#ifdef FIXTURE_OWNED_CHILD
#ifdef FIXTURE_SCOPED_FILES
        bool spawned = !error && owned_spawn(child, fd, output);
        // Only the single owned child's explicit duplicate survives Begin.
        // The reply never carries a descriptor, original request or path.
        bool output_released = output < 0 || close(output) == 0;
        if (!error && (!spawned || !output_released)) {
            owned_abandon(child);
#else
        if (!error && !owned_spawn(child, fd)) {
#endif
            (void)lifecycle_release(state);
            state->phase = LIFECYCLE_FAILED;
            error = EIO;
        }
        if (!error) child_pid = child->pid;
#endif
        if (!error) {
            // Only this explicit lifetime spans the two bounded request handlers.
            xpc_transaction_begin();
            // Begin already verified the first chunk. Do not pre-read the
            // second chunk as part of broadening the evidence for Begin.
            record_fd_observations(reply, fd, 0);
        }
    } else {
        bool was_running = state->phase == LIFECYCLE_RUNNING;
#ifdef FIXTURE_OWNED_CHILD
        // Generation/authentication checks precede every owned process action.
        if (was_running && state->attempt == attempt
            && !owned_terminal(child, operation == LIFECYCLE_FINISH, CHILD_LIMIT_MS)) {
            (void)lifecycle_release(state);
            state->phase = LIFECYCLE_FAILED;
            error = EIO;
        } else
#endif
        {
            error = lifecycle_end(state, attempt, operation == LIFECYCLE_FINISH, FIXTURE_NONCE);
        }
        if (was_running && state->phase != LIFECYCLE_RUNNING) xpc_transaction_end();
    }
    if (error) {
        xpc_dictionary_set_int64(reply, "request_error", error);
    } else {
        identify_peer(peer, reply);
        xpc_dictionary_set_uint64(reply, "attempt", state->attempt);
        xpc_dictionary_set_uint64(reply, "phase", state->phase);
        xpc_dictionary_set_uint64(reply, "bytes", state->bytes);
        xpc_dictionary_set_uint64(reply, "completed", state->completed);
        xpc_dictionary_set_bool(reply, "fd_closed", state->fd == -1);
#ifdef FIXTURE_OWNED_CHILD
        xpc_dictionary_set_int64(reply, "child_pid", child_pid);
        xpc_dictionary_set_uint64(reply, "child_outcome", operation);
        xpc_dictionary_set_uint64(reply, "child_trace_bytes",
                                  operation == LIFECYCLE_BEGIN ? 2 : operation == LIFECYCLE_STOP ? 0 : 1);
#endif
    }
    xpc_connection_send_message(peer, reply);
    return !error && operation == LIFECYCLE_BEGIN;
}

static void fixture_accept_peer(xpc_connection_t peer) {
    __block bool said_hello = false, owner = false;
    __block struct lifecycle_state state = {.fd = -1};
#ifdef FIXTURE_OWNED_CHILD
    __block struct owned_child child = OWNED_CHILD_EMPTY;
#endif
    xpc_connection_set_target_queue(peer, fixture_serial);
    xpc_connection_set_event_handler(peer, ^(xpc_object_t object) {
        static bool owned = false;  // These handlers share one serial queue.
        if (xpc_get_type(object) == XPC_TYPE_ERROR && owner) {
#ifdef FIXTURE_OWNED_CHILD
            owned_abandon(&child);
#endif
            if (state.phase == LIFECYCLE_RUNNING) {
                (void)lifecycle_release(&state);
                xpc_transaction_end();
            }
            _exit(0);  // Cleanup only: an interruption never produces a Stop ACK.
        }
        if (xpc_get_type(object) != XPC_TYPE_DICTIONARY) return;
        if (!has_nonce(object) || xpc_connection_get_euid(peer) != geteuid() || (owned && !owner)) {
            send_request_error(peer, object, EINVAL);
            return;
        }
        if (!said_hello) {
            if (xpc_dictionary_get_count(object) == 1) said_hello = reply_hello(peer, object);
            else send_request_error(peer, object, EINVAL);
            return;
        }
        // The wrong-pin handshake can reach the listener before OS refusal at
        // the client. Claim ownership only after a correctly bound Begin.
        @autoreleasepool {
            if (lifecycle_service_request(peer, object, &state
#ifdef FIXTURE_OWNED_CHILD
                                          , &child
#endif
                                          )) owner = owned = true;
        }
    });
    xpc_connection_resume(peer);
}

#else

static xpc_object_t lifecycle_request(uint64_t operation, uint64_t attempt, int fd) {
    const char *token = attempt_token(attempt);
    xpc_object_t request = xpc_dictionary_create(NULL, NULL, 0);
    if (!token || !request) return NULL;
    xpc_dictionary_set_string(request, "nonce", FIXTURE_NONCE);
    xpc_dictionary_set_uint64(request, "operation", operation);
    xpc_dictionary_set_uint64(request, "attempt", attempt);
    xpc_dictionary_set_string(request, "attempt_nonce", token);
    if (operation == LIFECYCLE_BEGIN) xpc_dictionary_set_fd(request, "granted_file", fd);
    return request;
}

static xpc_object_t lifecycle_send(xpc_connection_t connection, uint64_t operation,
                                   uint64_t attempt, int fd) {
    xpc_object_t request = lifecycle_request(operation, attempt, fd);
    return request ? xpc_connection_send_message_with_reply_sync(connection, request) : NULL;
}

static bool lifecycle_error(xpc_object_t reply, int expected) {
    if (!reply || xpc_get_type(reply) != XPC_TYPE_DICTIONARY || xpc_dictionary_get_count(reply) != 1)
        return false;
    xpc_object_t code = xpc_dictionary_get_value(reply, "request_error");
    return code && xpc_get_type(code) == XPC_TYPE_INT64 && xpc_int64_get_value(code) == expected;
}

static bool lifecycle_malformed(xpc_connection_t connection, int fd, bool running
#ifdef FIXTURE_SCOPED_FILES
                                , int output
#endif
                                ) {
    for (int i = 0; i < (running ? 3 : 5); ++i) {
        xpc_object_t request = lifecycle_request(running ? LIFECYCLE_STOP : LIFECYCLE_BEGIN, 1, fd);
        if (!request) return false;
        if (running) {
            if (i == 0) xpc_dictionary_set_string(request, "attempt_nonce", FIXTURE_ATTEMPT_TWO);
            if (i == 1) xpc_dictionary_set_string(request, "operation", "stop");
            if (i == 2) xpc_dictionary_set_fd(request, "granted_file", fd);
        } else {
#ifdef FIXTURE_SCOPED_FILES
            xpc_dictionary_set_fd(request, "output_file", output);
#endif
            if (i == 0) xpc_dictionary_set_string(request, "nonce", "short");
            if (i == 1) xpc_dictionary_set_int64(request, "nonce", 0);
            if (i == 2) xpc_dictionary_set_int64(request, "granted_file", 0);
            if (i == 3) xpc_dictionary_set_bool(request, "unexpected", true);
            if (i == 4) xpc_dictionary_set_int64(request, "attempt", 1);
        }
        if (!lifecycle_error(xpc_connection_send_message_with_reply_sync(connection, request), EINVAL))
            return false;
    }
    return true;
}

static bool lifecycle_reply(xpc_object_t reply, int64_t service_pid, uint64_t attempt,
                            uint64_t phase, uint64_t bytes, uint64_t completed) {
    if (!has_nonce(reply)) return false;
    bool running = phase == LIFECYCLE_RUNNING;
    // Four typed values below, fd_closed, nonce and both PIDs; Begin also
    // includes all seven original controls, repeated on the retry FD.
    size_t count = running ? 15 : 8;
#ifdef FIXTURE_OWNED_CHILD
    count += 3;
#endif
    if (xpc_dictionary_get_count(reply) != count) return false;
    static const char *const keys[] = {"attempt", "phase", "bytes", "completed"};
    const uint64_t expected[] = {attempt, phase, bytes, completed};
    for (size_t i = 0; i < sizeof keys / sizeof keys[0]; ++i) {
        xpc_object_t value = xpc_dictionary_get_value(reply, keys[i]);
        if (!value || xpc_get_type(value) != XPC_TYPE_UINT64 || xpc_uint64_get_value(value) != expected[i])
            return false;
    }
    xpc_object_t closed = xpc_dictionary_get_value(reply, "fd_closed");
    if (!closed || xpc_get_type(closed) != XPC_TYPE_BOOL || xpc_bool_get_value(closed) == running)
        return false;
    for (size_t i = 0; i < (running ? sizeof fields / sizeof fields[0] : 2); ++i) {
        xpc_object_t value = xpc_dictionary_get_value(reply, fields[i]);
        if (!value || xpc_get_type(value) != XPC_TYPE_INT64) return false;
    }
    if (xpc_dictionary_get_int64(reply, "service_pid") != service_pid
        || xpc_dictionary_get_int64(reply, "peer_pid") != getpid() || !exact_service_process(reply))
        return false;
    if (!running) return true;
    if (xpc_dictionary_get_int64(reply, "fd_read") != 0 || xpc_dictionary_get_int64(reply, "fd_write") != EBADF
        || xpc_dictionary_get_int64(reply, "private_temporary_write") != 0) return false;
    static const char *const denials[] = {"ungranted_path_read", "sibling_read", "sibling_write", "ipv4_loopback_connect"};
    for (size_t i = 0; i < sizeof denials / sizeof denials[0]; ++i) {
        int64_t code = xpc_dictionary_get_int64(reply, denials[i]);
        if (code != EACCES && code != EPERM) return false;
    }
    return true;
}

#ifdef FIXTURE_OWNED_CHILD
static bool child_reply_trace(xpc_object_t reply, uint64_t operation, pid_t expected_pid) {
    xpc_object_t pid = xpc_dictionary_get_value(reply, "child_pid");
    xpc_object_t outcome = xpc_dictionary_get_value(reply, "child_outcome");
    xpc_object_t bytes = xpc_dictionary_get_value(reply, "child_trace_bytes");
    return pid && xpc_get_type(pid) == XPC_TYPE_INT64
        && (expected_pid <= 1 || xpc_int64_get_value(pid) == expected_pid)
        && outcome && xpc_get_type(outcome) == XPC_TYPE_UINT64 && xpc_uint64_get_value(outcome) == operation
        && bytes && xpc_get_type(bytes) == XPC_TYPE_UINT64
        && xpc_uint64_get_value(bytes) == (operation == LIFECYCLE_BEGIN ? 2U : operation == LIFECYCLE_STOP ? 0U : 1U);
}
#endif

#ifdef FIXTURE_SCOPED_FILES
#include "scoped_file_host.h"
#endif

static xpc_object_t exercise_lifecycle(xpc_connection_t connection,
#ifndef FIXTURE_SCOPED_FILES
                                       int fd,
#endif
                                       int64_t service_pid, const char **failed) {
    xpc_object_t first = NULL, stopped = NULL, retry = NULL, done = NULL, result = NULL;
#ifdef FIXTURE_OWNED_CHILD
    struct child_watch a = CHILD_WATCH_EMPTY, b = CHILD_WATCH_EMPTY;
#endif
#ifdef FIXTURE_SCOPED_FILES
    struct scoped_fds left = SCOPED_FDS_EMPTY, right = SCOPED_FDS_EMPTY;
    *failed = "xpc-scoped-file-open";
    if (!scoped_open(&left, 1) || !scoped_open(&right, 2) || !scoped_checkpoint(false, false)) goto end;
    *failed = "xpc-scoped-file-controls";
    if (!lifecycle_malformed(connection, left.material, false, left.output)
        || !scoped_descriptor_controls(connection, &left, &right)
        || !scoped_checkpoint(false, false)) goto end;
    *failed = "xpc-lifecycle-begin";
    first = scoped_begin(connection, 1, &left);
#else
    if (!lifecycle_malformed(connection, fd, false)) goto end;
    *failed = "xpc-lifecycle-begin";
    first = lifecycle_send(connection, LIFECYCLE_BEGIN, 1, fd);
#endif
    if (!lifecycle_reply(first, service_pid, 1, LIFECYCLE_RUNNING, LIFECYCLE_CHUNK, 0)) goto end;
#ifdef FIXTURE_OWNED_CHILD
    *failed = "xpc-child-first-identity";
    if (!child_reply_trace(first, LIFECYCLE_BEGIN, -1) || !watch_child(&a, first, service_pid)) goto end;
#endif
#ifdef FIXTURE_SCOPED_FILES
    *failed = "xpc-scoped-file-checkpoint";
    if (!scoped_checkpoint(true, false)) goto end;
    *failed = "xpc-lifecycle-malformed";
    if (!lifecycle_malformed(connection, left.material, true, left.output)
        || !scoped_stop_with_output_rejected(connection, &left)) goto end;
#else
    *failed = "xpc-lifecycle-malformed";
    if (!lifecycle_malformed(connection, fd, true)) goto end;
#endif
    *failed = "xpc-lifecycle-stop";
#ifdef FIXTURE_OWNED_CHILD
    if (!child_watch_live(&a, service_pid)) goto end;
#endif
    stopped = lifecycle_send(connection, LIFECYCLE_STOP, 1, -1);
    if (!lifecycle_reply(stopped, service_pid, 1, LIFECYCLE_STOPPED, LIFECYCLE_CHUNK, 0)
        || !lifecycle_error(lifecycle_send(connection, LIFECYCLE_STOP, 1, -1), EALREADY)
        || !lifecycle_error(lifecycle_send(connection, LIFECYCLE_FINISH, 1, -1), EALREADY))
        goto end;
#ifdef FIXTURE_OWNED_CHILD
    *failed = "xpc-child-stop-exit-evidence";
    if (!child_reply_trace(stopped, LIFECYCLE_STOP, a.pid) || !watched_exit(&a)) goto end;
#endif
#ifdef FIXTURE_SCOPED_FILES
    *failed = "xpc-scoped-file-checkpoint";
    if (!scoped_checkpoint(true, false)) goto end;
    *failed = "xpc-lifecycle-retry";
    retry = scoped_begin(connection, 2, &right);
#else
    *failed = "xpc-lifecycle-retry";
    retry = lifecycle_send(connection, LIFECYCLE_BEGIN, 2, fd);
#endif
    if (!lifecycle_reply(retry, service_pid, 2, LIFECYCLE_RUNNING, LIFECYCLE_CHUNK, 0)) goto end;
#ifdef FIXTURE_OWNED_CHILD
    *failed = "xpc-child-retry-identity";
    if (!child_reply_trace(retry, LIFECYCLE_BEGIN, -1) || !watch_child(&b, retry, service_pid)
        || a.pid == b.pid) goto end;
#endif
    if (!lifecycle_error(lifecycle_send(connection, LIFECYCLE_STOP, 1, -1), ESTALE)
        || !lifecycle_error(lifecycle_send(connection, LIFECYCLE_FINISH, 1, -1), ESTALE))
        goto end;
#ifdef FIXTURE_OWNED_CHILD
    if (!child_watch_live(&b, service_pid)) goto end;
#endif
#ifdef FIXTURE_SCOPED_FILES
    *failed = "xpc-scoped-file-checkpoint";
    if (!scoped_checkpoint(true, true)) goto end;
#endif
    *failed = "xpc-lifecycle-finish";
    done = lifecycle_send(connection, LIFECYCLE_FINISH, 2, -1);
    if (!lifecycle_reply(done, service_pid, 2, LIFECYCLE_FINISHED, LIFECYCLE_SIZE, 1)
        || !lifecycle_error(lifecycle_send(connection, LIFECYCLE_FINISH, 2, -1), EALREADY))
        goto end;
#ifdef FIXTURE_OWNED_CHILD
    *failed = "xpc-child-finish-exit-evidence";
    if (!child_reply_trace(done, LIFECYCLE_FINISH, b.pid) || !watched_exit(&b)) goto end;
#endif
#ifdef FIXTURE_SCOPED_FILES
    *failed = "xpc-scoped-file-checkpoint";
    if (!scoped_checkpoint(true, true)) goto end;
#endif
    result = retry;  // Contains pinned identity and isolation observations, never a received FD.
end:
#ifdef FIXTURE_SCOPED_FILES
    scoped_close(&left);
    scoped_close(&right);
#endif
#ifdef FIXTURE_OWNED_CHILD
    owned_close(&a.queue);
    owned_close(&b.queue);
#endif
    return result;
}

#endif
