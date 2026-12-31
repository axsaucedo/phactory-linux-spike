// Does macOS miss the EOF of a peer's shutdown(SHUT_WR) in a blocking read
// with SO_RCVTIMEO? Serve: read 5-byte header, then read until 64 bytes or EOF,
// each read after setting a 5 s timeout, as ph's read_frame does.
#include <sys/socket.h>
#include <sys/un.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <sys/time.h>
#include <errno.h>
#include <poll.h>
static void *serve(void *a) {
    int c = (int)(long)a; char b[64]; int got = 0;
    struct timeval tv = {5, 0};
    for (;;) {

        struct pollfd p = {c, POLLIN, 0}; if (poll(&p, 1, 5000) == 0) { fprintf(stderr, "poll timeout\n"); break; }
        ssize_t n = read(c, b, got < 5 ? 5 - got : 64 - got);
        if (n == 0) break;
        if (n < 0) { if (errno == EINTR) continue; fprintf(stderr, "read err %d\n", errno); break; }
        got += n;
    }
    close(c); return 0;
}
int main(int argc, char **argv) {
    int l = socket(AF_UNIX, SOCK_STREAM, 0); struct sockaddr_un a = {0};
    a.sun_family = AF_UNIX; strcpy(a.sun_path, argv[1]); unlink(argv[1]);
    bind(l, (void *)&a, sizeof a); listen(l, 128);
    for (;;) { int c = accept(l, 0, 0); if (c < 0) continue; pthread_t t; pthread_create(&t, 0, serve, (void *)(long)c); pthread_detach(t); }
}
