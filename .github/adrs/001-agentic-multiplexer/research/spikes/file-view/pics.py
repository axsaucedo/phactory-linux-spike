#!/usr/bin/env python3
# pics.py DIR: scroll through the PNG strips that render.py made, in a pane of a ph with
# pictures.patch. j k, Space b, the wheel, g G, q. Each strip is one picture of the kitty
# protocol, given to the terminal once; what moves is placeholder characters.
import base64, fcntl, json, os, select, struct, sys, termios, time, tty
MARKS = [0x305,0x30D,0x30E,0x310,0x312,0x33D,0x33E,0x33F,0x346,0x34A,0x34B,0x34C,0x350,0x351,0x352,0x357,0x35B,0x363,0x364,0x365,0x366,0x367,0x368,0x369,0x36A,0x36B,0x36C,0x36D,0x36E,0x36F,0x483,0x484]
ROWS = len(MARKS)  # of a strip: 32
d = os.path.abspath(sys.argv[1]); info = json.load(open(d + "/info.json"))
rows, cols = struct.unpack("HHHH", fcntl.ioctl(0, termios.TIOCGWINSZ, b"\0" * 8))[:2]
cell = int(os.environ.get("CELL_H", 33)); total = info["height"] * 2 // cell + 1
out = lambda s: (sys.stdout.write(s), sys.stdout.flush())
sent, top = set(), 0
def give(n):
    if n in sent or n >= info["strips"]: return ""
    sent.add(n); i = 256 + n + 1
    path = base64.b64encode(f"{d}/{n:03}.png".encode()).decode()
    return f"\x1b_Ga=t,t=f,f=100,i={i},q=2;{path}\x1b\\\x1b_Ga=p,U=1,i={i},c={cols},r={ROWS},q=2\x1b\\"
def draw():
    s = "".join(give(n) for n in range(top // ROWS, (top + rows) // ROWS + 2)) + "\x1b[?2026h"
    for y in range(rows):
        n, r = divmod(top + y, ROWS)
        s += f"\x1b[{y+1};1H" + (f"\x1b[38;2;0;1;{n+1}m\U0010EEEE{chr(MARKS[r])}" + "\U0010EEEE" * (cols - 1) if n < info["strips"] else "\x1b[0m\x1b[K")
    out(s + "\x1b[0m\x1b[?2026l")
old = termios.tcgetattr(0); tty.setraw(0); out("\x1b[?1049h\x1b[?25l\x1b[?1000h\x1b[?1006h")
try:
    draw()
    while True:
        k = os.read(0, 4096).decode(errors="ignore"); step = 0
        if k in ("q", "\x1b", "\x03"): break
        step = {"j": 1, "k": -1, " ": rows - 2, "b": 2 - rows, "G": total, "g": -total}.get(k[-1:], 0) if "\x1b[<" not in k else 2 * (k.count("\x1b[<65;") - k.count("\x1b[<64;"))
        top = max(0, min(top + step, total - rows)); draw()
finally:
    out("".join(f"\x1b_Ga=d,d=I,i={257+n},q=2\x1b\\" for n in sent) + "\x1b[?1000l\x1b[?1006l\x1b[?25h\x1b[?1049l"); time.sleep(.05)
    termios.tcsetattr(0, termios.TCSADRAIN, old)
