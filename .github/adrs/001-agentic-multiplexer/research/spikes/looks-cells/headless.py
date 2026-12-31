#!/usr/bin/env python3
"""See what a program would draw, with no window: run it in a pty, then composite its cells and its pictures in software.
usage: uv run --with pyte --with pillow headless.py <out.png> <seconds,seconds,...> <command...>
Approximate on purpose: it checks where things are and what covers what, not Ghostty's exact pixels."""
import base64, fcntl, os, pty, re, select, struct, sys, termios, time, zlib
import pyte
from PIL import Image, ImageDraw, ImageFont
out, marks, cmd = sys.argv[1], [float(x) for x in sys.argv[2].split(",")], sys.argv[3:]
C, R, W, H = 110, 32, 16, 33
font = ImageFont.truetype(os.path.expanduser("~/Library/Fonts/MesloLGS NF Regular.ttf"), 26)
pid, fd = pty.fork()
if pid == 0:
    time.sleep(.2); os.execvp(cmd[0], cmd)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", R, C, C * W, R * H))
got, t0, told = [], time.time(), False
while time.time() - t0 < marks[-1] + .3:
    if select.select([fd], [], [], .01)[0]:
        try: b = os.read(fd, 1 << 20)
        except OSError: break
        got.append((time.time() - t0, b))
        if not told and b"\x1b[16t" in b: os.write(fd, b"\x1b]11;rgb:0000/0000/0000\x1b\\\x1b[6;33;16t\x1b[?62;22c"); told = True
os.kill(pid, 15)
scr = pyte.Screen(C, R); st = pyte.ByteStream(scr); imgs, places, part = {}, {}, None
def apc(m):
    global part
    head, _, data = m.partition(b";"); k = dict(p.split("=") for p in head.decode().split(",") if "=" in p)
    if part and ("a" not in k or k.get("a") == "f" and "i" not in k): part[1] += base64.b64decode(data)
    elif k.get("a") in ("t", "f"): part = [k, base64.b64decode(data)]
    elif k.get("a") == "p": places[k["i"], k["p"]] = (scr.cursor.x, scr.cursor.y, {a: int(v) for a, v in k.items() if a not in "aiq"}); return
    elif k.get("a") == "d":
        for q in [q for q in places if (k["d"] in "aA") or q[0] == k["i"] and ("p" not in k or q[1] == k["p"])]: del places[q]
        return
    else: return
    if k.get("m", "0") == "0":
        h = part[0]
        if h["a"] == "t": imgs[h["i"]] = Image.frombytes("RGBA", (int(h["s"]), int(h["v"])), zlib.decompress(part[1]))
        part = None
def rgb(c, d): return d if c == "default" else tuple(int(c[i:i + 2], 16) for i in (0, 2, 4)) if re.fullmatch("[0-9a-f]{6}", c) else (200, 200, 200)
def draw():
    im = Image.new("RGBA", (C * W, R * H), (0, 0, 0, 255))
    def layer(lo, hi):
        for (i, p), (x, y, k) in sorted(places.items(), key=lambda e: e[1][2].get("z", 0)):
            if lo <= k.get("z", 0) < hi and i in imgs:
                sx, sy, sw, sh = k.get("x", 0), k.get("y", 0), k["w"], k["h"]
                s = imgs[i].crop((sx, sy, min(sx + sw, imgs[i].width), min(sy + sh, imgs[i].height)))
                if "c" in k: s = s.resize((k["c"] * W - k.get("X", 0), k["r"] * H - k.get("Y", 0)))
                im.alpha_composite(s, (min(x * W + k.get("X", 0), C * W - 1), min(y * H + k.get("Y", 0), R * H - 1)))
    d = ImageDraw.Draw(im); low = -(1 << 30)
    layer(-1 << 40, low)
    for y in range(R):
        for x in range(C):
            c = scr.buffer[y][x]
            if c.bg != "default": d.rectangle((x * W, y * H, x * W + W - 1, y * H + H - 1), fill=rgb(c.bg, (0, 0, 0)))
    layer(low, 0)
    for y in range(R):
        for x in range(C):
            c = scr.buffer[y][x]
            if c.data.strip(): d.text((x * W, y * H), c.data, font=font, fill=rgb(c.fg, (187, 187, 187)))
    layer(0, 1 << 40)
    return im.convert("RGB").resize((880, 528))
buf = b""; shots = []; tok = re.compile(rb"\x1b_G(.*?)\x1b\\", re.S)
def eat(final=False):
    global buf
    while (m := tok.search(buf)):
        st.feed(re.sub(rb"\x1b\[[>?=<][0-9;]*[umq]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)", b"", buf[:m.start()])); apc(m[1]); buf = buf[m.end():]
    cut = buf.rfind(b"\x1b[?2026l")
    if cut >= 0:
        st.feed(re.sub(rb"\x1b\[[>?=<][0-9;]*[umq]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)", b"", buf[:cut + 8])); buf = buf[cut + 8:]
for t, b in got:
    while marks and t > marks[0]: shots.append(draw()); marks.pop(0)
    buf += b; eat()
while marks: shots.append(draw()); marks.pop(0)
n = len(shots); sheet = Image.new("RGB", (880 * min(n, 3) , 532 * ((n + 2) // 3)), (90, 0, 90))
for i, s in enumerate(shots): sheet.paste(s, (880 * (i % 3), 532 * (i // 3)))
sheet.save(out); print(n, "frames,", len(places), "placements,", len(imgs), "pictures")
