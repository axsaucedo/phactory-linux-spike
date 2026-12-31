#!/usr/bin/env python3
"""The other way to have the picture in characters: as real cells. cells.py [chars|braille] [seconds]     Run it in an
empty pane: it is a program like any other, so it shows what ph could draw where a pane has nothing. Light runs along
the lines as in wallpaper.glsl; only cells that changed are sent. On its way out it says what that took."""
import os, sys, time
from stage import PICTURE, bright
import numpy as np
from PIL import Image
def main():
    kind = sys.argv[1] if len(sys.argv) > 1 else "chars"; secs = float(sys.argv[2]) if len(sys.argv) > 2 else 1e9
    im, lit, near, halo, cut = bright.find(PICTURE, 0.18, 0.025, 0.014); path, _ = bright.along(lit, 320); h, w = lit.shape
    cols, rows = os.get_terminal_size(); rows -= 1; s = max(cols * 16 / w, rows * 33 / h); a, b = cols * 16 / s, rows * 33 / s; box = ((w - a) / 2, (h - b) / 2, (w + a) / 2, (h + b) / 2)
    def fit(x, W, H, how=Image.BOX): return np.asarray(Image.fromarray(x.astype("f4")).resize((W, H), how, box=tuple(np.array(box) * np.array([x.shape[1] / w, x.shape[0] / h] * 2))))
    rgb = np.dstack([fit(im[..., i], cols, rows) for i in range(3)]); on = fit(lit, cols, rows); way = fit(path, cols, rows, Image.NEAREST) / 256
    dots = fit(lit, cols * 2, rows * 4).reshape(rows, 4, cols, 2).transpose(0, 2, 1, 3) > 0.45; bits = np.array([[1, 8], [2, 16], [4, 32], [64, 128]]); dots = (dots * bits).sum((2, 3))
    last = {}; sent = frames = 0; t0 = time.time(); out = sys.stdout; out.write("\x1b[2J\x1b[?25l")
    try:
        while (t := time.time() - t0) < secs:
            x = (t / 10.3 - way) % 1; run = np.clip(x / 0.18, 0, 1) * np.exp(-x * 4.2) * 1.9; tone = np.clip(0.62 * on + 0.75 * rgb.max(2) - 0.36, 0, 1) + 0.22 * run * on
            col = (np.clip(rgb / np.maximum(rgb.max(2, keepdims=True), 0.2) * (0.24 + 0.34 * run * on)[..., None], 0, 1) * 24).astype(int) * 10; buf = []
            for y in range(rows):
                at = -1
                for c in range(cols):
                    g = chr(0x2800 + dots[y, c]) if kind == "braille" else bright.RAMP[min(int(tone[y, c] * 12), 12)]
                    v = (g, *col[y, c]) if g not in " \u2800" else (" ",)
                    if last.get((y, c)) == v: continue
                    last[y, c] = v; buf.append((f"\x1b[{y + 1};{c + 1}H" if at != c else "") + (f"\x1b[38;2;{v[1]};{v[2]};{v[3]}m" if len(v) > 1 else "") + g); at = c + 1
            b_ = "".join(buf); out.write("\x1b[?2026h" + b_ + "\x1b[?2026l"); out.flush(); sent += len(b_.encode()); frames += 1; time.sleep(0.1)
    finally:
        out.write(f"\x1b[0m\x1b[{rows + 1};1H\x1b[?25h{cols}x{rows} {kind}: {frames} pictures, {sent / frames / 1024:.1f} KiB each, {sent / 1024 / (time.time() - t0):.0f} KiB a second"); out.flush()
if __name__ == "__main__": main()
