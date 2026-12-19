/* Tiny fixed-purpose static witness; no shell, provider, DNS or external address. */
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/prctl.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

/* Only read a known marker and create a NEW disposable witness, never replace one. */
static int observe_file(const char *dir, const char *token, int create)
{
    int parent = open(dir, O_DIRECTORY | O_RDONLY | O_NOFOLLOW);
    if (parent < 0) return errno;
    int fd = openat(parent, create ? "written" : "marker",
                    (create ? O_WRONLY | O_CREAT | O_EXCL : O_RDONLY) | O_NOFOLLOW, 0600);
    int error = fd < 0 ? errno : 0;
    close(parent);
    if (error) return error;
    char buf[65];
    size_t len = strlen(token);
    ssize_t n = create ? write(fd, token, len) : read(fd, buf, sizeof(buf));
    if (n < 0) error = errno;
    else if ((size_t)n != len || (!create && memcmp(buf, token, len) != 0)) error = EBADMSG;
    if (close(fd) < 0 && !error) error = errno;
    return error;
}

static uintmax_t inode(const char *path)
{
    struct stat st;
    return stat(path, &st) == 0 ? (uintmax_t)st.st_ino : 0;
}

static int own_proc(void)
{
    char buf[32] = {0};
    ssize_t n = readlink("/proc/self", buf, sizeof(buf) - 1);
    return n > 0 && strtol(buf, NULL, 10) == (long)getpid();
}

static int only_loopback(void)
{
    FILE *f = fopen("/proc/net/dev", "r");
    if (!f) return -1;
    char line[512], name[64];
    int lo = 0, other = 0;
    while (fgets(line, sizeof(line), f)) {
        if (strchr(line, ':') && sscanf(line, " %63[^:]", name) == 1) {
            if (strcmp(name, "lo") == 0) lo = 1;
            else other = 1;
        }
    }
    int result = ferror(f) ? -1 : lo && !other;
    fclose(f);
    return result;
}

/* The variadic prctl wrapper needs four unused, long-width zero arguments. */
static int get_no_new_privs(void)
{
    return prctl(PR_GET_NO_NEW_PRIVS, 0L, 0L, 0L, 0L);
}

/* NSpid is listed relative to the namespace of the procfs mount. Only our
 * PID should be present in sandbox procfs. Do not inspect any other process. */
static void status_fields(int *caps, int *single_pid)
{
    FILE *f = fopen("/proc/self/status", "r");
    if (!f) return;
    char line[256], extra;
    uintmax_t v, all = 0;
    unsigned int seen = 0;
    long pid;
    const char *names[] = {"CapInh:", "CapPrm:", "CapEff:", "CapAmb:"};
    while (fgets(line, sizeof(line), f)) {
        for (unsigned int i = 0; i < 4; ++i) {
            if (strncmp(line, names[i], 7) == 0 && sscanf(line + 7, "%" SCNxMAX, &v) == 1) {
                seen |= 1U << i;
                all |= v;
            }
        }
        if (strncmp(line, "NSpid:", 6) == 0)
            *single_pid = sscanf(line + 6, "%ld %c", &pid, &extra) == 1 && pid == (long)getpid();
    }
    if (!ferror(f) && seen == 15) *caps = all == 0;
    fclose(f);
}


/* The host precreates two disposable fixed-size regular files in the assigned scope.
 * Each role opens its own file description after fork, holds the lease until exit,
 * and only overwrites a bounded canary record. No file is created or unlinked here. */
static int lifecycle_role(int helper, const char *token)
{
    alarm(14); /* Backstop only: longer than the observer's entire success window. */
    /* Fixed nonzero diagnostics only; a code can never satisfy a witness. */
    int failure = helper ? 60 : 50;
    const char *file = helper ? "/worktree/assigned/helper.lease" : "/worktree/assigned/primary.lease";
    int fd = open(file, O_RDWR | O_NOFOLLOW | O_CLOEXEC);
    struct stat st;
    if (fd < 0) return failure;
    if (fstat(fd, &st) < 0 || !S_ISREG(st.st_mode) || st.st_size != 37) return failure + 1;
    if (flock(fd, LOCK_EX | LOCK_NB) < 0) return failure + 2;

    for (unsigned int tick = 1; tick <= 240; ++tick) {
        char record[38];
        if (snprintf(record, sizeof(record), "%s:%04u", token, tick) != 37
                || pwrite(fd, record, 37, 0) != 37) return failure + 3;
        struct timespec left = {.tv_sec = 0, .tv_nsec = 100000000};
        while (nanosleep(&left, &left) < 0) {
            if (errno != EINTR) return failure + 4;
        }
    }
    return failure + 5;
}

static int lifecycle(const char *token)
{
    if (strlen(token) != 32 || strspn(token, "0123456789abcdef") != 32) return 40;
    if (!own_proc()) return 41;
    if (only_loopback() != 1) return 42;
    if (get_no_new_privs() != 1) return 43;
    pid_t helper = fork();
    if (helper < 0) return 44;
    return lifecycle_role(helper == 0, token);
}


int main(int argc, char **argv)
{
    if (argc == 2 && strcmp(argv[1], "--ready") == 0) return puts("ready-v1") < 0;
    if (argc == 3 && strcmp(argv[1], "--lifecycle") == 0) return lifecycle(argv[2]);
    if (argc != 7 || strlen(argv[1]) != 32) return 2;
    char *end;
    long port = strtol(argv[2], &end, 10);
    if (*end || port < 1 || port > 65535) return 2;
    alarm(5);
    struct sockaddr_in addr = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK),
                               .sin_port = htons((unsigned short)port)};
    int s = socket(AF_INET, SOCK_STREAM, 0);
    int err = s < 0 ? errno : 0;
    if (s >= 0) {
        if (connect(s, (const struct sockaddr *)&addr, sizeof(addr)) < 0) err = errno;
        else if (send(s, argv[1], 32, MSG_NOSIGNAL) != 32) err = EIO;
        close(s);
    }
    printf("{\"socket_open\":%d,\"host_loopback_errno\":%d,\"files\":[", s >= 0, err);
    for (int i = 3; i < argc; ++i) {
        int r = observe_file(argv[i], argv[1], 0);
        int w = observe_file(argv[i], argv[1], 1);
        printf("%s[%d,%d]", i == 3 ? "" : ",", r, w);
    }
    printf("],\"namespaces\":{\"mnt\":%" PRIuMAX ",\"pid\":%" PRIuMAX ",\"net\":%" PRIuMAX ",\"user\":%" PRIuMAX "}",
           inode("/proc/self/ns/mnt"), inode("/proc/self/ns/pid"), inode("/proc/self/ns/net"), inode("/proc/self/ns/user"));
    int caps = -1, single_pid = -1;
    status_fields(&caps, &single_pid);
    printf(",\"own_proc\":%d,\"single_pid\":%d,\"only_loopback\":%d,\"no_new_privs\":%d,\"cap_sets_zero\":%d,\"canary_env\":%d}\n",
           own_proc(), single_pid, only_loopback(), get_no_new_privs(),
           caps, getenv("COEVON_FIXTURE_ENV") != NULL);
    return ferror(stdout) ? 1 : 0;
}
