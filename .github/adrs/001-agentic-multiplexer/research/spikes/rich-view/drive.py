#!/usr/bin/env python3
# drive.py OUT.png FILE [--webkit] -- STEP...: run ph-view in a terminal of our own with no
# window, do the steps, and put together what its pictures and placeholders would show.
# A step is keys as text, `<Esc>`, `<CR>`, `<BS>`, `@x,y` a click, `@x,y>x,y` a drag (pixels),
# `~0.5` a wait, `!name` a picture to name.png. Prints its log. Needs Pillow.
import base64, fcntl, os, pty, re, select, struct, sys, tempfile, termios, time
from PIL import Image
COLS, ROWS, CW, CH = 133, 38, 16, 33
i = sys.argv.index("--"); out, args, steps = sys.argv[1], sys.argv[2:i], sys.argv[i + 1:]
here = os.path.dirname(os.path.abspath(__file__)); root = os.path.abspath(here + "/../../../../../..")
exe = os.environ.get("PH_VIEW_BIN", root + "/target/view/release/ph-view")
MARKS = "\u0305\u030D\u030E\u0310\u0312\u033D\u033E\u033F"
log = tempfile.mktemp(); pid, fd = pty.fork()
if pid == 0:
    time.sleep(.1); os.environ.update(PH_VIEW_LOG=log, PH_VIEW_OPEN=os.environ.get("PH_VIEW_OPEN", "/usr/bin/true")); os.execv(exe, [exe] + args)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
pics, rows, buf, clip = {}, {}, b"", []
def pump(sec):
    global buf
    end = time.time() + sec
    while time.time() < end:
        if not select.select([fd], [], [], max(0, end - time.time()))[0]: continue
        try: b = os.read(fd, 65536)
        except OSError: return False
        if b"\x1b[16t" in b: os.write(fd, f"\x1b[6;{CH};{CW}t".encode())
        buf += b
        while True:
            m = re.match(rb"(.*?)(\x1b_G(.*?)\x1b\\|\x1b\]52;c;(.*?)\x1b\\|\x1b\[(\d+);1H(?:\x1b\[0m)?\x1b\[38;2;(\d+);(\d+);(\d+)m([^\x1b]*))(?=\x1b)", buf, re.S)
            if not m: break
            buf = buf[m.end():]
            if m[3] is not None:
                head, _, data = m[3].partition(b";"); k = dict(x.split("=") for x in head.decode().split(","))
                if k["a"] == "t": pics[int(k["i"])] = Image.frombytes("RGBA", (int(k["s"]), int(k["v"])), open(base64.b64decode(data), "rb").read())
                if k["a"] == "d": pics.pop(int(k["i"]), None)
            elif m[4] is not None: clip.append(base64.b64decode(m[4]).decode())
            else: rows[int(m[5]) - 1] = (int(m[6]) << 16 | int(m[7]) << 8 | int(m[8]), m[9].decode())
    return True
def shot(to):
    im = Image.new("RGB", (COLS * CW, ROWS * CH))
    for y, (n, t) in rows.items():
        if t.startswith("\U0010EEEE") and n in pics:
            r = MARKS.index(t[1]); im.paste(pics[n].crop((0, r * CH, COLS * CW, (r + 1) * CH)).convert("RGB"), (0, y * CH))
    im.save(to)
m = lambda b, x, y, e: os.write(fd, f"\x1b[<{b};{x};{y}{e}".encode())
pump(2 if "--webkit" in args or args[0].endswith("html") else .6)
for s in steps:
    if s[0] == "~": pump(float(s[1:])); continue
    if s[0] == "!": shot(s[1:] + ".png"); continue
    if s[0] == "@" and len(s) > 1:
        a, _, b = s[1:].partition(">"); x, y = map(int, a.split(",")); m(0, x, y, "M")
        if b:
            u, v = map(int, b.split(","))
            for i in range(1, 11): m(32, x + (u - x) * i // 10, y + (v - y) * i // 10, "M"); pump(.02)
            x, y = u, v
        m(0, x, y, "m")
    else: os.write(fd, {"<Esc>": b"\x1b", "<CR>": b"\r", "<BS>": b"\x7f"}.get(s, s.encode()))
    pump(.5)
shot(out); status = rows.get(ROWS - 1, (0, ""))[1].strip()
os.system(f"ps -o rss= -p {pid} | awk '{{print \"viewer rss\", int($1/1024), \"MB\"}}'")
try: os.write(fd, b"\x1bq"); pump(.5)
except OSError: pass
try: os.kill(pid, 15)
except OSError: pass
os.waitpid(pid, 0)
print("status:", status); print("copied:", clip); print(open(log).read() if os.path.exists(log) and os.environ.get("LOG") else "")
