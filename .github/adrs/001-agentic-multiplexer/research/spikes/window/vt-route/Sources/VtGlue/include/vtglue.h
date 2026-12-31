// A flat, Swift-friendly view of libghostty-vt: one struct per cell.
#include <stddef.h>
#include <stdint.h>
typedef struct { uint32_t cp[4]; uint8_t n, wide, has_fg, has_bg; uint16_t flags; uint8_t fg[3], bg[3]; } VCell;
typedef void (*vt_write_fn)(void *ud, const uint8_t *data, size_t len);
void *vt_new(int cols, int rows, vt_write_fn reply, void *ud);
void vt_write(void *t, const uint8_t *data, size_t len);
void vt_resize(void *t, int cols, int rows, int cw, int ch);
// Fills cols*rows cells; returns cursor position packed as y<<16|x, or -1 if hidden.
int vt_snapshot(void *t, VCell *out, int cols, int rows, uint8_t fg[3], uint8_t bg[3]);
// forkpty + execv of a shell with the given env var appended; returns the master fd.
int vt_spawn(const char *path, const char *arg1, int cols, int rows, int *pid);
