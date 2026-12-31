// libghostty-vt 1.1.0 replayer (prebuilt xcframework static lib).
#include <ghostty/vt.h>
#include "common.h"

static void *eng_new(int cols, int rows, int scrollback) {
  GhosttyTerminal t;
  if (ghostty_terminal_new(NULL, &t, cols, rows) != GHOSTTY_SUCCESS) exit(4);
  size_t lines = scrollback, unlimited = SIZE_MAX;
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_BYTES, &unlimited);
  ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_LINES, &lines);
  return t;
}
static void eng_feed(void *t, const uint8_t *d, size_t n) { ghostty_terminal_vt_write(t, d, n); }
static void eng_resize(void *t, int cols, int rows) { ghostty_terminal_resize(t, cols, rows, 8, 16); }

static void color(FILE *f, GhosttyStyleColor c) {
  if (c.tag == GHOSTTY_STYLE_COLOR_PALETTE) fprintf(f, "i%u", c.value.palette);
  else if (c.tag == GHOSTTY_STYLE_COLOR_RGB) fprintf(f, "r%02x%02x%02x", c.value.rgb.r, c.value.rgb.g, c.value.rgb.b);
  else fputc('d', f);
}

static void eng_dump(void *t, FILE *f) {
  uint16_t cols, rows, cx, cy; size_t hist = 0;
  ghostty_terminal_get(t, GHOSTTY_TERMINAL_DATA_COLS, &cols);
  ghostty_terminal_get(t, GHOSTTY_TERMINAL_DATA_ROWS, &rows);
  ghostty_terminal_get(t, GHOSTTY_TERMINAL_DATA_CURSOR_X, &cx);
  ghostty_terminal_get(t, GHOSTTY_TERMINAL_DATA_CURSOR_Y, &cy);
  ghostty_terminal_get(t, GHOSTTY_TERMINAL_DATA_SCROLLBACK_ROWS, &hist);
  fprintf(f, "{\"cols\":%u,\"rows\":%u,\"cursor\":[%u,%u],\"history\":%zu,\"lines\":[", cols, rows, cy, cx, hist);
  char *ab; size_t al; FILE *af = open_memstream(&ab, &al);
  for (uint16_t y = 0; y < rows; y++) {
    char *lb; size_t ll; FILE *lf = open_memstream(&lb, &ll);
    long lastnon = 0;  // length of line up to last non-space
    fprintf(af, "%s[", y ? "," : "");
    for (uint16_t x = 0; x < cols; x++) {
      GhosttyGridRef ref = {0};
      GhosttyPoint pt = {.tag = GHOSTTY_POINT_TAG_ACTIVE, .value = {.coordinate = {.x = x, .y = y}}};
      ghostty_terminal_grid_ref(t, pt, &ref);
      GhosttyCell cell; ghostty_grid_ref_cell(&ref, &cell);
      GhosttyCellWide wide = 0; ghostty_cell_get(cell, GHOSTTY_CELL_DATA_WIDE, &wide);
      GhosttyStyle st; ghostty_style_default(&st); ghostty_grid_ref_style(&ref, &st);
      fprintf(af, "%s\"", x ? "," : ""); color(af, st.fg_color); fputc('|', af); color(af, st.bg_color); fputc('|', af);
      if (st.flags & GHOSTTY_STYLE_FLAG_BOLD) fputc('b', af);
      if (st.flags & GHOSTTY_STYLE_FLAG_FAINT) fputc('f', af);
      if (st.flags & GHOSTTY_STYLE_FLAG_ITALIC) fputc('i', af);
      if (GHOSTTY_STYLE_UNDERLINE(st)) fputc('u', af);
      if (st.flags & GHOSTTY_STYLE_FLAG_INVERSE) fputc('r', af);
      fputc('"', af);
      if (wide == GHOSTTY_CELL_WIDE_SPACER_TAIL) continue;
      bool has = false; ghostty_cell_get(cell, GHOSTTY_CELL_DATA_HAS_TEXT, &has);
      if (!has || wide == GHOSTTY_CELL_WIDE_SPACER_HEAD) { fputc(' ', lf); continue; }
      uint32_t cps[16]; size_t n = 0;
      if (ghostty_grid_ref_graphemes(&ref, cps, 16, &n) != GHOSTTY_SUCCESS || n == 0) {
        ghostty_cell_get(cell, GHOSTTY_CELL_DATA_CODEPOINT, &cps[0]); n = 1;
      }
      for (size_t i = 0; i < n; i++) put_utf8(lf, cps[i]);
      fflush(lf); if (!(n == 1 && cps[0] == ' ')) lastnon = ftell(lf);
    }
    fputc(']', af);
    fclose(lf);
    fprintf(f, "%s\"", y ? "," : ""); fwrite(lb, 1, lastnon, f); fputc('"', f); free(lb);
  }
  fclose(af);
  fprintf(f, "],\"attrs\":["); fwrite(ab, 1, al, f); fprintf(f, "]}\n"); free(ab);
}

static int eng_serialise(void *t, uint8_t **out, size_t *len) {
  GhosttyFormatter fm;
  if (ghostty_formatter_terminal_new(NULL, &fm, t) != GHOSTTY_SUCCESS) return -1;
  GhosttyFormatterFormat emit = GHOSTTY_FORMATTER_FORMAT_VT;
  ghostty_formatter_set(fm, GHOSTTY_FORMATTER_OPT_EMIT, &emit);
  GhosttyFormatterExtras ex = 0xFFF;  // every extra: palette, modes, regions, tabs, pwd, keyboard, cursor, style...
  ghostty_formatter_set(fm, GHOSTTY_FORMATTER_OPT_EXTRAS, &ex);
  int r = ghostty_formatter_format_alloc(fm, NULL, out, len) == GHOSTTY_SUCCESS ? 0 : -1;
  ghostty_formatter_free(fm);
  return r;
}
