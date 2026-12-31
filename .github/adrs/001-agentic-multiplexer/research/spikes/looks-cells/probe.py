#!/usr/bin/env python3
"""Which building blocks of the kitty graphics protocol does this terminal give us? Run inside it.
Draws a labelled test card, asks the terminal questions, writes the answers to tmp/probe.json."""
import base64, fcntl, json, os, select, struct, sys, termios, time, tty, zlib
out = sys.argv[1]
fd = 0
old = termios.tcgetattr(fd); tty.setraw(fd)
def w(b): 
    while b: b = b[os.write(1, b):]
def ask(q, end, t=1.0):
    w(q); r = b""; t0 = time.time()
    while time.time() - t0 < t and end not in r:
        if select.select([fd], [], [], 0.05)[0]: r += os.read(fd, 65536)
    return r, (time.time() - t0) * 1000
rows, cols, xp, yp = struct.unpack("HHHH", fcntl.ioctl(1, termios.TIOCGWINSZ, b"\0" * 8))
cw, ch = xp // cols, yp // rows
def img(i, W, H, px, extra=""):
    data = base64.b64encode(zlib.compress(bytes(px))).decode()
    n = 4096; parts = [data[k:k+n] for k in range(0, len(data), n)]
    for k, p in enumerate(parts):
        m = int(k < len(parts) - 1)
        head = f"a=t,q=2,f=32,o=z,i={i},s={W},v={H}{extra},m={m}" if k == 0 else f"m={m},q=2"
        w(f"\x1b_G{head};{p}\x1b\\".encode())
def place(i, p, x, y, z=0, more=""):
    w(f"\x1b[{y//ch+1};{x//cw+1}H\x1b_Ga=p,q=2,C=1,i={i},p={p},X={x%cw},Y={y%ch},z={z}{more}\x1b\\".encode())
res = {"cols": cols, "rows": rows, "cell_px": [cw, ch]}
res["da"] = repr(ask(b"\x1b[>q\x1b[c", b"c")[0])
time.sleep(.2)
r, ms = ask(b"\x1b_Gi=9,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c", b"c"); res["query"] = repr(r); res["query_ms"] = round(ms, 2)
w(b"\x1b[?1049h\x1b[?25l\x1b[H\x1b[2J")
def t(r, c, s): w(f"\x1b[{r};{c}H{s}\x1b[0m".encode())
# 1 colour: the same sRGB number as a cell and as an image, side by side
img(1, 200, 60, [2, 200, 62, 255] * 200 * 60)
t(1, 1, "1 colour: cell | image"); [t(2 + k, 1, "\x1b[48;2;2;200;62m" + " " * 10) for k in range(2)]
place(1, 1, 10 * cw, ch, 0, f",w={10*cw if 10*cw<200 else 200},h=60")
# 2 z order: translucent red over/under text, over/under a cell background
img(2, 1, 1, [255, 0, 0, 140])
t(5, 1, "2 z: under text, over background | over text | under background")
for k, z in enumerate((-1, 1, -1073741825)):
    t(6, 1 + 22 * k, "plain \x1b[48;2;0;0;160mwith bg\x1b[0m text")
    place(2, k + 1, 22 * k * cw, 5 * ch, z, ",c=20,r=1")
# 3 pixel-exact crop: widths 101..104 px stacked
t(8, 1, "3 crop to 101,121,141 px wide at x+3")
for k in range(3): place(1, 10 + k, 3, 8 * ch + k * 12, 0, f",w={101+20*k},h=8")
# 4 smooth scaling with a transparent margin in the texture: box sizes that are not whole cells
W, H, M = 200, 60, 60
px = bytearray()
for y in range(H + M):
    for x in range(W + M):
        inside = x < W and y < H
        px += bytes([240, 240, 240, 255] if inside and (x // 10 + y // 10) % 2 else [60, 90, 200, 255] if inside else [0, 0, 0, 0])
img(3, W + M, H + M, px)
t(12, 1, "4 continuous scale by source margin: 100% 93% 87% 75%")
x = 0
for k, s in enumerate((1, .93, .87, .75)):
    dw, dh = W * s, H * s
    c = -(-int(dw) // cw) + 0; r = -(-int(dh) // ch)
    place(3, k + 1, x, 12 * ch, 0, f",c={c},r={r},w={round(c*cw/s)},h={round(r*ch/s)}")
    x += (c + 2) * cw
# 5 the terminal's own animation: 8 frames, no bytes from us after this
img(5, 100, 30, [255, 0, 0, 255] * 3000)
for f in range(1, 8):
    d = base64.b64encode(zlib.compress(bytes([255 - 32 * f, 32 * f, 80, 255] * 3000))).decode()
    w(f"\x1b_Ga=f,q=2,i=5,f=32,o=z,s=100,v=30,z=100;{d}\x1b\\".encode())
w(b"\x1b_Ga=a,i=5,r=1,z=100\x1b\\\x1b_Ga=a,i=5,s=3,v=1\x1b\\")
t(16, 1, "5 terminal-run animation"); place(5, 1, 0, 16 * ch)
w(b"\x1b[?2026$p"); res["2026"] = repr(ask(b"", b"y")[0])
# 6 round trip of 2000 placement moves: how fast can it take them
N = 2000; t0 = time.time(); buf = b""
for k in range(N):
    buf += f"\x1b[20;1H\x1b_Ga=p,q=2,C=1,i=1,p=50,X={k%cw},w={50+k%50},h=20\x1b\\".encode()
w(buf); ask(b"\x1b[c", b"c", 5); res["moves_per_s"] = round(N / (time.time() - t0)); res["bytes_per_move"] = len(buf) // N
t(19, 1, f"6 {res['moves_per_s']} moves/s")
for via in ("d", "s"):
    big = bytes([10, 20, 30, 255]) * (1500 * 1000); t0 = time.time()
    if via == "d": img(60, 1500, 1000, big)
    else:
        from multiprocessing import shared_memory, resource_tracker
        m = shared_memory.SharedMemory(create=True, size=len(big), name="phprobe"); m.buf[:len(big)] = big
        w(f"\x1b_Ga=t,q=2,f=32,t=s,i=61,s=1500,v=1000,S={len(big)};{base64.b64encode(b'phprobe').decode()}\x1b\\".encode())
    ask(b"\x1b[c", b"c", 5); res["upload_6MB_ms_" + via] = round((time.time() - t0) * 1000, 1)
r, _ = ask(b"\x1b_Ga=p,i=61,C=1,w=1,h=1\x1b\\\x1b[c", b"c"); res["shm_ok"] = repr(r)
try: resource_tracker.unregister("/phprobe", "shared_memory")
except Exception: pass
json.dump(res, open(out, "w"), indent=1)
time.sleep(float(sys.argv[2]))
w(b"\x1b[?1049l\x1b[?25h"); termios.tcsetattr(fd, termios.TCSADRAIN, old)
