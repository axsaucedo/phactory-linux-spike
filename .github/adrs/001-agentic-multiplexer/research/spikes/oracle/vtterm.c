// vtterm: a headless "outer terminal" built on libghostty-vt, driven over stdin/stdout.
// The harness runs a multiplexer client in a pty it owns, feeds the client's output here,
// and asks this process to encode key, mouse, focus and paste events the way Ghostty would
// for the modes the multiplexer has set on its outer terminal. One reply line per command.
//
//   feed <n>\n<n bytes>     -> "ok <hex of query replies the terminal wrote back>"
//   resize <cols> <rows>    -> "ok"
//   dump                    -> {"cols","rows","cursor":[r,c],"alt":bool,"lines":[...]}
//   key <key> <mods> <text> -> "ok <hex>"   key = GhosttyKey number, mods = GHOSTTY_MODS_* bits,
//                                           text = hex of the unmodified utf8 text or "-"
//   mouse <action> <button> <mods> <col> <row> -> "ok <hex>"  (action 0 press, 1 release; button 4/5 = wheel)
//   focus <0 gained|1 lost> -> "ok <hex>"   (empty unless the program enabled mode 1004)
//   paste <hex>             -> "ok <hex>"   (bracketed if mode 2004 is set)
//   modes                   -> {"kitty":n,"bracketed":b,"focus":b,"mouse":n,"ckm":b}
#include <ghostty/vt.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static GhosttyTerminal T;
static uint8_t reply[65536]; static size_t nreply;
static int COLS, ROWS;

static void writepty(GhosttyTerminal t, void *u, const uint8_t *d, size_t n) {
  if (nreply + n < sizeof reply) { memcpy(reply + nreply, d, n); nreply += n; }
}
static void hexout(const uint8_t *d, size_t n) { for (size_t i = 0; i < n; i++) printf("%02x", d[i]); }
static size_t unhex(const char *s, uint8_t *out) {
  size_t n = 0; if (!s || !strcmp(s, "-")) return 0;
  while (s[0] && s[1]) { unsigned v; sscanf(s, "%2x", &v); out[n++] = v; s += 2; }
  return n;
}
static void put_utf8(uint32_t c) {
  if (c == '"' || c == '\\') { putchar('\\'); putchar(c); return; }
  if (c < 0x20) { printf("\\u%04x", c); return; }
  if (c < 0x80) putchar(c);
  else if (c < 0x800) { putchar(0xC0 | (c >> 6)); putchar(0x80 | (c & 0x3F)); }
  else if (c < 0x10000) { putchar(0xE0 | (c >> 12)); putchar(0x80 | ((c >> 6) & 0x3F)); putchar(0x80 | (c & 0x3F)); }
  else { putchar(0xF0 | (c >> 18)); putchar(0x80 | ((c >> 12) & 0x3F)); putchar(0x80 | ((c >> 6) & 0x3F)); putchar(0x80 | (c & 0x3F)); }
}
static bool mode(GhosttyMode m) {
  GhosttyTerminalModeConfig c = {.mode = m}; ghostty_terminal_get(T, GHOSTTY_TERMINAL_DATA_MODE, &c); return c.value;
}

static void dump(void) {
  uint16_t cols, rows, cx, cy;
  ghostty_terminal_get(T, GHOSTTY_TERMINAL_DATA_COLS, &cols);
  ghostty_terminal_get(T, GHOSTTY_TERMINAL_DATA_ROWS, &rows);
  ghostty_terminal_get(T, GHOSTTY_TERMINAL_DATA_CURSOR_X, &cx);
  ghostty_terminal_get(T, GHOSTTY_TERMINAL_DATA_CURSOR_Y, &cy);
  printf("{\"cols\":%u,\"rows\":%u,\"cursor\":[%u,%u],\"alt\":%s,\"lines\":[", cols, rows, cy, cx,
         mode(ghostty_mode_new(1049, false)) ? "true" : "false");
  for (uint16_t y = 0; y < rows; y++) {
    printf("%s\"", y ? "," : "");
    for (uint16_t x = 0; x < cols; x++) {
      GhosttyGridRef ref = {0};
      GhosttyPoint pt = {.tag = GHOSTTY_POINT_TAG_ACTIVE, .value = {.coordinate = {.x = x, .y = y}}};
      ghostty_terminal_grid_ref(T, pt, &ref);
      GhosttyCell cell; ghostty_grid_ref_cell(&ref, &cell);
      GhosttyCellWide wide = 0; ghostty_cell_get(cell, GHOSTTY_CELL_DATA_WIDE, &wide);
      if (wide == GHOSTTY_CELL_WIDE_SPACER_TAIL) continue;
      bool has = false; ghostty_cell_get(cell, GHOSTTY_CELL_DATA_HAS_TEXT, &has);
      if (!has || wide == GHOSTTY_CELL_WIDE_SPACER_HEAD) { putchar(' '); continue; }
      uint32_t cps[16]; size_t n = 0;
      if (ghostty_grid_ref_graphemes(&ref, cps, 16, &n) != GHOSTTY_SUCCESS || n == 0) {
        ghostty_cell_get(cell, GHOSTTY_CELL_DATA_CODEPOINT, &cps[0]); n = 1;
      }
      for (size_t i = 0; i < n; i++) put_utf8(cps[i]);
    }
    putchar('"');
  }
  printf("]}\n");
}

int main(int argc, char **argv) {
  COLS = argc > 1 ? atoi(argv[1]) : 120; ROWS = argc > 2 ? atoi(argv[2]) : 40;
  if (ghostty_terminal_new(NULL, &T, COLS, ROWS) != GHOSTTY_SUCCESS) return 4;
  ghostty_terminal_set(T, GHOSTTY_TERMINAL_OPT_WRITE_PTY, (void *)writepty);
  GhosttyKeyEncoder ke; ghostty_key_encoder_new(NULL, &ke);
  GhosttyMouseEncoder me; ghostty_mouse_encoder_new(NULL, &me);
  GhosttyKeyEvent kev; ghostty_key_event_new(NULL, &kev);
  GhosttyMouseEvent mev; ghostty_mouse_event_new(NULL, &mev);
  static char line[1 << 20]; static uint8_t buf[1 << 20], out[65536];
  setvbuf(stdout, NULL, _IOFBF, 1 << 20);
  while (fgets(line, sizeof line, stdin)) {
    char cmd[16] = ""; sscanf(line, "%15s", cmd);
    if (!strcmp(cmd, "feed")) {
      size_t n = strtoul(line + 5, NULL, 10);
      if (fread(buf, 1, n, stdin) != n) return 2;
      nreply = 0; ghostty_terminal_vt_write(T, buf, n);
      printf("ok "); hexout(reply, nreply); printf("\n");
    } else if (!strcmp(cmd, "resize")) {
      sscanf(line + 7, "%d %d", &COLS, &ROWS); ghostty_terminal_resize(T, COLS, ROWS, 8, 16); printf("ok\n");
    } else if (!strcmp(cmd, "dump")) {
      dump();
    } else if (!strcmp(cmd, "modes")) {
      uint8_t kitty = 0; ghostty_terminal_get(T, GHOSTTY_TERMINAL_DATA_KITTY_KEYBOARD_FLAGS, &kitty);
      int mt = 0; ghostty_terminal_get(T, GHOSTTY_TERMINAL_DATA_MOUSE_TRACKING, &mt);
      printf("{\"kitty\":%u,\"bracketed\":%s,\"focus\":%s,\"mouse\":%d,\"ckm\":%s}\n", kitty,
             mode(GHOSTTY_MODE_BRACKETED_PASTE) ? "true" : "false", mode(GHOSTTY_MODE_FOCUS_EVENT) ? "true" : "false", mt,
             mode(GHOSTTY_MODE_CURSOR_KEYS) ? "true" : "false");
    } else if (!strcmp(cmd, "key")) {
      int key = 0; unsigned mods = 0; char th[64] = "-";
      sscanf(line + 4, "%d %u %63s", &key, &mods, th);
      static uint8_t text[32]; size_t tn = unhex(th, text);
      ghostty_key_encoder_set_from_terminal(ke, T);
      GhosttyOptionAsAlt oa = GHOSTTY_OPTION_AS_ALT_TRUE;
      ghostty_key_encoder_set(ke, GHOSTTY_KEY_ENCODER_OPT_MACOS_OPTION_AS_ALT, &oa);
      ghostty_key_event_set_action(kev, GHOSTTY_KEY_ACTION_PRESS);
      ghostty_key_event_set_key(kev, key);
      ghostty_key_event_set_mods(kev, mods);
      ghostty_key_event_set_consumed_mods(kev, 0);
      ghostty_key_event_set_utf8(kev, (GhosttyString){.ptr = text, .len = tn});
      ghostty_key_event_set_unshifted_codepoint(kev, tn == 1 ? text[0] : 0);
      size_t w = 0; ghostty_key_encoder_encode(ke, kev, out, sizeof out, &w);
      printf("ok "); hexout(out, w); printf("\n");
    } else if (!strcmp(cmd, "mouse")) {
      int act, btn, col, row; unsigned mods;
      sscanf(line + 6, "%d %d %u %d %d", &act, &btn, &mods, &col, &row);
      ghostty_mouse_encoder_set_from_terminal(me, T);
      GhosttyMouseEncoderSize sz = {.size = sizeof sz, .screen_width = COLS * 8, .screen_height = ROWS * 16, .cell_width = 8, .cell_height = 16};
      ghostty_mouse_encoder_set(me, GHOSTTY_MOUSE_ENCODER_OPT_SIZE, &sz);
      ghostty_mouse_event_set_action(mev, act);
      ghostty_mouse_event_set_button(mev, btn);
      ghostty_mouse_event_set_mods(mev, mods);
      ghostty_mouse_event_set_position(mev, (GhosttyMousePosition){.x = col * 8 + 4, .y = row * 16 + 8});
      size_t w = 0; ghostty_mouse_encoder_encode(me, mev, out, sizeof out, &w);
      printf("ok "); hexout(out, w); printf("\n");
    } else if (!strcmp(cmd, "focus")) {
      int ev = atoi(line + 6); size_t w = 0;
      if (mode(GHOSTTY_MODE_FOCUS_EVENT)) ghostty_focus_encode(ev, out, sizeof out, &w);
      printf("ok "); hexout(out, w); printf("\n");
    } else if (!strcmp(cmd, "paste")) {
      char *h = line + 6; h[strcspn(h, "\n")] = 0;
      size_t n = unhex(h, buf); size_t w = 0;
      ghostty_paste_encode((char *)buf, n, mode(GHOSTTY_MODE_BRACKETED_PASTE), out, sizeof out, &w);
      printf("ok "); hexout(out, w); printf("\n");
    } else {
      printf("err unknown\n");
    }
    fflush(stdout);
  }
  return 0;
}
