#include "vtglue.h"
#include <ghostty/vt.h>
#include <string.h>
#include <stdlib.h>

typedef struct { GhosttyTerminal term; GhosttyRenderState rs; GhosttyRenderStateRowIterator it;
                 GhosttyRenderStateRowCells cells; vt_write_fn reply; void *ud; } VT;

static void on_reply(GhosttyTerminal t, void *ud, const uint8_t *d, size_t n) {
    VT *v = ud; if (v->reply) v->reply(v->ud, d, n);
}

void *vt_new(int cols, int rows, vt_write_fn reply, void *ud) {
    VT *v = calloc(1, sizeof(VT));
    v->reply = reply; v->ud = ud;
    ghostty_terminal_new(NULL, &v->term, cols, rows);
    ghostty_terminal_set(v->term, GHOSTTY_TERMINAL_OPT_USERDATA, v);
    ghostty_terminal_set(v->term, GHOSTTY_TERMINAL_OPT_WRITE_PTY, (const void *)on_reply);
    ghostty_render_state_new(NULL, &v->rs);
    ghostty_render_state_row_iterator_new(NULL, &v->it);
    ghostty_render_state_row_cells_new(NULL, &v->cells);
    return v;
}

void vt_write(void *t, const uint8_t *d, size_t n) { ghostty_terminal_vt_write(((VT *)t)->term, d, n); }
void vt_resize(void *t, int c, int r, int cw, int ch) { ghostty_terminal_resize(((VT *)t)->term, c, r, cw, ch); }

int vt_snapshot(void *t, VCell *out, int cols, int rows, uint8_t fg[3], uint8_t bg[3]) {
    VT *v = t;
    ghostty_render_state_update(v->rs, v->term);
    GhosttyRenderStateColors colors = GHOSTTY_INIT_SIZED(GhosttyRenderStateColors);
    ghostty_render_state_get(v->rs, GHOSTTY_RENDER_STATE_DATA_COLORS, &colors);
    memcpy(fg, &colors.foreground, 3); memcpy(bg, &colors.background, 3);
    ghostty_render_state_get(v->rs, GHOSTTY_RENDER_STATE_DATA_ROW_ITERATOR, &v->it);
    memset(out, 0, sizeof(VCell) * cols * rows);
    int y = 0;
    while (y < rows && ghostty_render_state_row_iterator_next(v->it)) {
        ghostty_render_state_row_get(v->it, GHOSTTY_RENDER_STATE_ROW_DATA_CELLS, &v->cells);
        int x = 0;
        while (x < cols && ghostty_render_state_row_cells_next(v->cells)) {
            VCell *c = &out[y * cols + x];
            uint32_t len = 0;
            ghostty_render_state_row_cells_get(v->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_GRAPHEMES_LEN, &len);
            if (len) {
                GhosttyCodepointBuffer b = { .ptr = c->cp, .cap = 4 };
                ghostty_render_state_row_cells_get(v->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_GRAPHEMES_BUF, &b);
                c->n = b.len < 4 ? b.len : 4;
            }
            GhosttyCell raw; GhosttyCellWide w = 0;
            if (ghostty_render_state_row_cells_get(v->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_RAW, &raw) == GHOSTTY_SUCCESS)
                ghostty_cell_get(raw, GHOSTTY_CELL_DATA_WIDE, &w);
            c->wide = (uint8_t)w;
            GhosttyStyle st; memset(&st, 0, sizeof st);
            ghostty_render_state_row_cells_get(v->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_STYLE, &st);
            c->flags = (uint16_t)st.flags;
            GhosttyColorRgb rgb;
            if (ghostty_render_state_row_cells_get(v->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_FG_COLOR, &rgb) == GHOSTTY_SUCCESS) { c->has_fg = 1; memcpy(c->fg, &rgb, 3); }
            if (ghostty_render_state_row_cells_get(v->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_BG_COLOR, &rgb) == GHOSTTY_SUCCESS) { c->has_bg = 1; memcpy(c->bg, &rgb, 3); }
            x++;
        }
        y++;
    }
    GhosttyRenderStateCursor cur = GHOSTTY_INIT_SIZED(GhosttyRenderStateCursor);
    ghostty_render_state_get(v->rs, GHOSTTY_RENDER_STATE_DATA_CURSOR, &cur);
    ghostty_render_state_clean(v->rs);
    return (cur.visible && cur.viewport_has_value) ? (int)(cur.viewport_y << 16 | cur.viewport_x) : -1;
}

#include <util.h>
#include <unistd.h>
#include <sys/ioctl.h>
int vt_spawn(const char *path, const char *arg1, int cols, int rows, int *pid) {
    int fd; struct winsize ws = { .ws_row = rows, .ws_col = cols };
    pid_t p = forkpty(&fd, NULL, NULL, &ws);
    if (p == 0) {
        setenv("TERM", "xterm-256color", 1);
        setenv("PS1", "%1~ %# ", 1);
        execl(path, path, arg1, (char *)NULL);
        _exit(127);
    }
    *pid = p;
    return fd;
}
