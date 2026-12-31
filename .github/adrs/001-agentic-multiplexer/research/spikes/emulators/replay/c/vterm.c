// libvterm 0.3.3 replayer (Homebrew). libvterm keeps no scrollback: it hands each line that scrolls
// off to the host (sb_pushline), so the host must store it. We store copies, as Neovim did.
#include <vterm.h>
#include "common.h"

typedef struct { VTerm *vt; VTermScreen *s; int sbmax, sbn, sbhead; VTermScreenCell **sb; int *sbcols; } T;

static int pushline(int cols, const VTermScreenCell *cells, void *u) {
  T *t = u;
  int i = (t->sbhead + t->sbn) % t->sbmax;
  if (t->sbn == t->sbmax) { i = t->sbhead; t->sbhead = (t->sbhead + 1) % t->sbmax; free(t->sb[i]); } else t->sbn++;
  t->sb[i] = malloc(sizeof(VTermScreenCell) * cols); memcpy(t->sb[i], cells, sizeof(VTermScreenCell) * cols);
  t->sbcols[i] = cols;
  return 1;
}
static VTermScreenCallbacks cbs = {.sb_pushline = pushline};

static void *eng_new(int cols, int rows, int scrollback) {
  T *t = calloc(1, sizeof *t);
  t->vt = vterm_new(rows, cols); vterm_set_utf8(t->vt, 1);
  t->s = vterm_obtain_screen(t->vt);
  vterm_screen_enable_altscreen(t->s, 1);
  vterm_screen_enable_reflow(t->s, true);
  t->sbmax = scrollback; t->sb = calloc(scrollback, sizeof *t->sb); t->sbcols = calloc(scrollback, sizeof(int));
  vterm_screen_set_callbacks(t->s, &cbs, t);
  vterm_screen_reset(t->s, 1);
  return t;
}
static void eng_feed(void *p, const uint8_t *d, size_t n) { vterm_input_write(((T *)p)->vt, (const char *)d, n); }
static void eng_resize(void *p, int cols, int rows) { vterm_set_size(((T *)p)->vt, rows, cols); }

static void color(FILE *f, VTermColor c, int fg) {
  if (fg ? VTERM_COLOR_IS_DEFAULT_FG(&c) : VTERM_COLOR_IS_DEFAULT_BG(&c)) fputc('d', f);
  else if (VTERM_COLOR_IS_INDEXED(&c)) fprintf(f, "i%u", c.indexed.idx);
  else fprintf(f, "r%02x%02x%02x", c.rgb.red, c.rgb.green, c.rgb.blue);
}

static void eng_dump(void *p, FILE *f) {
  T *t = p; int rows, cols; vterm_get_size(t->vt, &rows, &cols);
  VTermPos cur; vterm_state_get_cursorpos(vterm_obtain_state(t->vt), &cur);
  fprintf(f, "{\"cols\":%d,\"rows\":%d,\"cursor\":[%d,%d],\"history\":%d,\"lines\":[", cols, rows, cur.row, cur.col, t->sbn);
  char *ab; size_t al; FILE *af = open_memstream(&ab, &al);
  for (int y = 0; y < rows; y++) {
    char *lb; size_t ll; FILE *lf = open_memstream(&lb, &ll); long lastnon = 0;
    fprintf(af, "%s[", y ? "," : "");
    for (int x = 0; x < cols; x++) {
      VTermScreenCell c; vterm_screen_get_cell(t->s, (VTermPos){.row = y, .col = x}, &c);
      fprintf(af, "%s\"", x ? "," : ""); color(af, c.fg, 1); fputc('|', af); color(af, c.bg, 0); fputc('|', af);
      if (c.attrs.bold) fputc('b', af);
      if (c.attrs.italic) fputc('i', af);
      if (c.attrs.underline) fputc('u', af);
      if (c.attrs.reverse) fputc('r', af);
      fputc('"', af);
      if (c.chars[0] == (uint32_t)-1) continue;  // right half of a wide char
      if (c.chars[0] == 0) { fputc(' ', lf); continue; }
      for (int i = 0; i < VTERM_MAX_CHARS_PER_CELL && c.chars[i]; i++) put_utf8(lf, c.chars[i]);
      fflush(lf); if (!(c.chars[0] == ' ' && !c.chars[1])) lastnon = ftell(lf);
      if (c.width == 2) { /* next cell is the spacer */ }
    }
    fputc(']', af); fclose(lf);
    fprintf(f, "%s\"", y ? "," : ""); fwrite(lb, 1, lastnon, f); fputc('"', f); free(lb);
  }
  fclose(af);
  fprintf(f, "],\"attrs\":["); fwrite(ab, 1, al, f); fprintf(f, "]}\n"); free(ab);
}

static int eng_serialise(void *t, uint8_t **out, size_t *len) { (void)t; (void)out; (void)len; return -1; }
