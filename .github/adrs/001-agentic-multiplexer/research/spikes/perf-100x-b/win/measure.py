#!/usr/bin/env python3
"""Measures what a picture costs in a real Ghostty window: usage measure.py PLAN [SECONDS]

Opens ONE Ghostty window of its own in the background (never activated, no Apple events), at a large
size, with a daemon of its own on ~/.ph-pfb-win.sock, and logs the app in front every second into
tmp/win/front.log from before the window opens until after it is gone. For every line of PLAN
("name: shader files...", or "name: -" for none) it writes the config again, has Ghostty read it (SIGUSR2),
and measures each state for SECONDS: the GPU time of our Ghostty (ioreg, accumulatedGPUTime), its CPU time
(ps), what ph sent, and with counter.glsl in the chain the pictures Ghostty drew (two captures of our own
window, by its id). In a name: +nobg leaves the background picture out, +cells is `ph look shader=off`, +plain is `cursor=plain`,
+still is `colours=off` and then pictures asked for without ph, 30 a second: by a number for the shader
(tick30) and by one cell written again (cell30). Words after the name, like REST=100, go into the file of
knobs that the scratch daemon of this branch reads (`knob` in src/fx.rs), and only=rest,work names the states
to measure: rest, work (one agent), tab and pane (a switch every 0.45 s), type (8 keys a second), ask (an agent
has a question). "sent" counts reads from ph, and a frame of many cells comes in several. Everything it starts it stops, by pid.
"""
import base64, json, os, pathlib, re, signal, subprocess, sys, time, zlib
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[6]
TMP = ROOT / "tmp/win"; TMP.mkdir(parents=True, exist_ok=True)
PH, FAKE = ROOT / "target/release/ph", ROOT / "target/tools/release/phfake"
PY = sys.executable
SOCK = os.path.expanduser("~/.ph-pfb-win.sock")
ENV = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX"))}
SECS = float(sys.argv[2]) if len(sys.argv) > 2 else 8.0

def do(op, **k):
    if "data" in k: k["data"] = base64.b64encode(k["data"].encode()).decode()
    r = json.loads(subprocess.run([PH, "do", SOCK, json.dumps({"op": op, **k})], capture_output=True, text=True, env=ENV, timeout=10).stdout)
    if not r["ok"]: raise SystemExit(f"{op} {k}: {r['err']}")
def agent(op, name, **k): do(op, name=name, argv=[str(FAKE), "agent"], cwd=str(TMP), **k)
def say(pane, what): do("send", pane=pane, data=what + "\r")

def gpu_ns(pid):
    out = subprocess.run(["ioreg", "-r", "-d", "1", "-w", "0", "-c", "AGXDeviceUserClient"], capture_output=True, text=True, timeout=20).stdout
    return sum(int(n) for block in out.split("+-o ") if f'"pid {pid},' in block for n in re.findall(r'"accumulatedGPUTime"=(\d+)', block))
def cpu_s(pid):
    t = subprocess.run(["ps", "-p", str(pid), "-o", "cputime="], capture_output=True, text=True).stdout.strip().split(":")
    return sum(float(x) * 60 ** i for i, x in enumerate(reversed(t)))
def sent(t0, t1):
    rows = [l.split() for l in (TMP / "proxy.log").read_text().splitlines()]
    rows = [r for r in rows if len(r) == 3 and t0 <= float(r[0]) < t1]
    return len(rows), sum(int(r[1]) for r in rows)
def drawn(wid):
    """iFrame, from the squares counter.glsl draws."""
    from PIL import Image
    f = TMP / "count.png"; subprocess.run(["screencapture", "-x", "-o", "-l", str(wid), str(f)], timeout=20)
    im = Image.open(f).convert("L"); w, h = im.size
    for y in (h - 4, 4):
        bits = [im.getpixel((64 + 8 * i + 4, y)) for i in range(24)]
        if all(b < 40 or b > 215 for b in bits) and any(b > 215 for b in bits): return sum(1 << i for i, b in enumerate(bits) if b > 215)
    return None

def config(shaders, bg=True):
    sid = "%08x" % zlib.crc32((ROOT / "shader/phactory.glsl").read_bytes())
    lines = ["window-save-state = never", "quit-after-last-window-closed = true", "confirm-close-surface = false", "auto-update = off",
             'font-family = "MesloLGS NF"', "font-feature = -dlig", "font-size = 13", "adjust-underline-position = 8", "macos-titlebar-style = hidden",
             "window-width = 169", "window-height = 51", "window-padding-balance = true", "window-padding-color = extend", "window-padding-x = 0", "window-padding-y = 0",
             "window-position-x = 160", "window-position-y = 100", "window-theme = dark", "cursor-style-blink = false",
             "custom-shader-animation = false", f"env = PH_SHADER={sid}", f"env = PH_SOCK={SOCK}", f"env = PH_DIR={TMP}",
             f"command = direct:{PY} {HERE / 'proxy.py'} {TMP / 'proxy.log'} {PH} attach"]
    if not bg: lines.append("background-image =")
    lines += [f"custom-shader = {s}" for s in shaders]
    (TMP / "ghostty.cfg").write_text("\n".join(lines) + "\n")

def main():
    plan = [(l.split(":")[0].strip(), l.split(":", 1)[1].split()) for l in pathlib.Path(sys.argv[1]).read_text().splitlines() if l.strip() and not l.startswith("#")]
    (TMP / "knobs").write_text("")
    text = (ROOT / "shader/phactory.glsl").read_text()               # today's two files, as `ph setup` writes them
    (TMP / "today-1.glsl").write_text(text); (TMP / "today-2.glsl").write_text(text.replace("#define PART 1", "#define PART 2", 1))
    text = (HERE.parent / "shaders/mask.glsl").read_text()             # the same with the gate (mkmask.py)
    (TMP / "mask-1.glsl").write_text(text); (TMP / "mask-2.glsl").write_text(text.replace("#define PART 1", "#define PART 2", 1))
    watch = 'while :; do echo "$(date +%T) $(lsappinfo info -only pid $(lsappinfo front) | grep -o "pid = [0-9]*") $(lsappinfo info $(lsappinfo front) | head -1 | cut -d\\" -f2)"; sleep 1; done >> ' + str(TMP / "front.log")
    front = subprocess.Popen(["/bin/sh", "-c", watch], start_new_session=True)
    (TMP / "power").write_text("mains"); (TMP / "proxy.log").write_text("")
    d = subprocess.Popen([PH, "daemon", SOCK, TMP / "layout.json"], env={**ENV, "PH_DEFAULT_CMD": f"{FAKE} sh", "PH_POWER_FILE": str(TMP / "power"), "PH_X_KNOBS": str(TMP / "knobs")}, cwd=TMP, stderr=subprocess.DEVNULL)
    gpid = None
    try:
        end = time.time() + 10
        while not os.path.exists(SOCK) and time.time() < end: time.sleep(0.05)
        time.sleep(2.0)                                                # the watcher has the app in front before any window
        agent("newtab", "a")
        for new, of, how in (("b", "a", "h"), ("c", "b", "h"), ("d", "a", "v"), ("e", "b", "v"), ("f", "c", "v"), ("g", "a", "h"), ("h", "d", "h"), ("i", "e", "h"), ("j", "f", "h")): agent("split", new, pane=of, data=how)
        for n in ("t2", "t3", "t4", "t5"): agent("newtab", n)
        agent("split", "u", pane="t2", data="h"); do("focus", pane="a"); do("look", text="sidebar=on")
        for p in "abcdefghij":
            for t in ("cargo build --release", "   Compiling phactory v0.1.0", "make test: 184 passed, 0 failed", "git status", "On branch main, nothing to commit"): say(p, t)
        time.sleep(1.0)
        name, files = plan[0]; config([f for f in files if f != "-"], "+nobg" not in name)
        (TMP / "room").mkdir(exist_ok=True)
        subprocess.run(["open", "-g", "-n", "-a", "Ghostty", str(TMP / "room"), "--args", "--config-default-files=false", f"--config-file={TMP / 'ghostty.cfg'}"], env=ENV, timeout=20)
        end = time.time() + 15
        while time.time() < end and not gpid:
            out = subprocess.run(["pgrep", "-f", f"MacOS/ghostty.*{TMP / 'ghostty.cfg'}"], capture_output=True, text=True).stdout.split()
            gpid = int(out[0]) if out else None; time.sleep(0.2)
        if not gpid: raise SystemExit("no window")
        time.sleep(4.0)
        wins = [l.split() for l in subprocess.run([str(ROOT / "tmp/winid"), str(gpid)], capture_output=True, text=True).stdout.splitlines()]
        wid = max(wins, key=lambda w: float(w[5]) * float(w[6])) if wins else None
        print(f"{time.strftime('%T')} ghostty pid {gpid}, window {wid}", flush=True)
        others = [int(p) for p in subprocess.run(["pgrep", "-f", "MacOS/ghostty"], capture_output=True, text=True).stdout.split() if int(p) != gpid]
        print(f"{'':22}{'state':7}{'sent/s':>8}{'bytes/s':>9}{'drawn/s':>9}{'GPU ms/s':>10}{'GPU %':>7}{'ms/sent':>9}{'ms/drawn':>9}{'CPU %':>7}{'others %':>11}", flush=True)
        for name, files in plan:
            name, *knobs = name.split(); only = [k[5:].split(",") for k in knobs if k.startswith("only=")]
            (TMP / "knobs").write_text("\n".join(k for k in knobs if not k.startswith("only=")) + "\n")
            files = [f for f in files if f != "-"]; config(files, "+nobg" not in name); os.kill(gpid, signal.SIGUSR2); time.sleep(2.5)
            count = any("counter" in f for f in files)
            states = ["rest", "work", "tab", "pane", "type"]
            if "+cells" in name: do("look", text="shader=off"); time.sleep(1)
            if "+plain" in name: do("look", text="cursor=plain"); time.sleep(1)
            if "+still" in name: do("look", text="colours=off"); time.sleep(1); states = ["rest", "work", "tick30", "cell30"]
            for st in (only[0] if only else states):
                if st == "ask": say("c", "ask")                        # blocked: it breathes for 6 s
                if st == "work": say("b", "work"); time.sleep(1.0)
                g0, c0, o0, f0, t0 = gpu_ns(gpid), cpu_s(gpid), sum(gpu_ns(p) for p in others), drawn(wid[0]) if count else None, time.time()
                if st in ("tab", "pane"):
                    other = "t2" if st == "tab" else "f"; i = 0
                    while time.time() < t0 + SECS: do("focus", pane=other if i % 2 == 0 else "a"); i += 1; time.sleep(0.45)
                    if i % 2: do("focus", pane="a")
                elif st in ("tick30", "cell30"):
                    data = b"\x1b]4;17;#%d\x1b\\" if st == "tick30" else b"\x1b7\x1b[1;1H \x1b8"
                    with open(str(TMP / "proxy.log") + ".fifo", "w") as f: f.write(f"30 {SECS} {data.hex()}\n")
                    time.sleep(SECS + 0.2)
                elif st == "type":                                     # 8 keys a second into the pane in front
                    with open(str(TMP / "proxy.log") + ".fifo", "w") as f: f.write(f"k8 {SECS} 78\n")
                    time.sleep(SECS + 0.2)
                else: time.sleep(SECS)
                t1 = time.time(); f1, g1, c1, o1 = drawn(wid[0]) if count else None, gpu_ns(gpid), cpu_s(gpid), sum(gpu_ns(p) for p in others)
                dt = t1 - t0; n, by = sent(t0, t1); ms = (g1 - g0) / 1e6
                if st in ("tick30", "cell30"): n = int(30 * SECS)
                dr = f1 - f0 if f0 is not None and f1 is not None else None
                nan = float("nan")
                print(f"{name:22}{st:7}{n / dt:8.1f}{by / dt:9.0f}{(dr / dt if dr is not None else nan):9.1f}{ms / dt:10.1f}{ms / dt / 10:7.1f}{(ms / n if n else nan):9.2f}{(ms / dr if dr else nan):9.2f}{(c1 - c0) / dt * 100:7.1f}{(o1 - o0) / 1e7 / dt:11.1f}", flush=True)
                if st == "ask": say("c", "finish"); time.sleep(0.3); do("focus", pane="c"); do("focus", pane="a"); time.sleep(2.0)
                if st == "type": say("a", ""); time.sleep(0.3)
                if st == "work": say("b", "finish"); time.sleep(0.5); do("focus", pane="b"); do("focus", pane="a"); time.sleep(0.5)
            if "+cells" in name: do("look", text="shader=on")
            if "+plain" in name: do("look", text="cursor=sparks")
            if "+still" in name: do("look", text="colours=auto")
            time.sleep(0.5)
        if wid: subprocess.run(["screencapture", "-x", "-o", "-l", wid[0], str(TMP / "last.png")], timeout=20)
    finally:
        if gpid:
            try: os.kill(gpid, signal.SIGTERM)
            except ProcessLookupError: pass
        time.sleep(1.5)
        d.send_signal(signal.SIGTERM)
        try: d.wait(10)
        except subprocess.TimeoutExpired: d.kill()
        for f in (SOCK, SOCK + ".lock"): pathlib.Path(f).unlink(missing_ok=True)
        time.sleep(1.5); os.killpg(front.pid, signal.SIGTERM); front.wait(5)
        print(f"{time.strftime('%T')} stopped: ghostty {gpid}, daemon {d.pid}, watcher {front.pid}")
if __name__ == "__main__": main()
