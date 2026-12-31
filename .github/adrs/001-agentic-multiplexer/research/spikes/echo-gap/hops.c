// What one hand-off costs on this Mac, each on its own and after 15 ms of
// quiet, as between two keys: a thread woken up through a semaphore (what a
// Rust channel does), a process through a pipe, a socket and a pty, a poll
// that finds nothing, and writes of several sizes to a terminal somebody reads.
#include <dispatch/dispatch.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <termios.h>
#include <time.h>
#include <unistd.h>
#include <util.h>
#define N 200
static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
struct shared { _Atomic uint64_t got; _Atomic int want; } *sh;
static int cmp(const void *a, const void *b) { double x = *(double *)a, y = *(double *)b; return (x > y) - (x < y); }
static void say(const char *w, double *v) {
    qsort(v, N, sizeof *v, cmp);
    printf("%-58s %6.1f %6.1f %6.1f %6.1f\n", w, v[N / 10], v[N / 4], v[N / 2], v[3 * N / 4]);
}
static dispatch_semaphore_t sem;
static void *sleeper(void *x) { for (;;) { dispatch_semaphore_wait(sem, DISPATCH_TIME_FOREVER); atomic_store(&sh->got, now()); } }
// A child that waits for bytes on fd in poll and says when it has read `want` of them.
static pid_t reader(int fd) {
    pid_t p = fork();
    if (p) return p;
    char b[4096]; int n = 0;
    for (;;) {
        struct pollfd q = {fd, POLLIN, 0}; poll(&q, 1, -1);
        n += read(fd, b, sizeof b);
        if (n >= atomic_load(&sh->want)) { atomic_store(&sh->got, now()); n = 0; }
    }
}
static void hop(const char *name, int to, int from, int size, int warm) {
    static char b[4096]; double t[N], w[N]; char s[100];
    for (int i = 0; i < size; i++) b[i] = 'a';
    atomic_store(&sh->want, size);
    pid_t p = reader(from); usleep(50000);
    for (int i = 0; i < N; i++) {
        usleep(15000);
        if (warm) { // the reader has run a moment ago
            atomic_store(&sh->want, 1), atomic_store(&sh->got, 0); write(to, "w", 1);
            while (!atomic_load(&sh->got)) ;
            atomic_store(&sh->want, size);
            for (uint64_t z = now() + 100000; now() < z;) ;
        }
        atomic_store(&sh->got, 0);
        uint64_t a = now(); write(to, b, size); uint64_t c = now();
        while (!atomic_load(&sh->got)) ;
        t[i] = (atomic_load(&sh->got) - a) / 1000.; w[i] = (c - a) / 1000.;
    }
    kill(p, SIGKILL); waitpid(p, 0, 0);
    snprintf(s, sizeof s, "%s, %d bytes: until read", name, size); say(s, t);
    snprintf(s, sizeof s, "%s, %d bytes: the write itself", name, size); say(s, w);
}
int main(void) {
    sh = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANON, -1, 0);
    printf("%-58s %6s %6s %6s %6s   us\n", "", "p10", "p25", "p50", "p75");
    double v[N]; pthread_t th; sem = dispatch_semaphore_create(0); pthread_create(&th, 0, sleeper, 0);
    for (int i = 0; i < N; i++) {
        usleep(15000); atomic_store(&sh->got, 0); uint64_t a = now(); dispatch_semaphore_signal(sem);
        while (!atomic_load(&sh->got)) ;
        v[i] = (atomic_load(&sh->got) - a) / 1000.;
    }
    say("a thread, through a semaphore", v);
    int p[2], s[2], m, sl; pipe(p); socketpair(AF_UNIX, SOCK_STREAM, 0, s);
    struct termios raw; openpty(&m, &sl, 0, 0, 0); tcgetattr(sl, &raw); cfmakeraw(&raw); struct winsize ws = {50, 160, 0, 0}; openpty(&m, &sl, 0, &raw, &ws);
    for (int k = 0; k < 2; k++) {
        for (int i = 0; i < N; i++) {
            usleep(15000); if (k) write(s[0], "x", 1);
            struct pollfd q = {s[1], POLLIN, 0}; uint64_t a = now(); poll(&q, 1, 0); v[i] = (now() - a) / 1000.;
            char c; if (k) read(s[1], &c, 1);
        }
        say(k ? "poll that finds something, no wait" : "poll that finds nothing, no wait", v);
    }
    hop("pipe", p[1], p[0], 6, 0);
    hop("socket", s[0], s[1], 6, 0);
    hop("a key into a terminal", m, sl, 1, 0);
    int size[] = {50, 99, 101, 150, 252, 500};
    for (int i = 0; i < 6; i++) hop("drawing on a terminal", sl, m, size[i], 0);
    for (int i = 0; i < 6; i++) hop("the same, its reader just ran", sl, m, size[i], 1);
    return 0;
}
