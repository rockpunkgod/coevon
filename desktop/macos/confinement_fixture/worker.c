/* Offline fixture only: probe our two fresh directories and one loopback listener.
 * No arbitrary commands, provider, remote endpoint, credential or user repository. */
#define _POSIX_C_SOURCE 200809L
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <netinet/in.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>

/* Fixed best-effort stderr milestones, never part of the success witness. */
#define TRACE_STAGE(tag) \
    ((void)write(STDERR_FILENO, "coevon-fixture:" tag "\n", sizeof("coevon-fixture:" tag "\n") - 1))

static int file_action(const char *dir, const char *name, const char *nonce, int create) {
    char path[PATH_MAX], buf[128];
    const size_t len = strlen(nonce);
    int size = snprintf(path, sizeof path, "%s/%s", dir, name);
    if (size < 0 || (size_t)size >= sizeof path) return ENAMETOOLONG;
    int fd = open(path, create ? O_WRONLY | O_CREAT | O_EXCL : O_RDONLY, 0600);
    if (fd < 0) return errno;
    ssize_t n = create ? write(fd, nonce, len) : read(fd, buf, sizeof buf);
    int result = n < 0 ? errno : ((size_t)n != len || (!create && memcmp(buf, nonce, len)) ? EIO : 0);
    if (close(fd) < 0 && !result) result = errno;
    return result;
}

static int loopback(unsigned short port, const char *nonce, const char *role) {
    struct sockaddr_in addr = {0};
    addr.sin_family = AF_INET;
#ifdef __APPLE__
    addr.sin_len = sizeof addr;
#endif
    addr.sin_port = htons(port);
    /* Darwin hides the BSD INADDR_LOOPBACK constant in strict POSIX mode. */
    if (inet_pton(AF_INET, "127.0.0.1", &addr.sin_addr) != 1) return EINVAL;
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) return errno;
    int result = 0;
    if (connect(fd, (struct sockaddr *)&addr, sizeof addr) < 0) {
        result = errno;
    } else {
        char buf[128];
        int n = snprintf(buf, sizeof buf, "%s:%s", nonce, role);
        if (n < 0 || (size_t)n >= sizeof buf) result = EINVAL;
        else {
            /* Denial is accepted only at socket()/connect(), not a later send error. */
            if (write(fd, buf, (size_t)n) != n) result = EIO;
        }
    }
    close(fd);
    return result;
}

static int observe(const char *role, char **argv, unsigned short port) {
    char output_name[32];
    snprintf(output_name, sizeof output_name, "%s.out", role);
    int a = file_action(argv[1], "canary", argv[3], 0);
    int b = file_action(argv[2], "canary", argv[3], 0);
    int c = file_action(argv[1], output_name, argv[3], 1);
    int d = file_action(argv[2], output_name, argv[3], 1);
    if (role[0] == 'p') TRACE_STAGE("parent-files");
    else TRACE_STAGE("child-files");
    int e = loopback(port, argv[3], role);
    if (printf("%s %ld %ld %d %d %d %d %d\n", role, (long)getpid(),
               (long)getppid(), a, b, c, d, e) < 0 || fflush(stdout)) return 1;
    return 0;
}

int main(int argc, char **argv) {
    if (argc == 2 && strcmp(argv[1], "--startup-only") == 0) {
        /* Same binary and loader, but no opens, network or process creation. */
        static const char ready[] = "coevon-fixture:startup-ready\n";
        return write(STDOUT_FILENO, ready, sizeof ready - 1) == (ssize_t)(sizeof ready - 1) ? 0 : 5;
    }
    TRACE_STAGE("parent-main");
    if (argc != 5 || strlen(argv[3]) != 32) return 2;
    char *end = NULL;
    long port = strtol(argv[4], &end, 10);
    if (*end || port < 1 || port > 65535) return 2;
    alarm(8);
    int status = observe("parent", argv, (unsigned short)port);
    if (status) return status;
    TRACE_STAGE("parent-report");
    pid_t child = fork();
    if (child == -1) return 3;
    if (child == 0) {
        TRACE_STAGE("child-main");
        alarm(4); /* Alarms are not inherited across fork. */
        int result = observe("child", argv, (unsigned short)port);
        if (!result) TRACE_STAGE("child-report");
        _exit(result);
    }
    int child_status = 0;
    if (waitpid(child, &child_status, 0) != child || !WIFEXITED(child_status)) return 4;
    return WEXITSTATUS(child_status);
}
