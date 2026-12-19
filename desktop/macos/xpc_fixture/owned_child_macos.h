/* Private to the opt-in signed macOS fixture. */
#define OWNED_CANARY_PATH FIXTURE_ROOT "/SandboxFixture.app/Contents/XPCServices/Probe.xpc/Contents/MacOS/OwnedCanary"
#include "owned_child_io.h"

#ifdef FIXTURE_SERVICE
#include <spawn.h>

static bool owned_spawn(struct owned_child *child, int canary
#ifdef FIXTURE_SCOPED_FILES
                        , int output
#endif
                        ) {
    if (child->pid > 1) return false;
#ifdef FIXTURE_SCOPED_FILES
    enum { FIRST_SOURCE = SCOPE_OUTPUT_FD + 1 };
    int from[4] = {-1, -1, -1, -1};
#else
    enum { FIRST_SOURCE = CHILD_CANARY_FD + 1 };
    int from[3] = {-1, -1, -1};
#endif
    int cmd[2] = {-1, -1}, echo[2] = {-1, -1};
    posix_spawn_file_actions_t actions;
    posix_spawnattr_t attrs;
    bool action_ready = false, attr_ready = false;
    pid_t pid = -1;
    if (pipe(cmd) != 0 || pipe(echo) != 0) goto done;
    // Keep source FDs above every target; fewer or more inherited FDs are
    // never a fallback. The path, executable name and environment are fixed.
    from[0] = fcntl(cmd[0], F_DUPFD_CLOEXEC, FIRST_SOURCE);
    from[1] = fcntl(echo[1], F_DUPFD_CLOEXEC, FIRST_SOURCE);
    from[2] = fcntl(canary, F_DUPFD_CLOEXEC, FIRST_SOURCE);
#ifdef FIXTURE_SCOPED_FILES
    from[3] = fcntl(output, F_DUPFD_CLOEXEC, FIRST_SOURCE);
#endif
    for (size_t i = 0; i < sizeof from / sizeof from[0]; ++i)
        if (from[i] < 0) goto done;
    action_ready = posix_spawn_file_actions_init(&actions) == 0;
    attr_ready = posix_spawnattr_init(&attrs) == 0;
    if (!action_ready || !attr_ready) goto done;
    if (posix_spawn_file_actions_adddup2(&actions, from[0], STDIN_FILENO)
        || posix_spawn_file_actions_adddup2(&actions, from[1], STDOUT_FILENO)
        || posix_spawn_file_actions_adddup2(&actions, from[2], CHILD_CANARY_FD)
#ifdef FIXTURE_SCOPED_FILES
        || posix_spawn_file_actions_adddup2(&actions, from[3], SCOPE_OUTPUT_FD)
#endif
        )
        goto done;
    sigset_t mask, defaults;
    if (sigemptyset(&mask) != 0 || sigemptyset(&defaults) != 0
        || sigaddset(&defaults, SIGTERM) != 0 || sigaddset(&defaults, SIGALRM) != 0
        || posix_spawnattr_setsigmask(&attrs, &mask)
        || posix_spawnattr_setsigdefault(&attrs, &defaults)
        || posix_spawnattr_setflags(&attrs, POSIX_SPAWN_CLOEXEC_DEFAULT
                                          | POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETSIGDEF))
        goto done;
    char program[] = "OwnedCanary", locale[] = "LC_ALL=C";
    char *const argv[] = {program, NULL}, *const envp[] = {locale, NULL};
    if (posix_spawn(&pid, OWNED_CANARY_PATH, &actions, &attrs, argv, envp) != 0) pid = -1;

done:
    if (action_ready) (void)posix_spawn_file_actions_destroy(&actions);
    if (attr_ready) (void)posix_spawnattr_destroy(&attrs);
    for (size_t i = 0; i < sizeof from / sizeof from[0]; ++i) owned_close(&from[i]);
    owned_close(&cmd[0]);
    owned_close(&echo[1]);
    if (pid <= 1) {
        owned_close(&cmd[1]);
        owned_close(&echo[0]);
        return false;
    }
    *child = (struct owned_child){.pid = pid, .command = cmd[1], .evidence = echo[0]};
    if (owned_trace(child->evidence, CHILD_PROGRESS, sizeof CHILD_PROGRESS - 1, false, CHILD_LIMIT_MS)
        && owned_live(child)) return true;
    owned_abandon(child);
    return false;
}

#else
#include <sys/event.h>
#include <sys/proc_info.h>

struct child_watch { pid_t pid; int queue; uint64_t seconds, micros; };
#define CHILD_WATCH_EMPTY { .pid = -1, .queue = -1 }

static bool exact_child_process(pid_t child, int64_t parent, struct proc_bsdinfo *seen) {
    if (child <= 1 || child == getpid() || child == parent) return false;
    struct proc_bsdinfo info = {0};
    char source[PROC_PIDPATHINFO_MAXSIZE] = {0}, canonical[PATH_MAX];
    if (proc_pidinfo(child, PROC_PIDTBSDINFO, 0, &info, (int)sizeof info) != (int)sizeof info
        || info.pbi_pid != (uint32_t)child || info.pbi_ppid != (uint32_t)parent || info.pbi_uid != geteuid()
        || (info.pbi_flags & PROC_FLAG_INEXIT) != 0 || !info.pbi_start_tvsec || info.pbi_start_tvusec >= 1000000
        || proc_pidpath(child, source, sizeof source) <= 0 || !realpath(source, canonical)
        || strcmp(canonical, OWNED_CANARY_PATH) != 0)
        return false;
    *seen = info;
    return true;
}

static bool child_watch_live(const struct child_watch *watch, int64_t service_pid) {
    struct kevent event;
    const struct timespec now = {0};
    struct proc_bsdinfo info;
    return exact_child_process(watch->pid, service_pid, &info)
        && info.pbi_start_tvsec == watch->seconds && info.pbi_start_tvusec == watch->micros
        && kevent(watch->queue, NULL, 0, &event, 1, &now) == 0;
}

static bool watch_child(struct child_watch *watch, xpc_object_t reply, int64_t service_pid) {
    xpc_object_t raw = xpc_dictionary_get_value(reply, "child_pid");
    int64_t pid = raw && xpc_get_type(raw) == XPC_TYPE_INT64 ? xpc_int64_get_value(raw) : -1;
    struct proc_bsdinfo info;
    if (pid <= 1 || pid > INT_MAX || !exact_child_process((pid_t)pid, service_pid, &info)) return false;
    watch->pid = (pid_t)pid;
    watch->seconds = info.pbi_start_tvsec;
    watch->micros = info.pbi_start_tvusec;
    watch->queue = kqueue();
    if (watch->queue < 0) return false;
    struct kevent change;
    EV_SET(&change, (uintptr_t)pid, EVFILT_PROC, EV_ADD | EV_ENABLE | EV_ONESHOT, NOTE_EXIT, 0, NULL);
    // Synchronous registration while the process is known alive. Missing or
    // errored event support never falls back to PID existence or the XPC ACK.
    return kevent(watch->queue, &change, 1, NULL, 0, NULL) == 0 && child_watch_live(watch, service_pid);
}

static bool watched_exit(struct child_watch *watch) {
    struct kevent event;
    const struct timespec wait = { .tv_sec = 2 };
    int n = kevent(watch->queue, NULL, 0, &event, 1, &wait);
    owned_close(&watch->queue);
    return n == 1 && !(event.flags & EV_ERROR) && event.ident == (uintptr_t)watch->pid
        && event.filter == EVFILT_PROC && (event.fflags & NOTE_EXIT) != 0;
}

#endif
