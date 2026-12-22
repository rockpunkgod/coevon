#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <signal.h>
#include <sys/wait.h>
#include <fcntl.h>
#include <libproc.h>
extern char **environ;
int responsibility_spawnattrs_setdisclaim(posix_spawnattr_t *, int);
pid_t responsibility_get_pid_responsible_for_pid(pid_t);
#define R(x) responsibility_get_pid_responsible_for_pid(x)
struct uniq { uint8_t uuid[16]; uint64_t id, parent; int32_t ver, origver; uint64_t r[2]; };
static void show(const char *when) {
  static pid_t pids[32768];
  int n = proc_listallpids(pids, sizeof pids);
  printf("  %s\n", when);
  for (int i = 0; i < n; i++) {
    char path[4096] = "";
    proc_name(pids[i], path, sizeof path);
    if (strncmp(path, "cv", 2) && pids[i] != -1) continue;
    struct uniq u; memset(&u, 0, sizeof u);
    int got = proc_pidinfo(pids[i], 17, 0, &u, sizeof u);
    struct proc_bsdinfo b; memset(&b, 0, sizeof b);
    int g2 = proc_pidinfo(pids[i], PROC_PIDTBSDINFO, 0, &b, sizeof b);
    printf("    %s pid %d responsible %d ppid %d pgid %d uniq %d: %llu parent %llu (bsd %d)\n", path, pids[i], R(pids[i]), b.pbi_ppid, b.pbi_pgid, got, u.id, u.parent, g2);
  }
}
/* cvprog MODE: starts a helper that leaves, then waits */
static int prog(char **argv) {
  char me[4096]; strcpy(me, argv[0]); char *s = strrchr(me, '/'); strcpy(s + 1, "cvhelper");
  char *a[] = {me, "helper", 0}; pid_t p;
  if (!strcmp(argv[1], "spawn")) posix_spawn(&p, me, 0, 0, a, environ);
  else if (!(p = fork())) { setsid(); if (!fork()) execv(me, a); _exit(0); }
  sleep(20); return 0;
}
int main(int argc, char **argv) {
  setvbuf(stdout, 0, _IONBF, 0);
  if (argc > 1 && !strcmp(argv[1], "helper")) { sleep(20); return 0; }
  if (argc > 1) return prog(argv);
  const char *anchors[] = {"/bin/sh", "/tmp/cv/cvsh"};
  const char *modes[] = {"spawn", "fork"};
  for (int a = 0; a < 2; a++) for (int m = 0; m < 2; m++) {
    printf("anchor %s, helper by %s\n", anchors[a], modes[m]);
    pid_t p = fork();
    if (!p) {
      setpgid(0, 0);
      posix_spawnattr_t at; posix_spawnattr_init(&at); posix_spawnattr_setflags(&at, POSIX_SPAWN_SETEXEC);
      responsibility_spawnattrs_setdisclaim(&at, 1);
      char *v[] = {(char *)anchors[a], "-c", "\"$@\"; while :; do kill -STOP $$; done", "sh", "/tmp/cv/cvprog", (char *)modes[m], 0};
      posix_spawn(0, anchors[a], 0, &at, v, environ); _exit(9);
    }
    usleep(700000);
    printf("  anchor %d responsible %d\n", p, R(p));
    show("running");
    kill(p, SIGSTOP); usleep(100000);
    show("anchor stopped");
    system("pkill -9 cvprog"); usleep(200000);
    show("program killed, anchor stopped");
    kill(p, SIGCONT); usleep(200000);
    show("program reaped");
    kill(p, SIGKILL); waitpid(p, 0, 0); system("pkill -9 cvhelper"); usleep(200000);
  }
  return 0;
}
