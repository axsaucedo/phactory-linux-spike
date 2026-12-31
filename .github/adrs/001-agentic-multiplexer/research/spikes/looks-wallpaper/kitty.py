#!/usr/bin/env python3
"""What if ph drew the picture itself, with the kitty graphics protocol? kitty.py measures it in a window of ours.
The picture lies under the text at 14%, and on top of it a lit copy in 8 strengths, of the eyes only or of everything.
`kitty.py paint still|eyes|all` is what runs inside that window."""
import base64, io, subprocess, sys, time
from PIL import Image, ImageDraw, ImageFilter
from stage import PICTURE, TMP
def png(im): b = io.BytesIO(); im.save(b, "PNG", compress_level=1); return b.getvalue()
def send(o, i, im):
    d = base64.b64encode(png(im)); n = 0
    for k in range(0, len(d), 4096): o.write(b"\x1b_G" + (b"a=t,f=100,q=2,i=%d," % i if k == 0 else b"") + b"m=%d;" % (k + 4096 < len(d)) + d[k:k + 4096] + b"\x1b\\"); n += 4096
    o.flush(); return n
def paint(what):
    from preview import cover
    import fcntl, struct, termios
    rows, cols, w, h = struct.unpack("HHHH", fcntl.ioctl(1, termios.TIOCGWINSZ, b"\0" * 8)); o = sys.stdout.buffer
    full = cover(Image.open(PICTURE).convert("RGB"), w, h); dim = full.point(lambda x: x * 0.14); sent = send(o, 1, dim)
    o.write(b"\x1b[?25l\x1b[2J\x1b[H\x1b_Ga=p,i=1,p=1,z=-1073741825,c=%d,r=%d,C=1,q=2\x1b\\" % (cols, rows) + (TMP / "talk.txt").read_bytes()); o.flush()
    if what != "still":
        z = max(w / 1200, h / 675); m = Image.new("L", (w, h), 255 if what == "all" else 0); x0, y0 = (w - 1200 * z) / 2, (h - 675 * z) / 2
        if what == "eyes":
            for x in (562, 640): ImageDraw.Draw(m).ellipse([x0 + (x - 24) * z, y0 + 172 * z, x0 + (x + 24) * z, y0 + 208 * z], fill=255)
            m = m.filter(ImageFilter.GaussianBlur(12))
        cw, ch = w // cols, h // rows; b = m.getbbox(); c0, r0, c1, r1 = b[0] // cw, b[1] // ch, -(-b[2] // cw), -(-b[3] // ch); box = (c0 * cw, r0 * ch, c1 * cw, r1 * ch)
        for k in range(8): im = full.copy(); im.putalpha(m.point(lambda x: x * (k + 1) // 24)); sent += send(o, 10 + k, im.crop(box))
        (TMP / "kitty-sent.txt").write_text(f"{sent / 1e6:.1f} MB sent"); n = 0
        while True:
            k = abs(n % 14 - 7); n += 1
            o.write(b"\x1b[?2026h\x1b_Ga=d,d=i,i=%d,q=2\x1b\\\x1b[%d;%dH\x1b_Ga=p,i=%d,p=1,z=-1073741824,C=1,q=2\x1b\\\x1b[?2026l" % (10 + abs((n - 2) % 14 - 7), r0 + 1, c0 + 1, 10 + k)); o.flush(); time.sleep(1 / 30)
    time.sleep(600)
def measure():
    from stage import Window, daemon, os, HERE
    from measure import cost
    d = daemon()
    try:
        for what in ("still", "eyes", "all"):
            w = Window(d, yours=False, light=False, chrome=False, loop="false", command=f"exec '{sys.executable}' -B '{HERE}/kitty.py' paint {what} 2>'{TMP}/kitty.err'")
            try:
                time.sleep(12); rss = int(subprocess.run(["ps", "-o", "rss=", "-p", str(w.pid)], capture_output=True, text=True).stdout) // 1024
                foot = [l for l in subprocess.run(["footprint", str(w.pid)], capture_output=True, text=True).stdout.splitlines() if "Footprint" in l]
                cost(w, f"kitty, {what}, rss {rss} MB, {foot[0].split('Footprint:')[-1].split('(')[0].strip() if foot else ''}"); w.shot(TMP / f"kitty-{what}.png")
            finally: w.close(); time.sleep(1)
    finally: d.close()
if __name__ == "__main__": paint(sys.argv[2]) if sys.argv[1:2] == ["paint"] else measure()
