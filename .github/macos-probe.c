#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <signal.h>
#include <sys/wait.h>
#include <fcntl.h>
extern char **environ;
int responsibility_spawnattrs_setdisclaim(posix_spawnattr_t *, int);
pid_t responsibility_get_pid_responsible_for_pid(pid_t);
static pid_t start(char *const argv[]) {
  pid_t p = fork();
  if (p) return p;
  setpgid(0, 0);
  posix_spawnattr_t a; posix_spawnattr_init(&a); posix_spawnattr_setflags(&a, POSIX_SPAWN_SETEXEC);
  int d = responsibility_spawnattrs_setdisclaim(&a, 1);
  int r = posix_spawnp(0, argv[0], 0, &a, argv, environ);
  fprintf(stderr, "failed %d %d\n", d, r); _exit(9);
}
static pid_t helper(void) { for (int i = 0; i < 200; i++) { FILE *f = fopen("/tmp/helper.pid", "r"); int p = 0; if (f) { if (fscanf(f, "%d", &p) != 1) p = 0; fclose(f); } if (p) return p; usleep(20000); } return 0; }
#define R(x) responsibility_get_pid_responsible_for_pid(x)
int main(void) {
  setvbuf(stdout, 0, _IONBF, 0);
  printf("self %d responsible %d parent %d of parent %d\n", getpid(), R(getpid()), getppid(), R(getppid()));
  for (int mode = 0; mode < 2; mode++) {
    unlink("/tmp/helper.pid");
    char *argv[] = {"/bin/bash", "-c", mode ? "bash -c 'set -m; ( ( echo $BASHPID; sh -c \"echo \\$PPID > /tmp/helper.pid; sleep 8\" ) >/dev/null 2>&1 & )'; sleep 0.5" : "bash -c 'set -m; ( ( sh -c \"echo \\$PPID > /tmp/helper.pid; sleep 8\"; true ) >/dev/null 2>&1 & )'; sleep 30", 0};
    pid_t p = start(argv);
    pid_t h = helper();
    printf("mode %d program %d responsible %d helper %d responsible %d\n", mode, p, R(p), h, R(h));
    if (!mode) kill(p, SIGKILL);
    siginfo_t s; memset(&s, 0, sizeof s);
    waitid(P_PID, p, &s, WEXITED | WNOWAIT);
    printf(" zombie: helper %d responsible %d\n", h, R(h));
    usleep(300000);
    printf(" zombie later: helper responsible %d\n", R(h));
    int st; waitpid(p, &st, 0);
    printf(" reaped: helper responsible %d alive %d\n", R(h), kill(h, 0));
    kill(h, SIGKILL);
  }
  // the parent of the program is the one that stays: disclaim an anchor, let it start the program
  unlink("/tmp/helper.pid");
  char *argv[] = {"/bin/sh", "-c", "\"$@\"; echo ended $? >&2; sleep 5", "sh", "/bin/bash", "-c", "bash -c 'set -m; ( ( sh -c \"echo \\$PPID > /tmp/helper.pid; sleep 8\"; true ) >/dev/null 2>&1 & )'; sleep 0.3", 0};
  pid_t p = start(argv); pid_t h = helper(); sleep(1);
  printf("anchor %d helper %d responsible %d\n", p, h, R(h));
  kill(p, SIGKILL); kill(h, SIGKILL);
  return 0;
}
