// Shared glue for the C replayers: read a recording (FORMAT.md), drive an engine through four
// callbacks, write <k>.json dumps. Each engine file defines the four functions and includes this.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct { long off; char kind[16]; int a, b; } Event;

static void *eng_new(int cols, int rows, int scrollback);
static void eng_feed(void *t, const uint8_t *d, size_t n);
static void eng_resize(void *t, int cols, int rows);
// Fill one dump: text of row (UTF-8) and attrs per cell into the writer.
static void eng_dump(void *t, FILE *f);
static int eng_serialise(void *t, uint8_t **out, size_t *len); // 0 ok, -1 none

static uint8_t *slurp(const char *path, size_t *n) {
  FILE *f = fopen(path, "rb");
  if (!f) { perror(path); exit(2); }
  fseek(f, 0, SEEK_END); *n = ftell(f); fseek(f, 0, SEEK_SET);
  uint8_t *b = malloc(*n + 1);
  if (fread(b, 1, *n, f) != *n) { perror("read"); exit(2); }
  fclose(f);
  return b;
}

static int read_events(const char *rec, Event *ev, int max) {
  char p[4096]; snprintf(p, sizeof p, "%s/events.tsv", rec);
  FILE *f = fopen(p, "r"); if (!f) { perror(p); exit(2); }
  int n = 0; char line[512];
  while (n < max && fgets(line, sizeof line, f)) {
    Event e = {0}; char arg[256] = "";
    if (sscanf(line, "%ld\t%15s\t%255[^\n]", &e.off, e.kind, arg) < 2) continue;
    sscanf(arg, "%d %d", &e.a, &e.b);
    ev[n++] = e;
  }
  fclose(f);
  return n;
}

// UTF-8 encode a codepoint into f
static void put_utf8(FILE *f, uint32_t c) {
  if (c == '"' || c == '\\') { fputc('\\', f); fputc((int)c, f); return; }
  if (c < 0x20) { fprintf(f, "\\u%04x", c); return; }
  if (c < 0x80) fputc((int)c, f);
  else if (c < 0x800) { fputc(0xC0 | (c >> 6), f); fputc(0x80 | (c & 0x3F), f); }
  else if (c < 0x10000) { fputc(0xE0 | (c >> 12), f); fputc(0x80 | ((c >> 6) & 0x3F), f); fputc(0x80 | (c & 0x3F), f); }
  else { fputc(0xF0 | (c >> 18), f); fputc(0x80 | ((c >> 12) & 0x3F), f); fputc(0x80 | ((c >> 6) & 0x3F), f); fputc(0x80 | (c & 0x3F), f); }
}

static double now(void) { struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts); return ts.tv_sec + ts.tv_nsec / 1e9; }

static void dump_to(void *t, const char *out, int k) {
  char p[4096]; snprintf(p, sizeof p, "%s/%d.json", out, k);
  FILE *f = fopen(p, "w"); if (!f) { perror(p); exit(2); }
  eng_dump(t, f); fclose(f);
}

static int run_dump(const char *rec, const char *out, void **final) {
  char p[4096]; snprintf(p, sizeof p, "%s/stream.bin", rec);
  size_t n; uint8_t *d = slurp(p, &n);
  Event ev[256]; int ne = read_events(rec, ev, 256);
  void *t = eng_new(ev[0].a, ev[0].b, 10000);
  long pos = 0; int k = 0;
  for (int i = 1; i < ne; i++) {
    if (ev[i].off > pos) { eng_feed(t, d + pos, ev[i].off - pos); pos = ev[i].off; }
    if (!strcmp(ev[i].kind, "resize")) eng_resize(t, ev[i].a, ev[i].b);
    else if (!strcmp(ev[i].kind, "cp")) { if (out) dump_to(t, out, k); k++; }
  }
  if (final) *final = t;
  return 0;
}

int main(int argc, char **argv) {
  if (argc < 4) { fprintf(stderr, "usage: dump|bench|scroll|roundtrip ...\n"); return 1; }
  const char *cmd = argv[1];
  if (!strcmp(cmd, "dump")) return run_dump(argv[2], argv[3], NULL);
  if (!strcmp(cmd, "bench")) {
    char p[4096]; snprintf(p, sizeof p, "%s/stream.bin", argv[2]);
    size_t n; uint8_t *d = slurp(p, &n); int reps = atoi(argv[3]);
    void *t = eng_new(120, 40, 10000);
    double t0 = now();
    for (int i = 0; i < reps; i++) eng_feed(t, d, n);
    double dt = now() - t0;
    printf("MBps %.2f\n", (double)n * reps / dt / 1e6);
    return 0;
  }
  if (!strcmp(cmd, "scroll")) {
    size_t n; uint8_t *d = slurp(argv[2], &n);
    void *t = eng_new(atoi(argv[3]), atoi(argv[4]), atoi(argv[5]));
    eng_feed(t, d, n);
    free(d);
    return 0;
  }
  if (!strcmp(cmd, "roundtrip")) {
    void *t; run_dump(argv[2], NULL, &t);
    uint8_t *s; size_t sl;
    if (eng_serialise(t, &s, &sl) != 0) { printf("no-serialiser\n"); return 3; }
    char p[4096]; snprintf(p, sizeof p, "%s/serial.bin", argv[3]);
    FILE *f = fopen(p, "wb"); fwrite(s, 1, sl, f); fclose(f);
    dump_to(t, argv[3], 900); // orig -> 900.json
    // fresh terminal of the same size
    snprintf(p, sizeof p, "%s/900.json", argv[3]);
    Event ev[256]; read_events(argv[2], ev, 256);
    int cols = 0, rows = 0;
    { int ne = read_events(argv[2], ev, 256); cols = ev[0].a; rows = ev[0].b;
      for (int i = 0; i < ne; i++) if (!strcmp(ev[i].kind, "resize")) { cols = ev[i].a; rows = ev[i].b; } }
    void *t2 = eng_new(cols, rows, 10000);
    eng_feed(t2, s, sl);
    dump_to(t2, argv[3], 901); // rt -> 901.json
    char a[4096], b[4096];
    snprintf(a, sizeof a, "%s/900.json", argv[3]); snprintf(b, sizeof b, "%s/orig.json", argv[3]); rename(a, b);
    snprintf(a, sizeof a, "%s/901.json", argv[3]); snprintf(b, sizeof b, "%s/rt.json", argv[3]); rename(a, b);
    return 0;
  }
  return 1;
}
