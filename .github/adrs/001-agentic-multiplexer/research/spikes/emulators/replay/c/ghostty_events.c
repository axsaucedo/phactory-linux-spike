// Feed a raw stream into libghostty-vt with the side-effect callbacks set, and print what fires:
// program status (OSC 7501), desktop notifications (OSC 9/777), progress (OSC 9;4), title, bell,
// unknown OSC/APC sequences, and every reply the terminal writes back to the pty (query answers).
// Usage: ghostty_events <stream.bin>
#include <ghostty/vt.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char *ST[] = {"idle", "working", "done", "blocked", "error", "clear"};
static const char *KD[] = {"", "permission", "question", "auth"};
#define S(s) (int)(s).len, (const char *)(s).ptr

static void status(GhosttyTerminal t, void *u, const GhosttyTerminalProgramStatus *r) {
  printf("program_status state=%s kind=%s app=%.*s id=%.*s msglen=%zu\n", ST[r->state], KD[r->kind], S(r->app), S(r->id), r->message.len);
}
static void notif(GhosttyTerminal t, void *u, const GhosttyTerminalDesktopNotification *n) {
  printf("desktop_notification title=%.*s bodylen=%zu\n", S(n->title), n->body.len);
}
static void progress(GhosttyTerminal t, void *u, const GhosttyTerminalProgressReport *p) {
  printf("progress state=%d pct=%d\n", p->state, p->progress);
}
static void unknown(GhosttyTerminal t, void *u, const GhosttyTerminalUnknownSequence *s) {
  GhosttyString c = s->tag == GHOSTTY_TERMINAL_UNKNOWN_SEQUENCE_OSC ? s->value.osc.content : s->value.apc.content;
  int n = 0; while (n < (int)c.len && n < 12 && c.ptr[n] != ';') n++;  // sequence type only, never content
  printf("unknown %s %.*s\n", s->tag == GHOSTTY_TERMINAL_UNKNOWN_SEQUENCE_OSC ? "OSC" : "APC", n, c.ptr);
}
static void title(GhosttyTerminal t, void *u) { printf("title_changed\n"); }
static void bell(GhosttyTerminal t, void *u) { printf("bell\n"); }
static void writepty(GhosttyTerminal t, void *u, const uint8_t *d, size_t n) {
  printf("write_pty %zu bytes: ", n);
  for (size_t i = 0; i < n && i < 40; i++) putchar(d[i] == 27 ? '^' : (d[i] < 32 ? '.' : d[i]));
  putchar('\n');
}

int main(int argc, char **argv) {
  FILE *f = fopen(argv[1], "rb"); fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET);
  uint8_t *d = malloc(n); fread(d, 1, n, f); fclose(f);
  GhosttyTerminal t; ghostty_terminal_new(NULL, &t, 120, 40);
  size_t maxb = 4096;
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_PROGRAM_STATUS, (void *)status);
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_DESKTOP_NOTIFICATION, (void *)notif);
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_PROGRESS_REPORT, (void *)progress);
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_UNKNOWN_SEQUENCE, (void *)unknown);
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_UNKNOWN_MAX_BYTES, &maxb);
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_TITLE_CHANGED, (void *)title);
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_BELL, (void *)bell);
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_WRITE_PTY, (void *)writepty);
  ghostty_terminal_vt_write(t, d, n);
  // synthetic checks for sequences the recordings may lack
  const char *extra = "\x1b]9;hello\x07\x1b]777;notify;T;B\x07\x1b]9;4;1;50\x07\x1b]7501;state=working:app=x\x1b\\\x1b]7501;?\x1b\\\x1b]1337;Foo=bar\x07";
  printf("-- synthetic OSC 9, 777, 9;4, 7501, 7501 query, 1337 --\n");
  ghostty_terminal_vt_write(t, (const uint8_t *)extra, strlen(extra));
  return 0;
}
