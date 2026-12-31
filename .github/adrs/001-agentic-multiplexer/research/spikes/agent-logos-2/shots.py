#!/usr/bin/env python3
"""shots.py [window|tmux] [sizes]   runs play.sh with its window in the background and captures that window, by its id, into tmp/shots.
shots.py sheet          makes the contact sheets from them: media/contact-sheet.png with our marks, and tmp/contact-sheet-official.png,
                        which has the companies' logos and so never goes into the repository."""
import base64, json, os, pathlib, signal, subprocess, sys, threading, time
HERE = pathlib.Path(__file__).resolve().parent; W = HERE.parents[5]; TMP = W / "tmp"; SHOTS = TMP / "shots"; SHOTS.mkdir(exist_ok=True)
SOCK = os.path.expanduser("~/.ph-logos2.sock"); CFG = TMP / "play/ghostty.config"
def sh(*a, **k): return subprocess.run(a, capture_output=True, text=True, **k).stdout.strip()
def do(op, **k):
    if "data" in k: k["data"] = base64.b64encode(k["data"].encode()).decode()
    return sh(str(W / "target/release/ph"), "do", SOCK, json.dumps({"op": op, **k}))
def look(s): do("look", text=s)

def run(how, only=""):
    fronts, over = [], threading.Event()
    def watch():
        while not over.wait(0.1):
            f = sh("/bin/sh", "-c", "lsappinfo info -only name $(lsappinfo front)")
            if not fronts or fronts[-1] != f: fronts.append(f)
    w = threading.Thread(target=watch); w.start(); time.sleep(0.3)
    p = subprocess.Popen([str(HERE / "play.sh"), how], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env={"PLAY_COLS": "130", "PLAY_ROWS": "30", **os.environ, "PLAY_BACK": "pipe"})
    try:
        while (l := p.stdout.readline()) and "close it all" not in l: pass
        gh = sh("pgrep", "-f", f"MacOS/ghostty.*{CFG}").split()[0]; time.sleep(2)
        wid = sh(str(TMP / "winid"), gh).split("\n")[0].split()[0]
        def shot(n, wait=0.9): time.sleep(wait); subprocess.run(["screencapture", "-x", "-o", "-l", wid, str(SHOTS / f"{how}-{n}.png")], check=True)
        do("input", data="\x1b[I"); time.sleep(6)
        look("tools=off"); shot("today")
        for m in ("own", "on"):
            for st in ("tint", "dot", "glow"):
                if only: break
                look(f"tools={m} states={st} shader=on"); do("input", data="\x1b[I"); shot(f"{m}-{st}")
                if how == "tmux": continue
                do("focus", pane="t3"); shot(f"{m}-{st}-tab3"); do("focus", pane="a")
                do("input", data="\x01w"); shot(f"{m}-{st}-over"); do("input", data="\x1b"); time.sleep(0.5)
                look("shader=off"); shot(f"{m}-{st}-cells")
        if how == "window":
            look("shader=on tools=on states=tint"); do("focus", pane="m1"); shot("on-tint-many"); do("focus", pane="a")
            CFG.write_text(CFG.read_text() + "font-size = 19\n"); os.kill(int(gh), signal.SIGUSR2); shot("on-tint-font19", 2)
            CFG.write_text(CFG.read_text() + "font-size = 22\n"); os.kill(int(gh), signal.SIGUSR2)      # no room: one cell each
            for st in ("tint", "dot"): look(f"states={st}"); shot(f"on-{st}-tight", 2)
    finally:
        p.stdin.write("q\n"); p.stdin.close(); print(p.stdout.read(), p.wait(20)); over.set(); w.join(); print("in front meanwhile:", fronts)

def sheet():
    from PIL import Image, ImageDraw, ImageFont
    F = lambda n, b=0: ImageFont.truetype("/System/Library/Fonts/HelveticaNeue.ttc", n, index=b)
    ways = [("tint", "a. tint: the logo in the colour of the state"), ("dot", "b. dot: its own colours, and a dot for the state"), ("glow", "c. glow: its own colours, and the light of the tab for the state")]
    for m, out, title in (("own", HERE / "media/contact-sheet.png", "The state on the logo, with our own logos"), ("on", TMP / "contact-sheet-official.png", "The state on the logo, with the official ones. For your eyes only: not in the repository")):
        rows = [("today", "Today, for comparison")] + [(f"{m}-{k}", t) for k, t in ways] + [(f"{m}-{k}-tab3", f"{k}, another tab in front") for k, _ in ways] + [(f"{m}-{k}-cells", f"{k}, without the shader") for k, _ in ways]
        full = Image.open(SHOTS / f"window-{m}-tint.png"); W = full.width
        o = Image.new("RGB", (W * 2 + 120, 5200), (24, 24, 28)); d = ImageDraw.Draw(o); d.text((40, 30), title, font=F(44, 1), fill="white"); y = 110
        for s, what in rows:
            im = Image.open(SHOTS / f"window-{s}.png").convert("RGB"); d.text((40, y), what, font=F(30), fill=(200, 200, 210)); y += 46
            h = 420 if "tab3" not in s and "cells" not in s else 90
            o.paste(im.crop((0, 0, W, h)), (40, y)); bar = im.crop((150, 0, 150 + W // 2, 40)); o.paste(bar.resize((bar.width * 2, 80), 0), (W + 80, y))
            if h > 90: c = im.crop((0, 130, 540, 290)); o.paste(c.resize((c.width * 2, c.height * 2), 0), (W + 80, y + 95))
            y += h + 24
        o.crop((0, 0, o.width, y)).save(out); print(out, o.width, y)
sheet() if sys.argv[1:] == ["sheet"] else run(*(sys.argv[1:] or ["window"]))
