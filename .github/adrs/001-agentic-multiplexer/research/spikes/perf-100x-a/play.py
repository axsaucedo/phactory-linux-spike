#!/usr/bin/env python3
"""The program in the test window. It shows the "work" screen of record.py and then does what tmp/play/ctl says, a line:
  still            nothing
  clock HZ         the daemon's clock, colours and flow as palette entries, as ph sends them
  poke HZ          an escape that changes nothing: Ghostty draws a picture and builds no cell anew
  cell HZ          one cell in another colour
  loop NAME        a recording, over and over; NAME-from.json, if there is one, is the screen it starts from
  show NAME HZ     that screen, and pokes
It ends by itself after 25 minutes, or when ctl says quit."""
import base64, json, os, pathlib, sys, time, tty
DIR = pathlib.Path(sys.argv[1]); fd = sys.stdout.fileno()
def rec(n): return [(ms / 1000, base64.b64decode(b)) for ms, b in json.loads((DIR / f"{n}.json").read_text())]
def put(b):
    while b: b = b[os.write(fd, b):]
tty.setraw(0); put(b"\x1b[?1049h\x1b[?25h")
for _, b in rec("work"): put(b)
end = time.time() + 1500; said = ["still"]; n = 0
def ctl():
    try: return (DIR / "ctl").read_text().split() or said      # empty while it is being written
    except FileNotFoundError: return ["still"]
while time.time() < end:
    c = ctl()
    if c != said:
        said = c; at = t0 = time.time(); r = rec(c[1]) if c[0] == "loop" else []; i = 0
        if c[0] in ("loop", "show") and (DIR / f"{c[1]}-from.json").exists(): put(b"\x1b[2J"); [put(b) for _, b in rec(c[1] + "-from")]
        elif c[0] in ("clock", "poke", "cell"): [put(b) for _, b in rec("work")]
    if c[0] == "quit": break
    if c[0] == "still": time.sleep(0.1); continue
    if c[0] == "loop":
        if i == len(r): i = 0; t0 = time.time() + 0.2
        time.sleep(max(0, t0 + r[i][0] - time.time())); put(r[i][1]); i += 1; continue
    n += 1; ms = int((time.time() - t0) * 1000) + 5000
    if c[0] == "clock": put(b"\x1b]4;17;#%06x;34;#%06x;37;#%06x\x1b\\" % (ms & 0xffffff, (int(ms / 9000 % 1 * 65535) << 8) | 255, ms // 4))
    elif c[0] in ("poke", "show"): put(b"\x1b[m")
    elif c[0] == "cell": put(b"\x1b7\x1b[1;2H\x1b[48;2;%d;0;0m \x1b[m\x1b8" % (n % 60))
    at += 1 / float(c[-1]); time.sleep(max(0, at - time.time()))
