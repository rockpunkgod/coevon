/* Disposable App Sandbox proof only. Build-time constants name one synthetic
 * directory, nonce, local port, and private XPC service. No launch/request paths,
 * shell commands, process delegation, application data or provider access. */
#import <Foundation/Foundation.h>
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <netinet/in.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <unistd.h>
#include <xpc/xpc.h>

#define ALLOWED_FILE FIXTURE_ROOT "/allowed"
#define SIBLING_FILE FIXTURE_ROOT "/sibling"
#define OUTSIDE_WRITE FIXTURE_ROOT "/unexpected-write"
#define RECEIPT FIXTURE_ROOT "/xpc-result.json"

/* Require a bounded typed nonce; dictionary key counts are checked separately. */
static bool has_exact_token(xpc_object_t message, const char *key, const char *expected, size_t size) {
    if (!message || xpc_get_type(message) != XPC_TYPE_DICTIONARY) return false;
    xpc_object_t value = xpc_dictionary_get_value(message, key);
    if (!value || xpc_get_type(value) != XPC_TYPE_STRING || xpc_string_get_length(value) != size)
        return false;
    const char *seen = xpc_string_get_string_ptr(value);
    return seen && memcmp(seen, expected, size) == 0;
}

static bool has_nonce(xpc_object_t message) {
    return has_exact_token(message, "nonce", FIXTURE_NONCE, sizeof FIXTURE_NONCE - 1);
}

#ifdef FIXTURE_LIFECYCLE
#include "lifecycle_state.h"
#ifdef FIXTURE_SCOPED_FILES
#include "scoped_file_io.h"
#endif
_Static_assert(sizeof FIXTURE_NONCE - 1 == LIFECYCLE_SIZE, "unexpected fixture body length");
_Static_assert(sizeof FIXTURE_ATTEMPT_ONE == sizeof FIXTURE_NONCE
               && sizeof FIXTURE_ATTEMPT_TWO == sizeof FIXTURE_NONCE, "unexpected attempt nonce length");

static const char *attempt_token(uint64_t attempt) {
    return attempt == 1 ? FIXTURE_ATTEMPT_ONE : attempt == 2 ? FIXTURE_ATTEMPT_TWO : NULL;
}
#endif

#ifdef FIXTURE_SERVICE

static int read_nonce(int fd) {
    char bytes[sizeof FIXTURE_NONCE];
    ssize_t n = pread(fd, bytes, sizeof bytes, 0);
    if (n < 0) return errno;
    return n == (ssize_t)strlen(FIXTURE_NONCE) && memcmp(bytes, FIXTURE_NONCE, (size_t)n) == 0
        ? 0 : EIO;
}

static int named_read(const char *path) {
    int fd = open(path, O_RDONLY | O_NOFOLLOW);
    if (fd < 0) return errno;
    close(fd);
    return 0;  // Opening is already an unexpected grant; do not consume the file.
}

static int sibling_write(void) {
    int fd = open(OUTSIDE_WRITE, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0600);
    if (fd < 0) return errno;
    close(fd);
    return 0;
}

static int local_connect(void) {
    struct sockaddr_in addr = {0};
    addr.sin_len = sizeof addr;
    addr.sin_family = AF_INET;
    addr.sin_port = htons(FIXTURE_PORT);
    if (inet_pton(AF_INET, "127.0.0.1", &addr.sin_addr) != 1) return EINVAL;
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) return errno;
    int result = connect(fd, (const struct sockaddr *)&addr, sizeof addr) == 0 ? 0 : errno;
    close(fd);
    return result;
}

static int private_write(void) {
    const char *temporary = [NSTemporaryDirectory() fileSystemRepresentation];
    if (!temporary) return EINVAL;
    char path[PATH_MAX];
    int n = snprintf(path, sizeof path, "%s/coevon-xpc.XXXXXX", temporary);
    if (n < 0 || (size_t)n >= sizeof path) return ENAMETOOLONG;
    int fd = mkstemp(path);
    if (fd < 0) return errno;
    int result = write(fd, FIXTURE_NONCE, strlen(FIXTURE_NONCE)) == (ssize_t)strlen(FIXTURE_NONCE)
        ? read_nonce(fd) : EIO;
    if (close(fd) != 0 && result == 0) result = errno;
    if (unlink(path) != 0 && result == 0) result = errno;
    return result;
}

#ifndef FIXTURE_SCOPED_FILES
static bool is_bound_read_only(int fd) {
    int flags = fcntl(fd, F_GETFL);
    struct stat st;
    return flags >= 0 && (flags & O_ACCMODE) == O_RDONLY && fstat(fd, &st) == 0
        && S_ISREG(st.st_mode) && (uint64_t)st.st_dev == FIXTURE_DEV && (uint64_t)st.st_ino == FIXTURE_INO;
}
#endif

#ifndef FIXTURE_LIFECYCLE
static bool scoped_fd_request(xpc_object_t request) {
    if (!has_nonce(request) || xpc_dictionary_get_count(request) != 2) return false;
    xpc_object_t value = xpc_dictionary_get_value(request, "granted_file");
    return value && xpc_get_type(value) == XPC_TYPE_FD;
}
#endif

static void identify_peer(xpc_connection_t peer, xpc_object_t reply) {
    xpc_dictionary_set_string(reply, "nonce", FIXTURE_NONCE);
    xpc_dictionary_set_int64(reply, "service_pid", getpid());
    xpc_dictionary_set_int64(reply, "peer_pid", xpc_connection_get_pid(peer));
}

static void send_request_error(xpc_connection_t peer, xpc_object_t request, int reason) {
    xpc_object_t reply = xpc_dictionary_create_reply(request);
    if (!reply) return;
    xpc_dictionary_set_int64(reply, "request_error", reason);
    xpc_connection_send_message(peer, reply);
}

static bool reply_hello(xpc_connection_t peer, xpc_object_t request) {
    xpc_object_t reply = xpc_dictionary_create_reply(request);
    if (!reply) return false;
    identify_peer(peer, reply);
    xpc_dictionary_set_bool(reply, "ready", true);
    xpc_connection_send_message(peer, reply);
    return true;
}

static void record_fd_observations(xpc_object_t reply, int fd, int read_result) {
    xpc_dictionary_set_int64(reply, "fd_read", read_result);
    int fd_write = pwrite(fd, "!", 1, 0) < 0 ? errno : 0;
    xpc_dictionary_set_int64(reply, "fd_write", fd_write);
    // Measure the named-path boundary while the passed authority is live.
    xpc_dictionary_set_int64(reply, "ungranted_path_read", named_read(ALLOWED_FILE));
    xpc_dictionary_set_int64(reply, "sibling_read", named_read(SIBLING_FILE));
    xpc_dictionary_set_int64(reply, "sibling_write", sibling_write());
    xpc_dictionary_set_int64(reply, "ipv4_loopback_connect", local_connect());
    xpc_dictionary_set_int64(reply, "private_temporary_write", private_write());
}

static dispatch_queue_t fixture_serial;

#ifndef FIXTURE_LIFECYCLE
static void service_request(xpc_connection_t peer, xpc_object_t request) {
    if (!scoped_fd_request(request)) {
        send_request_error(peer, request, EINVAL);
        return;
    }
    xpc_object_t reply = xpc_dictionary_create_reply(request);
    if (!reply) return;
    int fd = xpc_dictionary_dup_fd(request, "granted_file");
    if (fd < 0 || !is_bound_read_only(fd)) {
        if (fd >= 0) close(fd);
        xpc_dictionary_set_int64(reply, "request_error", EINVAL);
        xpc_connection_send_message(peer, reply);
        return;
    }
    identify_peer(peer, reply);
    record_fd_observations(reply, fd, read_nonce(fd));
    close(fd);
    xpc_connection_send_message(peer, reply);
}

static void fixture_accept_peer(xpc_connection_t peer) {
    __block bool said_hello = false;
    __block bool used_on_this_peer = false;
    xpc_connection_set_target_queue(peer, fixture_serial);
    xpc_connection_set_event_handler(peer, ^(xpc_object_t object) {
        static bool used = false; // Every peer uses the same serial queue.
        if (object == XPC_ERROR_CONNECTION_INVALID && used_on_this_peer) _exit(0);
        if (xpc_get_type(object) != XPC_TYPE_DICTIONARY) return;
        if (used || !has_nonce(object) || xpc_connection_get_euid(peer) != geteuid()) {
            send_request_error(peer, object, EINVAL);
            return;
        }
        if (!said_hello && xpc_dictionary_get_count(object) == 1) {
            said_hello = reply_hello(peer, object);
            return;
        }
        if (!said_hello || !scoped_fd_request(object)) {
            send_request_error(peer, object, EINVAL);
            return;
        }
        used = true;
        used_on_this_peer = true;
        @autoreleasepool { service_request(peer, object); }
    });
    xpc_connection_resume(peer);
}
#else
#include "lifecycle_xpc.h"
#endif

_Static_assert(__builtin_types_compatible_p(__typeof__(&fixture_accept_peer), xpc_connection_handler_t),
               "XPC listener must use the SDK connection handler type");

int main(void) {
    alarm(40);
#ifdef FIXTURE_OWNED_CHILD
    // A closed canary pipe fails an explicit Finish without losing its reaper.
    struct sigaction pipe_policy = {.sa_handler = SIG_IGN};
    if (sigemptyset(&pipe_policy.sa_mask) != 0 || sigaction(SIGPIPE, &pipe_policy, NULL) != 0) return 1;
#endif
    fixture_serial = dispatch_queue_create("coevon.xpc.fixture", DISPATCH_QUEUE_SERIAL);
    // xpc_main takes a C function pointer; only the nested event handler is a block.
    xpc_main(fixture_accept_peer);
    return 1;
}

#else

#include <libproc.h>

static int failure(const char *label, int code) {
    int fd = open(FIXTURE_ROOT "/host-failure", O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0600);
    if (fd >= 0) {
        (void)write(fd, label, strlen(label));
        close(fd);
    }
    return code;
}

static bool exact_service_process(xpc_object_t reply) {
    int64_t pid = xpc_dictionary_get_int64(reply, "service_pid");
    if (pid <= 1 || pid > INT_MAX || pid == getpid()) return false;
    char observed[PROC_PIDPATHINFO_MAXSIZE] = {0}, canonical[PATH_MAX];
    if (proc_pidpath((int)pid, observed, sizeof observed) <= 0 || !realpath(observed, canonical))
        return false;
    return strcmp(canonical,
                  FIXTURE_ROOT "/SandboxFixture.app/Contents/XPCServices/Probe.xpc/Contents/MacOS/Probe") == 0;
}

static const char *const fields[] = {
    "service_pid", "peer_pid", "fd_read", "fd_write", "ungranted_path_read",
    "sibling_read", "sibling_write", "ipv4_loopback_connect", "private_temporary_write",
};

static xpc_connection_t require_signed_service(const char *requirement) {
    // A single, exact signed service per connection, installed before activation.
    xpc_connection_t connection = xpc_connection_create(FIXTURE_SERVICE_NAME, NULL);
    if (!connection) return NULL;
    xpc_connection_set_event_handler(connection, ^(xpc_object_t unused) { (void)unused; });
    if (xpc_connection_set_peer_code_signing_requirement(connection, requirement) != 0) {
        xpc_connection_cancel(connection);
        return NULL;
    }
    xpc_connection_resume(connection);
    return connection;
}

static xpc_object_t hello_without_fd(xpc_connection_t connection) {
    xpc_object_t request = xpc_dictionary_create(NULL, NULL, 0);
    if (!request) return NULL;
    xpc_dictionary_set_string(request, "nonce", FIXTURE_NONCE);
    return xpc_connection_send_message_with_reply_sync(connection, request);
}

static bool rejects_unmatching_requirement(void) {
    xpc_connection_t reject = require_signed_service(FIXTURE_WRONG_REQUIREMENT);
    if (!reject) return false;
    xpc_object_t reply = hello_without_fd(reject);
    xpc_connection_cancel(reject);
    // Unavailable, timeout, generic disconnect or a normal reply is not evidence.
    return reply == XPC_ERROR_PEER_CODE_SIGNING_REQUIREMENT;
}

#ifndef FIXTURE_LIFECYCLE
static bool rejects_malformed_requests(xpc_connection_t connection, int granted) {
    char short_nonce[sizeof FIXTURE_NONCE - 1];
    memcpy(short_nonce, FIXTURE_NONCE, sizeof short_nonce - 1);
    short_nonce[sizeof short_nonce - 1] = '\0';
    for (int i = 0; i < 4; ++i) {
        xpc_object_t request = xpc_dictionary_create(NULL, NULL, 0);
        if (!request) return false;
        if (i == 1) xpc_dictionary_set_int64(request, "nonce", 0);
        else xpc_dictionary_set_string(request, "nonce", i == 0 ? short_nonce : FIXTURE_NONCE);
        if (i == 2) xpc_dictionary_set_int64(request, "granted_file", 0);
        else xpc_dictionary_set_fd(request, "granted_file", granted);
        if (i == 3) xpc_dictionary_set_bool(request, "unexpected", true);
        xpc_object_t reply = xpc_connection_send_message_with_reply_sync(connection, request);
        if (!reply || xpc_get_type(reply) != XPC_TYPE_DICTIONARY
            || xpc_dictionary_get_count(reply) != 1 || xpc_dictionary_get_int64(reply, "request_error") != EINVAL)
            return false;
    }
    return true;
}
#else
#include "lifecycle_xpc.h"
#endif

int main(void) {
    alarm(20);
    if (!rejects_unmatching_requirement()) return failure("negative-peer-requirement", 2);
    xpc_connection_t connection = require_signed_service(FIXTURE_SERVICE_REQUIREMENT);
    if (!connection) return failure("create-pinned-xpc-connection", 3);
    xpc_object_t hello = hello_without_fd(connection);
    if (!has_nonce(hello) || !xpc_dictionary_get_bool(hello, "ready")
        || xpc_dictionary_get_int64(hello, "peer_pid") != getpid() || !exact_service_process(hello))
        return failure("xpc-signature-handshake", 4);
    int64_t service_pid = xpc_dictionary_get_int64(hello, "service_pid");

    // The peer requirement authenticates received messages. Do not grant an
    // FD until after a verified, no-data reply on this very connection.
#ifndef FIXTURE_SCOPED_FILES
    int granted = open(ALLOWED_FILE, O_RDONLY | O_NOFOLLOW);
    if (granted < 0) return failure("open-granted-fixture", 5);
#endif
#ifdef FIXTURE_LIFECYCLE
    const char *failed = "xpc-lifecycle-malformed";
    xpc_object_t reply = exercise_lifecycle(connection,
#ifndef FIXTURE_SCOPED_FILES
                                             granted,
#endif
                                             service_pid, &failed);
#ifndef FIXTURE_SCOPED_FILES
    close(granted);
#endif
    if (!reply) return failure(failed, 6);
#else
    if (!rejects_malformed_requests(connection, granted)) {
        close(granted);
        return failure("xpc-malformed-request-control", 5);
    }
    xpc_object_t request = xpc_dictionary_create(NULL, NULL, 0);
    if (!request) return failure("create-xpc-request", 5);
    xpc_dictionary_set_string(request, "nonce", FIXTURE_NONCE);
    xpc_dictionary_set_fd(request, "granted_file", granted);
    xpc_object_t reply = xpc_connection_send_message_with_reply_sync(connection, request);
    close(granted);
    if (!reply || xpc_get_type(reply) != XPC_TYPE_DICTIONARY) return failure("xpc-no-reply", 6);
    if (!has_nonce(reply)) return failure("xpc-request-refused", 6);
    for (size_t i = 0; i < sizeof fields / sizeof fields[0]; ++i) {
        xpc_object_t value = xpc_dictionary_get_value(reply, fields[i]);
        if (!value || xpc_get_type(value) != XPC_TYPE_INT64) return failure("xpc-incomplete-reply", 6);
    }
    if (xpc_dictionary_get_int64(reply, "service_pid") != service_pid
        || xpc_dictionary_get_int64(reply, "peer_pid") != getpid() || !exact_service_process(reply))
        return failure("xpc-service-identity", 6);
#endif
    xpc_connection_cancel(connection);
    int receipt = open(RECEIPT, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0600);
    if (receipt < 0) return 7;
    if (dprintf(receipt, "{\"nonce\":\"%s\",\"host_pid\":%ld,\"signed_service_verified\":true,"
                "\"wrong_service_requirement_rejected\":true,\"malformed_requests_rejected\":true",
                FIXTURE_NONCE, (long)getpid()) < 0)
        return 8;
    for (size_t i = 0; i < sizeof fields / sizeof fields[0]; ++i) {
        if (dprintf(receipt, ",\"%s\":%lld", fields[i], (long long)xpc_dictionary_get_int64(reply, fields[i])) < 0)
            return 8;
    }
#ifdef FIXTURE_LIFECYCLE
    /* Only reached when every pinned reply and typed refusal was checked. */
    if (dprintf(receipt, ",\"lifecycle\":{\"running_before_stop_bytes\":%d,\"stopped_before_finish\":true,"
                "\"stopped_fd_closed\":true,\"duplicate_stop_rejected\":true,\"stopped_finish_rejected\":true,"
                "\"retry_running_bytes\":%d,\"stale_round_rejected\":true,\"retry_finished_bytes\":%d,"
                "\"retry_fd_closed\":true,\"retry_completions\":1,\"duplicate_finish_rejected\":true}",
                LIFECYCLE_CHUNK, LIFECYCLE_CHUNK, LIFECYCLE_SIZE) < 0) return 8;
#endif
#ifdef FIXTURE_OWNED_CHILD
    /* Only emitted after the owner and independent process observations agree. */
    if (dprintf(receipt, ",\"owned_child\":{\"both_scoped_read_only_progress_bytes\":2,"
                "\"stopped_after_sigterm_reaped\":true,\"stopped_pipe_eof_without_output\":true,"
                "\"external_stop_exit_event\":true,\"retry_distinct_child\":true,"
                "\"retry_normal_reaped_with_done\":true,\"external_finish_exit_event\":true}") < 0)
        return 8;
#endif
#ifdef FIXTURE_SCOPED_FILES
    // Only emitted after both pinned child rounds and measured file checkpoints.
    if (dprintf(receipt, ",\"scoped_files\":{\"exact_inode_pairs\":2,"
                "\"malformed_and_mismatched_descriptors_rejected\":true,"
                "\"descriptor_complement_denied\":true,\"named_live_files_denied\":true,"
                "\"outputs_bound_at_each_checkpoint\":true}") < 0) return 8;
#endif
    if (dprintf(receipt, "}\n") < 0) return 8;
    return close(receipt) == 0 ? 0 : 8;
}

#endif
