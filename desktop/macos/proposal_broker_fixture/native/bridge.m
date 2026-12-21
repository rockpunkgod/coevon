/* Disposable public synthetic material only. The OS peer requirement checks
 * received replies, not outgoing FD confidentiality. No provider or command. */
#import <Foundation/Foundation.h>
#include <arpa/inet.h>
#include <dispatch/dispatch.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <netinet/in.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <xpc/xpc.h>
#include "wire.h"

static const struct mp_identity identities[] = MP_IDENTITIES;
static const char *const slot_tokens[] = MP_SLOT_TOKENS;
static const char *const group_tokens[] = MP_GROUP_TOKENS;

static bool uint_field(xpc_object_t d, const char *key, uint64_t *out) {
    xpc_object_t v = xpc_dictionary_get_value(d, key);
    if (!v || xpc_get_type(v) != XPC_TYPE_UINT64) return false;
    *out = xpc_uint64_get_value(v);
    return true;
}

static bool token(xpc_object_t d, const char *key, const char *value) {
    xpc_object_t found = xpc_dictionary_get_value(d, key);
    return found && xpc_get_type(found) == XPC_TYPE_STRING &&
        xpc_string_get_length(found) == strlen(value) &&
        memcmp(xpc_string_get_string_ptr(found), value, strlen(value)) == 0;
}

static bool dictionary(xpc_object_t o) { return o && xpc_get_type(o) == XPC_TYPE_DICTIONARY; }

static void tag(xpc_object_t packet, unsigned group) {
    xpc_dictionary_set_string(packet, "run", MP_RUN);
    xpc_dictionary_set_uint64(packet, "group", group);
    xpc_dictionary_set_string(packet, "session", group_tokens[group - 1]);
}

#ifdef MP_SERVICE

#import <CommonCrypto/CommonDigest.h>

static dispatch_queue_t server_queue;
static bool occupied;
static unsigned used_groups;

static bool fixed_read_denied(void) {
    int fd = open(MP_ROOT "/named-canary", O_RDONLY | O_NOFOLLOW | O_NONBLOCK);
    if (fd >= 0) {
        (void)close(fd);
        return false;
    }
    return errno == EPERM || errno == EACCES;
}

static bool fixed_write_denied(void) {
    int fd = open(MP_ROOT "/unexpected-write", O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0600);
    if (fd >= 0) {
        (void)close(fd);
        return false;
    }
    return errno == EPERM || errno == EACCES;
}

static bool local_connect_denied(void) {
    int fd = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (fd < 0) return false;
    struct sockaddr_in target = {.sin_len = sizeof target, .sin_family = AF_INET,
                                 .sin_port = htons(MP_PORT), .sin_addr = {htonl(INADDR_LOOPBACK)}};
    int n = connect(fd, (struct sockaddr *)&target, sizeof target);
    int e = errno;
    (void)close(fd);
    return n < 0 && (e == EPERM || e == EACCES);
}

static void identify(xpc_connection_t peer, xpc_object_t r, unsigned group) {
    tag(r, group);
    xpc_dictionary_set_int64(r, "service_pid", getpid());
    xpc_dictionary_set_int64(r, "peer_pid", xpc_connection_get_pid(peer));
}

static void failure(xpc_connection_t peer, xpc_object_t r, int err) {
    if (!r) return;
    xpc_dictionary_set_int64(r, "request_error", err);
    xpc_connection_send_message(peer, r);
}

static void complete_proposal(xpc_object_t r, const struct mp_data *out) {
    unsigned char sum[CC_SHA256_DIGEST_LENGTH];
    (void)CC_SHA256(MP_BASE, (CC_LONG)(sizeof MP_BASE - 1), sum);
    static const char digits[] = "0123456789abcdef";
    char hex[2 * CC_SHA256_DIGEST_LENGTH + 1] = {0};
    for (unsigned i = 0; i < CC_SHA256_DIGEST_LENGTH; i++) {
        hex[i * 2] = digits[sum[i] >> 4];
        hex[i * 2 + 1] = digits[sum[i] & 15];
    }
    char src[] = {out->source, '\0'};
    xpc_dictionary_set_string(r, "source", src);
    xpc_dictionary_set_string(r, "witness", out->witness);
    xpc_dictionary_set_string(r, "file_id", "answer");
    xpc_dictionary_set_string(r, "base_sha256", hex);
    xpc_dictionary_set_string(r, "new_content", out->source == 'A' ?
                              "reviewed synthetic proposal: A\n" : "reviewed synthetic proposal: B\n");
}

static void release_active(struct mp_state *s, bool *transaction_open) {
    if (s->fd >= 0) mp_abandon(s);
    if (*transaction_open) {
        *transaction_open = false;
        xpc_transaction_end();
    }
}

static void accept_connection(xpc_connection_t peer) {
    __block unsigned group = 0;
    __block struct mp_state state = {.fd = -1};
    __block bool owned = false, ended = false, transaction_open = false;
    xpc_connection_set_target_queue(peer, server_queue);
    xpc_connection_set_event_handler(peer, ^(xpc_object_t request) {
        @autoreleasepool {
            if (request && xpc_get_type(request) == XPC_TYPE_ERROR) {
                release_active(&state, &transaction_open);
                if (owned) occupied = owned = false;
                ended = true;
                return;
            }
            if (!dictionary(request)) return;
            xpc_object_t reply = xpc_dictionary_create_reply(request);
            if (!reply) return;
            uint64_t g, n, operation;
            const size_t count = xpc_dictionary_get_count(request);
            if (ended || xpc_connection_get_euid(peer) != geteuid() || !token(request, "run", MP_RUN) ||
                !uint_field(request, "group", &g) || g > MP_SLOTS || !mp_group_slot((unsigned)g) ||
                !token(request, "session", group_tokens[g - 1]) || (group && g != group)) {
                failure(peer, reply, EINVAL);
                return;
            }
            if (!group) {
                if (count != 3) {
                    failure(peer, reply, EINVAL);
                    return;
                }
                group = (unsigned)g;
                state = mp_group(group);
                identify(peer, reply, group);
                xpc_dictionary_set_bool(reply, "ready", true);
                xpc_connection_send_message(peer, reply);
                return;
            }
            if (!uint_field(request, "op", &operation) || !uint_field(request, "slot", &n) ||
                n == 0 || n > MP_SLOTS || !token(request, "attempt", slot_tokens[n - 1])) {
                failure(peer, reply, EINVAL);
                return;
            }
            if (operation == MP_END_GROUP) {
                if (count != 6 || !owned || n != state.last || state.slot != n ||
                    state.phase != MP_FINISHED || state.fd >= 0 || transaction_open) {
                    failure(peer, reply, EINVAL);
                    return;
                }
                occupied = owned = false;
                ended = true;
                identify(peer, reply, group);
                xpc_dictionary_set_bool(reply, "ended", true);
                xpc_connection_send_message(peer, reply);
                return;
            }
            struct mp_data body = {0};
            int error = EINVAL;
            if (operation == MP_BEGIN) {
                xpc_object_t descriptor = xpc_dictionary_get_value(request, "material_fd");
                if (count == 7 && descriptor && xpc_get_type(descriptor) == XPC_TYPE_FD &&
                    (owned || (!occupied && !(used_groups & (1U << group))))) {
                    int fd = xpc_dictionary_dup_fd(request, "material_fd");
                    error = fd < 0 ? EINVAL : mp_start(&state, (unsigned)n, fd, identities[n - 1]);
                    if (error && fd >= 0) (void)close(fd);
                    if (!error) {
                        if (pwrite(fd, "!", 1, 0) != -1 || errno != EBADF ||
                            !fixed_read_denied() || !fixed_write_denied() || !local_connect_denied()) {
                            mp_abandon(&state);
                            error = EACCES;
                        } else {
                            owned = occupied = true;
                            used_groups |= 1U << group;
                            transaction_open = true;
                            xpc_transaction_begin();
                        }
                    }
                }
            } else if (count == 6 && owned && (operation == MP_STOP || operation == MP_FINISH)) {
                error = mp_terminal(&state, (unsigned)n, (unsigned)operation, identities[n - 1], &body);
                if (state.phase != MP_RUNNING) release_active(&state, &transaction_open);
            }
            if (error) {
                failure(peer, reply, error);
                return;
            }
            identify(peer, reply, group);
            xpc_dictionary_set_uint64(reply, "slot", n);
            xpc_dictionary_set_string(reply, "attempt", slot_tokens[n - 1]);
            xpc_dictionary_set_uint64(reply, "phase", state.phase);
            xpc_dictionary_set_uint64(reply, "read_bytes",
                                      operation == MP_FINISH ? MP_FILE_LEN : MP_PREFIX_LEN);
            xpc_dictionary_set_bool(reply, "fd_closed", state.fd == -1);
            if (operation == MP_FINISH) complete_proposal(reply, &body);
            xpc_connection_send_message(peer, reply);
        }
    });
    xpc_connection_resume(peer);
}

_Static_assert(__builtin_types_compatible_p(__typeof__(&accept_connection), xpc_connection_handler_t),
               "xpc_main takes the SDK C connection callback type");

int main(void) {
    server_queue = dispatch_queue_create("coevon.manual-proposal.fixture.service", DISPATCH_QUEUE_SERIAL);
    xpc_main(accept_connection);
    return 1;
}

#else

#include <libproc.h>

static dispatch_queue_t client_queue;
static atomic_bool interrupted;

static xpc_connection_t pin(const char *requirement, bool data_channel) {
    xpc_connection_t conn = xpc_connection_create(MP_SERVICE_ID, client_queue);
    if (!conn) return NULL;
    xpc_connection_set_event_handler(conn, ^(xpc_object_t event) {
        if (data_channel && event && xpc_get_type(event) == XPC_TYPE_ERROR)
            atomic_store(&interrupted, true);
    });
    if (xpc_connection_set_peer_code_signing_requirement(conn, requirement) != 0) {
        xpc_connection_cancel(conn);
        return NULL;
    }
    xpc_connection_resume(conn);
    return conn;
}

static xpc_object_t wait_reply(xpc_connection_t conn, xpc_object_t msg, bool data_channel) {
    if (!conn || !msg || (data_channel && atomic_load(&interrupted))) return NULL;
    __block xpc_object_t reply = NULL;
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    xpc_connection_send_message_with_reply(conn, msg, client_queue, ^(xpc_object_t incoming) {
        if (data_channel && (!incoming || xpc_get_type(incoming) == XPC_TYPE_ERROR))
            atomic_store(&interrupted, true);
        reply = incoming;
        dispatch_semaphore_signal(done);
    });
    if (dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 3 * NSEC_PER_SEC)) != 0) {
        if (data_channel) atomic_store(&interrupted, true);
        xpc_connection_cancel(conn);
        return NULL;
    }
    return data_channel && atomic_load(&interrupted) ? NULL : reply;
}

static xpc_object_t request(unsigned group, unsigned slot, unsigned op) {
    xpc_object_t msg = xpc_dictionary_create(NULL, NULL, 0);
    if (!msg) return NULL;
    tag(msg, group);
    if (slot) {
        xpc_dictionary_set_uint64(msg, "op", op);
        xpc_dictionary_set_uint64(msg, "slot", slot);
        xpc_dictionary_set_string(msg, "attempt", slot_tokens[slot - 1]);
    }
    return msg;
}

static bool fields(xpc_object_t r, unsigned group, size_t count) {
    uint64_t v;
    return dictionary(r) && xpc_dictionary_get_count(r) == count && token(r, "run", MP_RUN) &&
        token(r, "session", group_tokens[group - 1]) && uint_field(r, "group", &v) && v == group;
}

static int64_t peer_process(xpc_object_t r) {
    xpc_object_t client = xpc_dictionary_get_value(r, "peer_pid");
    xpc_object_t service = xpc_dictionary_get_value(r, "service_pid");
    if (!client || !service || xpc_get_type(client) != XPC_TYPE_INT64 ||
        xpc_get_type(service) != XPC_TYPE_INT64 || xpc_int64_get_value(client) != getpid()) return 0;
    int64_t p = xpc_int64_get_value(service);
    if (p <= 1 || p > INT_MAX || p == getpid()) return 0;
    char observed[PROC_PIDPATHINFO_MAXSIZE] = {0}, canonical[PATH_MAX];
    if (proc_pidpath((int)p, observed, sizeof observed) <= 0 || !realpath(observed, canonical) ||
        strcmp(canonical, MP_ROOT "/SandboxFixture.app/Contents/XPCServices/Probe.xpc/Contents/MacOS/Probe"))
        return 0;
    return p;
}

static bool observed_bool(xpc_object_t r, const char *label, bool expected) {
    xpc_object_t v = xpc_dictionary_get_value(r, label);
    return v && xpc_get_type(v) == XPC_TYPE_BOOL && xpc_bool_get_value(v) == expected;
}

static bool expect_rejection(xpc_connection_t conn, xpc_object_t msg, int code) {
    xpc_object_t r = wait_reply(conn, msg, true);
    if (!dictionary(r) || xpc_dictionary_get_count(r) != 1) return false;
    xpc_object_t e = xpc_dictionary_get_value(r, "request_error");
    return e && xpc_get_type(e) == XPC_TYPE_INT64 && xpc_int64_get_value(e) == code;
}

static bool progress(xpc_object_t r, unsigned group, unsigned slot, unsigned expected,
                     int64_t pid) {
    uint64_t n, phase, length;
    return fields(r, group, expected == MP_FINISHED ? 15 : 10) && peer_process(r) == pid &&
        uint_field(r, "slot", &n) && n == slot && token(r, "attempt", slot_tokens[slot - 1]) &&
        uint_field(r, "phase", &phase) && phase == expected &&
        uint_field(r, "read_bytes", &length) && length == (expected == MP_FINISHED ? MP_FILE_LEN : MP_PREFIX_LEN) &&
        observed_bool(r, "fd_closed", expected != MP_RUNNING);
}

static bool send_input(xpc_connection_t conn, unsigned group, unsigned slot, int64_t pid) {
    char path[PATH_MAX];
    int n = snprintf(path, sizeof path, MP_ROOT "/slot-%u", slot);
    if (n < 0 || (size_t)n >= sizeof path) return false;
    int fd = open(path, O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK);
    if (fd < 0) return false;
    bool good = false;
    if (mp_ro_file(fd, identities[slot - 1]) && !atomic_load(&interrupted)) {
        xpc_object_t msg = request(group, slot, MP_BEGIN);
        if (msg) {
            xpc_dictionary_set_fd(msg, "material_fd", fd);
            good = progress(wait_reply(conn, msg, true), group, slot, MP_RUNNING, pid);
        }
    }
    return close(fd) == 0 && good;
}

static bool malformed_inputs(xpc_connection_t conn) {
    if (!expect_rejection(conn, request(1, 1, MP_BEGIN), EINVAL)) return false;
    xpc_object_t fake = request(1, 1, MP_BEGIN);
    if (!fake) return false;
    xpc_dictionary_set_bool(fake, "output_file", true);  /* Never attach a real write/directory FD. */
    if (!expect_rejection(conn, fake, EINVAL)) return false;
    xpc_object_t path = request(1, 1, MP_BEGIN);
    if (!path) return false;
    xpc_dictionary_set_string(path, "path", "no-path");
    if (!expect_rejection(conn, path, EINVAL)) return false;
    int fd = open(MP_ROOT "/wrong-readonly", O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK);
    if (fd < 0) return false;
    static const struct mp_identity wrong = MP_WRONG_ID;
    xpc_object_t mismatch = request(1, 1, MP_BEGIN);
    bool good = false;
    if (mismatch && mp_ro_file(fd, wrong) && !atomic_load(&interrupted)) {
        xpc_dictionary_set_fd(mismatch, "material_fd", fd);  /* Different inert public read-only file. */
        good = expect_rejection(conn, mismatch, EINVAL);
    }
    return close(fd) == 0 && good;
}

static NSString *strict_string(xpc_object_t o, const char *key, size_t length, bool hex) {
    xpc_object_t v = xpc_dictionary_get_value(o, key);
    if (!v || xpc_get_type(v) != XPC_TYPE_STRING || xpc_string_get_length(v) != length) return nil;
    const char *s = xpc_string_get_string_ptr(v);
    if (hex) for (size_t i = 0; i < length; i++) {
        char c = s[i];
        if (!((c >= '0' && c <= '9') || (c >= 'a' && c <= 'f'))) return nil;
    }
    return [[NSString alloc] initWithBytes:s length:length encoding:NSASCIIStringEncoding];
}

static NSDictionary *finish_payload(xpc_object_t r, unsigned group, unsigned slot, int64_t pid) {
    if (!progress(r, group, slot, MP_FINISHED, pid) || !token(r, "file_id", "answer")) return nil;
    const char *source = slot == 2 ? "B" : "A";
    const char *expected = slot == 2 ? "reviewed synthetic proposal: B\n" : "reviewed synthetic proposal: A\n";
    if (!token(r, "source", source) || !token(r, "new_content", expected)) return nil;
    NSString *witness = strict_string(r, "witness", MP_WITNESS_LEN, true);
    NSString *hash = strict_string(r, "base_sha256", 64, true);
    NSString *text = strict_string(r, "new_content", strlen(expected), false);
    if (!witness || !hash || !text) return nil;
    return @{@"slot": @(slot), @"source": [NSString stringWithUTF8String:source], @"witness": witness,
             @"attempt": [NSString stringWithUTF8String:slot_tokens[slot - 1]],
             @"proposal": @{@"schema": @"coevon.fixture.proposal.v1", @"file_id": @"answer",
                            @"base_sha256": hash, @"new_content": text}};
}

static bool readout(unsigned group, NSDictionary *proposal) {
    NSDictionary *evidence = @{
        @"schema": @"coevon.synthetic.manual-proposal.bridge.v1", @"run": [NSString stringWithUTF8String:MP_RUN],
        @"group": @(group),
        @"session": [NSString stringWithUTF8String:group_tokens[group - 1]], @"producer": proposal,
        @"wrong_pin_no_fd": @YES, @"pinned_peer_before_fd": @YES,
        @"read_only_input_and_live_controls": @YES, @"finish_closed_before_reply": @YES,
        // Objective-C boxes C comparisons as integers; the wire requires JSON booleans.
        @"stopped_and_stale_controls": group == 1 ? @YES : @NO
    };
    NSData *data = [NSJSONSerialization dataWithJSONObject:evidence options:0 error:NULL];
    if (!data || data.length == 0 || data.length > 4096) return false;
    char path[PATH_MAX];
    int n = snprintf(path, sizeof path, MP_ROOT "/bridge-%u.json", group);
    if (n < 0 || (size_t)n >= sizeof path) return false;
    int fd = open(path, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0600);
    if (fd < 0) return false;
    const char *raw = data.bytes;
    size_t total = data.length, written = 0;
    while (written < total) {
        ssize_t m = write(fd, raw + written, total - written);
        if (m <= 0) break;
        written += (size_t)m;
    }
    return close(fd) == 0 && written == total;
}

static int exercise(unsigned group) {
    /* Wrong pin is ALWAYS an FD-less Hello. Only public fixture data is ever
       sent later; a successful inbound Hello is not an outbound assurance. */
    xpc_connection_t wrong = pin(MP_WRONG_REQUIREMENT, false);
    xpc_object_t rejected = wrong ? wait_reply(wrong, request(group, 0, 0), false) : NULL;
    if (wrong) xpc_connection_cancel(wrong);
    if (rejected != XPC_ERROR_PEER_CODE_SIGNING_REQUIREMENT) return 3;

    xpc_connection_t conn = pin(MP_REQUIREMENT, true);
    xpc_object_t hello = conn ? wait_reply(conn, request(group, 0, 0), true) : NULL;
    int64_t pid = fields(hello, group, 6) && observed_bool(hello, "ready", true) ? peer_process(hello) : 0;
    if (!pid) return 4;
    if (group == 1) {
        if (!malformed_inputs(conn) || !send_input(conn, group, 1, pid)) return 5;
        xpc_object_t wrong_attempt = request(group, 1, MP_STOP);
        if (!wrong_attempt) return 5;
        xpc_dictionary_set_string(wrong_attempt, "attempt", MP_WRONG_TOKEN);
        xpc_object_t extra = request(group, 1, MP_STOP);
        if (!extra) return 5;
        xpc_dictionary_set_bool(extra, "material_fd", false);
        if (!expect_rejection(conn, wrong_attempt, EINVAL) || !expect_rejection(conn, extra, EINVAL) ||
            !progress(wait_reply(conn, request(group, 1, MP_STOP), true), group, 1, MP_STOPPED, pid) ||
            !expect_rejection(conn, request(group, 1, MP_STOP), EALREADY) ||
            !expect_rejection(conn, request(group, 1, MP_FINISH), EALREADY)) return 5;
    }
    const unsigned last = group == 1 ? 2 : group;
    if (!send_input(conn, group, last, pid)) return 5;
    if (group == 1 && (!expect_rejection(conn, request(group, 1, MP_STOP), ESTALE) ||
                       !expect_rejection(conn, request(group, 1, MP_FINISH), ESTALE))) return 5;
    NSDictionary *p = finish_payload(wait_reply(conn, request(group, last, MP_FINISH), true), group, last, pid);
    if (!p || !expect_rejection(conn, request(group, last, MP_FINISH), EALREADY)) return 6;
    xpc_object_t end = wait_reply(conn, request(group, last, MP_END_GROUP), true);
    if (!fields(end, group, 6) || !observed_bool(end, "ended", true) || peer_process(end) != pid ||
        atomic_load(&interrupted)) return 6;
    /* Inspect observed state on the callback queue once terminal evidence
       arrives. XPC makes no ordering promise for any as-yet-undelivered
       event versus a reply. This public-data connection is never reused. */
    __block bool completed = false;
    dispatch_sync(client_queue, ^{ completed = !atomic_load(&interrupted); });
    xpc_connection_cancel(conn);
    return completed && readout(group, p) ? 0 : 7;
}

static void record_stale_group_entry(unsigned group) {
    if (group != 4) return;
    // Best-effort only; this file is never used to accept a proposal.
    char stamp[67];
    int size = snprintf(stamp, sizeof stamp, "%s:%s\n", MP_RUN, group_tokens[group - 1]);
    if (size != (int)sizeof stamp - 1) return;
    int fd = open(MP_ROOT "/entered-4", O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0600);
    if (fd >= 0) {
        (void)write(fd, stamp, (size_t)size);
        (void)close(fd);
    }
}

#if defined(MP_DIAGNOSTIC_GROUP3_ATEXIT) && MP_DIAGNOSTIC_GROUP3_ATEXIT == 1
static void diagnostic_group3_atexit(void) {
    char stamp[160];
    int size = snprintf(stamp, sizeof stamp, "coevon-group3-atexit-v1:3:%s:%s:3:%s\n",
                        MP_RUN, group_tokens[2], slot_tokens[2]);
    if (size <= 0 || (size_t)size >= sizeof stamp) return;
    int fd = open(MP_ROOT "/group3-atexit", O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0600);
    if (fd < 0) return;
    (void)write(fd, stamp, (size_t)size);
    (void)close(fd);
}
#endif

#if defined(MP_DIAGNOSTIC_BACKGROUND_APPKIT) && MP_DIAGNOSTIC_BACKGROUND_APPKIT == 1
#import <AppKit/AppKit.h>

// Only the separately built B host has an AppKit lifecycle. LSBackgroundOnly
// is unchanged. No windows, input synthesis, new entitlements or launch path.
@interface MPBackgroundDelegate : NSObject <NSApplicationDelegate>
@property(nonatomic, copy) int (^exerciseBlock)(void);
@property(nonatomic) BOOL began;
@property(nonatomic) BOOL completed;
@end

@implementation MPBackgroundDelegate
- (void)applicationDidFinishLaunching:(NSNotification *)note {
    if (note.object != NSApp || ![NSThread isMainThread] || self.began) exit(2);
    self.began = YES;
    // Defer until the launch callback has returned. Keep the main event loop
    // available to LaunchServices while the unchanged synchronous exercise runs.
    dispatch_async(dispatch_get_main_queue(), ^{
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
            @autoreleasepool {
                const int status = self.exerciseBlock();
                if (status != 0) exit(status);  // terminate: is not an exit-code transport.
                dispatch_async(dispatch_get_main_queue(), ^{
                    self.completed = YES;
                    [NSApp terminate:nil];
                });
            }
        });
    });
}

- (NSApplicationTerminateReply)applicationShouldTerminate:(NSApplication *)sender {
    return sender == NSApp && self.completed ? NSTerminateNow : NSTerminateCancel;
}
@end

static int run_background_lifecycle(int (^exerciseBlock)(void)) {
    NSApplication *app = [NSApplication sharedApplication];
    // NSApplication.delegate is not the owner: survive the whole event loop.
    MPBackgroundDelegate *delegate __attribute__((objc_precise_lifetime)) = [MPBackgroundDelegate new];
    delegate.exerciseBlock = exerciseBlock;
    app.delegate = delegate;
    [app run];
    return 2;  // Unexpected run-loop return is never success.
}
#endif

int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc != 3 || strcmp(argv[1], "--group") != 0 ||
            strlen(argv[2]) != 1 || argv[2][0] < '1' ||
            !mp_group_slot((unsigned)(argv[2][0] - '0'))) return 2;
        alarm(35);
        unsigned group = (unsigned)(argv[2][0] - '0');
        record_stale_group_entry(group);
        client_queue = dispatch_queue_create("coevon.manual-proposal.fixture.client", DISPATCH_QUEUE_SERIAL);
        atomic_init(&interrupted, false);
#if defined(MP_DIAGNOSTIC_BACKGROUND_APPKIT) && MP_DIAGNOSTIC_BACKGROUND_APPKIT == 1
        return run_background_lifecycle(^int{
#endif
        int result = exercise(group);
#if defined(MP_DIAGNOSTIC_GROUP3_ATEXIT) && MP_DIAGNOSTIC_GROUP3_ATEXIT == 1
        // Only the intentionally separate signed diagnostic build adds this.
        // It records the callback, never the kernel's process exit outcome.
        if (group == 3 && result == 0)
            (void)atexit(diagnostic_group3_atexit);
#endif
        if (result != 0) {
            char path[PATH_MAX];
            int n = snprintf(path, sizeof path, MP_ROOT "/failure-%u", group);
            if (n > 0 && (size_t)n < sizeof path && result >= 3 && result <= 7) {
                int fd = open(path, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0600);
                if (fd >= 0) {
                    unsigned char stage = (unsigned char)('0' + result);
                    (void)write(fd, &stage, 1);
                    (void)close(fd);
                }
            }
        }
        return result;
#if defined(MP_DIAGNOSTIC_BACKGROUND_APPKIT) && MP_DIAGNOSTIC_BACKGROUND_APPKIT == 1
        });
#endif
    }
}
#endif
