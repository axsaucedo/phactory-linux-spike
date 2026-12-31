// Loaded into ph and tmux with DYLD_INSERT_LIBRARIES: notes when every system
// call and thread hand-off on the path of a key starts and ends, so neither
// program has to be changed to be measured. EG_TRACE is the file shared with
// the bench, EG_ROLE one letter: d for the daemon, c for the client.
#include "trace.h"
#include <dispatch/dispatch.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>
#include <sys/event.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/select.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <time.h>
#include <unistd.h>

static struct trace *T;
static char role = '?';
__attribute__((constructor)) static void start(void) {
    const char *p = getenv("EG_TRACE"), *r = getenv("EG_ROLE");
    int fd = p ? open(p, O_RDWR | O_CLOEXEC) : -1;
    if (r) role = *r;
    if (fd < 0) return;
    void *m = mmap(0, sizeof *T, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    close(fd);
    if (m != MAP_FAILED) T = m;
}
static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
static void put(uint64_t t0, const char *call, int fd, long ret) {
    if (!T || !atomic_load(&T->on)) return;
    uint64_t t1 = now(), tid = 0;
    uint32_t i = atomic_fetch_add(&T->n, 1);
    if (i >= MAXR) return;
    pthread_threadid_np(0, &tid);
    struct rec *r = &T->r[i];
    r->t0 = t0, r->tid = (uint32_t)tid, r->fd = fd, r->ret = (int)ret, r->role = role;
    strlcpy(r->call, call, sizeof r->call);
    r->t1 = t1;
}
#define W(name, fd, type, params, args) \
    static type my_##name params { uint64_t t0_ = now(); type r = name args; put(t0_, #name, fd, (long)r); return r; } \
    __attribute__((used, section("__DATA,__interpose"))) static struct { void *a, *b; } i_##name = { (void *)my_##name, (void *)name };
W(read, d, ssize_t, (int d, void *b, size_t n), (d, b, n))
W(write, d, ssize_t, (int d, const void *b, size_t n), (d, b, n))
W(readv, d, ssize_t, (int d, const struct iovec *b, int n), (d, b, n))
W(writev, d, ssize_t, (int d, const struct iovec *b, int n), (d, b, n))
W(recv, d, ssize_t, (int d, void *b, size_t n, int f), (d, b, n, f))
W(send, d, ssize_t, (int d, const void *b, size_t n, int f), (d, b, n, f))
W(recvmsg, d, ssize_t, (int d, struct msghdr *m, int f), (d, m, f))
W(sendmsg, d, ssize_t, (int d, const struct msghdr *m, int f), (d, m, f))
W(setsockopt, d, int, (int d, int l, int o, const void *v, socklen_t n), (d, l, o, v, n))
W(poll, p->fd, int, (struct pollfd *p, nfds_t n, int t), (p, n, t))
W(select, n, int, (int n, fd_set *a, fd_set *b, fd_set *c, struct timeval *t), (n, a, b, c, t))
// tmux tells libevent not to use kqueue or poll on macOS (osdep-darwin.c), so
// it waits in this variant of select.
extern int select_x(int n, fd_set *a, fd_set *b, fd_set *c, struct timeval *t) __asm("_select$DARWIN_EXTSN");
W(select_x, n, int, (int n, fd_set *a, fd_set *b, fd_set *c, struct timeval *t), (n, a, b, c, t))
W(kevent, nc, int, (int q, const struct kevent *c, int nc, struct kevent *e, int ne, const struct timespec *t), (q, c, nc, e, ne, t))
W(dispatch_semaphore_wait, -1, long, (dispatch_semaphore_t s, dispatch_time_t t), (s, t))
W(dispatch_semaphore_signal, -1, long, (dispatch_semaphore_t s), (s))
W(pthread_cond_signal, -1, int, (pthread_cond_t *c), (c))
W(pthread_cond_wait, -1, int, (pthread_cond_t *c, pthread_mutex_t *m), (c, m))
static int my_ioctl(int d, unsigned long q, ...) {
    va_list a; va_start(a, q); void *p = va_arg(a, void *); va_end(a);
    uint64_t t = now(); int r = ioctl(d, q, p); put(t, "ioctl", d, r); return r;
}
__attribute__((used, section("__DATA,__interpose"))) static struct { void *a, *b; } i_ioctl = { (void *)my_ioctl, (void *)ioctl };
