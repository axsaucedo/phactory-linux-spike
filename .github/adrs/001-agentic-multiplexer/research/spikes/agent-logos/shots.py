#!/usr/bin/env python3
"""shots.py NAME [--plain] [--config "key = value"]... [--modes a,b]   One Ghostty window of our own, in the background,
on the patched ph; every way in turn, captured by its window id into tmp/shots/NAME-MODE[-what].png."""
import os, pathlib, subprocess, sys, threading, time
import scene
from scene import TMP, HERE, sc
a = sys.argv[1:]; name = a.pop(0); extra = ""; plain = False; modes = "font blocks dots image real shader".split()
while a:
    k = a.pop(0)
    if k == "--config": extra += a.pop(0) + "\n"
    elif k == "--plain": plain = True          # a Ghostty without the shader
    else: modes = a.pop(0).split(",")
SHOTS = TMP / "shots"; SHOTS.mkdir(exist_ok=True); (TMP / "room").mkdir(exist_ok=True)
fronts = []; over = False
def front(): return subprocess.run("lsappinfo info -only pid $(lsappinfo front)", shell=True, capture_output=True, text=True).stdout.strip()
def watch():
    while not over:
        f = front()
        if not fronts or fronts[-1] != f: fronts.append(f)
        time.sleep(0.15)
w = threading.Thread(target=watch); w.start()
d = scene.start(); gh = None
try:
    ident = subprocess.run([str(HERE / "id.sh"), str(TMP / "ph/shader/phactory.glsl")], capture_output=True, text=True).stdout.strip()
    run = TMP / "room.sh"; run.write_text(f"unset TMUX\nexport PH_SOCK='{d.sock}' PH_DIR='{d.dir}' PH_SHADER={"" if plain else ident} LANG=en_US.UTF-8\nexec '{TMP}/ph/target/release/ph' attach\n")
    base = (HERE.parent / "looks-shader-2/ghostty.config").read_text().replace("custom-shader = @HERE@/phactory.glsl", "")
    cfg = TMP / f"window-{name}.config"; cfg.write_text(base + extra + ("" if plain else f"custom-shader = {TMP}/ph/shader/phactory.glsl\n") + f"command = direct:/bin/bash {run}\n")
    subprocess.run(["open", "-g", "-n", "-a", "Ghostty", str(TMP / "room"), "--args", "--config-default-files=false", f"--config-file={cfg}"], check=True)
    wid = None
    for _ in range(100):
        time.sleep(0.1); pid = subprocess.run(["pgrep", "-f", f"MacOS/ghostty.*{cfg}"], capture_output=True, text=True).stdout.split()
        if not pid: continue
        gh = int(pid[0]); out = subprocess.run([str(TMP / "winid"), pid[0]], capture_output=True, text=True).stdout.split("\n")[0].split()
        if out: wid = out[0]; break
    print("window", wid, out); time.sleep(1.5); scene.says(d); time.sleep(8)      # past the breaths of a blocked one
    def shot(what): subprocess.run(["screencapture", "-x", "-o", "-l", wid, str(SHOTS / f"{name}-{what}.png")], check=True)
    for m in modes:
        scene.mode(d, m); time.sleep(0.8); shot(m)
        if name == "main" and m in ("image", "shader", "real"):
            d.do("input", data="\x01w"); time.sleep(0.8); shot(m + "-over"); d.do("input", data="\x1b"); time.sleep(0.6)
            d.do("focus", pane="t3"); time.sleep(0.6); shot(m + "-tab3"); d.do("focus", pane="a"); time.sleep(0.5); shot(m + "-back")
        if name == "scroll":                      # the wheel over the sidebar, a tab that closes, a pane that opens
            for _ in range(5): d.do("input", data="\x1b[<65;10;8M"); time.sleep(0.1)
            time.sleep(0.5); shot(m + "-wheel"); d.do("kill", pane="t2"); d.agent("split", "x", pane="a", data="h"); time.sleep(0.1); shot(m + "-moving"); time.sleep(0.6); shot(m + "-after")
finally:
    if gh: os.kill(gh, 15)
    time.sleep(0.5); d.close(); over = True; w.join()
    print("our Ghostty:", gh, " in front meanwhile:", fronts)
