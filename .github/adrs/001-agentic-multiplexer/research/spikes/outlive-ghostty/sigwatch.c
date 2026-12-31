// A tiny stand-in for the ph daemon: it leaves its terminal in one of several
// ways, then logs every signal it gets and who sent it, and goes on.
//   sigwatch start plain|disclaim LOG NAME SECS GHOSTTY_PID   leave as ph does (setsid, fork), with or without disclaiming
//   sigwatch run LOG NAME SECS GHOSTTY_PID                    be the daemon here (what launchd starts)
//   sigwatch detach LOG NAME SECS GHOSTTY_PID                 started by launchd: fork out of the job, then as run
//   sigwatch leave PROGRAM ARG...                             started by launchd: fork out of the job, then be PROGRAM
//   sigwatch info PID...                                      responsible pid and coalitions of others
//   sigwatch tcc                                              what this process may read, asked without a prompt
#include <CoreFoundation/CoreFoundation.h>
#include <dlfcn.h>
#include <errno.h>
#include <libproc.h>
#include <signal.h>
#include <spawn.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/event.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <unistd.h>
extern char **environ;

static FILE *out;
static const char *name = "-";
static void say(const char *f, ...) {
    struct timeval t; gettimeofday(&t, 0);
    struct tm m; localtime_r(&t.tv_sec, &m);
    char b[1024]; va_list a; va_start(a, f); vsnprintf(b, sizeof b, f, a); va_end(a);
    fprintf(out, "%02d:%02d:%02d.%03d %-16s %s\n", m.tm_hour, m.tm_min, m.tm_sec, (int)t.tv_usec / 1000, name, b);
    fflush(out);
}
static pid_t responsible(pid_t p) {
    pid_t (*f)(pid_t) = dlsym(RTLD_DEFAULT, "responsibility_get_pid_responsible_for_pid");
    return f ? f(p) : -2;
}
// PROC_PIDCOALITIONINFO of XNU's bsd/sys/proc_info_private.h: resource and jetsam coalition.
struct coal { uint64_t id[2], reserved[3]; };
static void about(pid_t p) {
    struct coal c = {0};
    int n = proc_pidinfo(p, 20, 0, &c, sizeof c);
    char path[PROC_PIDPATHINFO_MAXSIZE] = "?"; proc_pidpath(p, path, sizeof path);
    struct proc_bsdinfo b = {0}; proc_pidinfo(p, PROC_PIDTBSDINFO, 0, &b, sizeof b);
    say("pid=%d ppid=%d pgid=%d sid=%d responsible=%d coalition=%lld/%lld%s %s", p, b.pbi_ppid, b.pbi_pgid, getsid(p), responsible(p), c.id[0], c.id[1], n <= 0 ? " (unreadable)" : "", path);
}
static int pipefd[2];
static void got(int s, siginfo_t *i, void *u) { (void)s; (void)u; int e = errno; write(pipefd[1], i, sizeof *i); errno = e; }

static void tcc(void) {
    void *h = dlopen("/System/Library/PrivateFrameworks/TCC.framework/TCC", RTLD_NOW);
    int (*pre)(CFStringRef, CFDictionaryRef) = h ? dlsym(h, "TCCAccessPreflight") : 0;
    if (!pre) { say("tcc: no TCCAccessPreflight"); return; }
    const char *s[] = {"kTCCServiceSystemPolicyAllFiles", "kTCCServiceSystemPolicyDocumentsFolder", "kTCCServiceSystemPolicyDesktopFolder", "kTCCServiceSystemPolicyDownloadsFolder"};
    for (int i = 0; i < 4; i++) {
        CFStringRef k = CFStringCreateWithCString(0, s[i], kCFStringEncodingUTF8);
        int r = pre(k, 0);
        say("tcc: %s = %d (%s)", s[i], r, r == 0 ? "granted" : r == 1 ? "denied" : "not decided");
    }
}
static pid_t spawn_self(char *const av[], int disclaim, short flags) {
    posix_spawnattr_t a; posix_spawnattr_init(&a); posix_spawnattr_setflags(&a, flags);
    if (disclaim) {
        int (*f)(posix_spawnattr_t *, int) = dlsym(RTLD_DEFAULT, "responsibility_spawnattrs_setdisclaim");
        int r = f ? f(&a, 1) : -1;
        if (r) { say("setdisclaim failed: %d", r); _exit(3); }
    }
    char me[PROC_PIDPATHINFO_MAXSIZE]; proc_pidpath(getpid(), me, sizeof me);
    pid_t p = 0; int r = posix_spawn(&p, me, 0, &a, av, environ);
    if (r) { say("posix_spawn: %s", strerror(r)); _exit(4); }
    return p;
}
static void run(char **v, int pane) { // LOG NAME SECS GHOSTTY_PID
    int secs = atoi(v[2]); pid_t gh = atoi(v[3]);
    pipe(pipefd);
    struct sigaction sa = {.sa_sigaction = got, .sa_flags = SA_SIGINFO | SA_RESTART};
    int sigs[] = {SIGTERM, SIGHUP, SIGINT, SIGQUIT, SIGCONT, SIGUSR1};
    for (int i = 0; i < 6; i++) sigaction(sigs[i], &sa, 0);
    about(getpid());
    if (!pane) {
        char n[64]; snprintf(n, sizeof n, "%s.pane", name);
        char *t[] = {"sigwatch", "tcc-as", v[0], (char *)name, 0}; int st;
        waitpid(spawn_self(t, 0, 0), &st, 0);
        char *p[] = {"sigwatch", "pane", v[0], n, v[2], v[3], 0};
        spawn_self(p, 0, POSIX_SPAWN_SETSID);
    }
    int kq = kqueue(); struct kevent ev[2]; struct timespec wait = {secs, 0};
    EV_SET(&ev[0], pipefd[0], EVFILT_READ, EV_ADD, 0, 0, 0); kevent(kq, ev, 1, 0, 0, 0);
    if (gh > 0) { EV_SET(&ev[0], gh, EVFILT_PROC, EV_ADD, NOTE_EXIT, 0, 0); if (kevent(kq, ev, 1, 0, 0, 0)) say("cannot watch %d: %s", gh, strerror(errno)); }
    for (time_t end = time(0) + secs; time(0) < end;) {
        wait.tv_sec = end - time(0);
        if (kevent(kq, 0, 0, ev, 1, &wait) < 1) continue;
        if (ev[0].filter == EVFILT_PROC) {
            say("ghostty %d is gone", gh);
            if (!pane) { sleep(5); about(getpid()); char *t[] = {"sigwatch", "tcc-as", v[0], (char *)name, 0}; spawn_self(t, 0, 0); }
            continue;
        }
        siginfo_t i; if (read(pipefd[0], &i, sizeof i) != sizeof i) continue;
        char path[PROC_PIDPATHINFO_MAXSIZE] = "?"; proc_pidpath(i.si_pid, path, sizeof path);
        say("SIGNAL %d (%s) from pid=%d uid=%d code=%d %s", i.si_signo, strsignal(i.si_signo), i.si_pid, i.si_uid, i.si_code, i.si_pid ? path : "");
        about(getpid());
        if (i.si_signo == SIGUSR1) { say("told to end"); break; }
    }
    say("ends");
}
int main(int c, char **v) {
    out = stdout;
    if (c > 1 && !strcmp(v[1], "info")) { for (int i = 2; i < c; i++) about(atoi(v[i])); return 0; }
    if (c > 1 && !strcmp(v[1], "tcc")) { tcc(); return 0; }
    if (c > 2 && !strcmp(v[1], "leave")) {
        if (fork()) _exit(0);
        setsid();
        execv(v[2], v + 2);
        _exit(5);
    }
    if (c < 4) return 2;
    int off = !strcmp(v[1], "start") ? 1 : 0;
    out = fopen(v[2 + off], "a"); name = v[3 + off]; setvbuf(out, 0, _IOLBF, 0);
    if (!strcmp(v[1], "tcc-as")) { tcc(); return 0; }
    if (off) {
        int dis = !strcmp(v[2], "disclaim");
        if (fork()) { int s; wait(&s); return 0; }
        setsid();
        if (fork()) _exit(0);
        freopen("/dev/null", "r", stdin); freopen("/dev/null", "w", stdout); freopen("/dev/null", "w", stderr);
        char *a[] = {"sigwatch", "run", v[3], v[4], v[5], v[6], 0};
        spawn_self(a, dis, POSIX_SPAWN_SETEXEC);
    }
    if (!strcmp(v[1], "detach")) {
        if (fork()) _exit(0);
        setsid();
        char *a[] = {"sigwatch", "run", v[2], v[3], v[4], v[5], 0};
        spawn_self(a, 0, POSIX_SPAWN_SETEXEC);
    }
    run(v + 2, !strcmp(v[1], "pane"));
    return 0;
}
