"""Reference replayer: feed a recording into a pane of our own tmux server (-L emu-replay) and dump per FORMAT.md.

Usage: tmux_replay.py dump <recdir> <outdir>
       tmux_replay.py roundtrip <recdir> <outdir>   (serialise = capture-pane -e plus cursor move)
"""
import json, os, re, subprocess, sys, time

SOCK = "emu-replay"
TMP = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../../../../../tmp/tmux-replay"))


def tmux(*a, check=True):
    return subprocess.run(["tmux", "-L", SOCK, *a], capture_output=True, text=True, check=check).stdout


def events(rec):
    ev = []
    for line in open(os.path.join(rec, "events.tsv")):
        off, kind, arg = line.rstrip("\n").split("\t")
        ev.append((int(off), kind, arg))
    return ev


SGR = re.compile(r"\x1b\[([0-9;:]*)m")


def parse_capture(text, cols, rows):
    """capture-pane -e output -> (lines, attrs)."""
    fg, bg, fl = "d", "d", set()
    lines, attrs = [], []
    for raw in text.split("\n")[:rows]:
        out, at, i = [], [], 0
        while i < len(raw):
            m = SGR.match(raw, i)
            if m:
                ps = [p for p in re.split(r"[;]", m.group(1))] or ["0"]
                j = 0
                while j < len(ps):
                    p = ps[j]
                    sub = p.split(":")
                    n = int(sub[0]) if sub[0] else 0
                    if n == 0: fg, bg, fl = "d", "d", set()
                    elif n == 1: fl.add("b")
                    elif n == 2: fl.add("f")
                    elif n == 3: fl.add("i")
                    elif n == 4: (fl.discard("u") if len(sub) > 1 and sub[1] == "0" else fl.add("u"))
                    elif n == 7: fl.add("r")
                    elif n == 22: fl.discard("b"); fl.discard("f")
                    elif n == 23: fl.discard("i")
                    elif n == 24: fl.discard("u")
                    elif n == 27: fl.discard("r")
                    elif 30 <= n <= 37: fg = f"i{n-30}"
                    elif 40 <= n <= 47: bg = f"i{n-40}"
                    elif 90 <= n <= 97: fg = f"i{n-90+8}"
                    elif 100 <= n <= 107: bg = f"i{n-100+8}"
                    elif n == 39: fg = "d"
                    elif n == 49: bg = "d"
                    elif n in (38, 48, 58):
                        if ps[j + 1] == "5":
                            c = f"i{int(ps[j+2])}"; j += 2
                        else:
                            c = "r%02x%02x%02x" % tuple(int(x) for x in ps[j+2:j+5]); j += 4
                        if n == 38: fg = c
                        elif n == 48: bg = c
                    j += 1
                i = m.end(); continue
            if raw[i] == "\x1b":  # other escapes (hyperlinks etc.) - skip OSC ... ST/BEL
                m2 = re.match(r"\x1b\][^\x07\x1b]*(\x07|\x1b\\)", raw[i:])
                i += m2.end() if m2 else 1; continue
            ch = raw[i]; i += 1
            out.append(ch)
            a = f"{fg}|{bg}|" + "".join(x for x in "bfiur" if x in fl)
            import unicodedata
            if unicodedata.combining(ch) or ch in "\u200d\ufe0f":
                continue
            at.append(a)
            if unicodedata.east_asian_width(ch) in "WF":
                at.append(a)
        lines.append("".join(out).rstrip(" "))
        attrs.append((at + ["d|d|"] * cols)[:cols])
    while len(lines) < rows:
        lines.append(""); attrs.append(["d|d|"] * cols)
    return lines, attrs


def snapshot():
    cols, rows, cy, cx, hist = map(int, tmux("display", "-p", "-t", "r", "#{pane_width} #{pane_height} #{cursor_y} #{cursor_x} #{history_size}").split())
    cap = tmux("capture-pane", "-p", "-e", "-N", "-t", "r")
    lines, attrs = parse_capture(cap, cols, rows)
    return {"cols": cols, "rows": rows, "cursor": [cy, cx], "lines": lines, "attrs": attrs, "history": hist}, cap


def play(rec, out, roundtrip=False):
    os.makedirs(out, exist_ok=True)
    d = os.path.join(TMP, "segs-" + os.path.basename(rec.rstrip("/")))
    os.makedirs(d, exist_ok=True)
    for f in os.listdir(d):
        os.remove(os.path.join(d, f))
    data = open(os.path.join(rec, "stream.bin"), "rb").read()
    ev = events(rec)
    offs = sorted(set(o for o, _, _ in ev if o > 0) | {len(data)})
    prev = 0
    for i, o in enumerate(offs):
        open(os.path.join(d, f"seg{i}"), "wb").write(data[prev:o]); prev = o
    player = f"stty raw -echo -opost; for i in $(seq 0 {len(offs)-1}); do cat {d}/seg$i; touch {d}/done$i; while [ ! -f {d}/go$i ]; do sleep 0.02; done; done; sleep 100000"
    cols, rows = ev[0][2].split()
    tmux("kill-server", check=False)
    tmux("-f", "/dev/null", "new-session", "-d", "-s", "r", "-x", cols, "-y", rows, player, ";",
         "set", "-g", "status", "off", ";", "set", "-g", "window-size", "manual", ";", "set", "-g", "history-limit", "10000")
    k = 0
    for i, o in enumerate(offs):
        while not os.path.exists(os.path.join(d, f"done{i}")):
            time.sleep(0.02)
        time.sleep(0.3)
        for off, kind, arg in ev:
            if off != o:
                continue
            if kind == "cp":
                snap, cap = snapshot()
                if not roundtrip:
                    json.dump(snap, open(os.path.join(out, f"{k}.json"), "w"))
                k += 1
            elif kind == "resize":
                c, r = arg.split()
                tmux("resize-window", "-t", "r", "-x", c, "-y", r)
                time.sleep(0.3)
        open(os.path.join(d, f"go{i}"), "w").close()
    if roundtrip:
        snap, cap = snapshot()
        cy, cx = snap["cursor"]
        serial = ("\x1b[H\x1b[2J" + cap.rstrip("\n").replace("\n", "\r\n") + f"\x1b[0m\x1b[{cy+1};{cx+1}H").encode()
        open(os.path.join(out, "serial.bin"), "wb").write(serial)
        json.dump(snap, open(os.path.join(out, "orig.json"), "w"))
        rt = os.path.join(TMP, "rt-" + os.path.basename(rec.rstrip("/")))
        os.makedirs(rt, exist_ok=True)
        open(os.path.join(rt, "stream.bin"), "wb").write(serial)
        open(os.path.join(rt, "events.tsv"), "w").write(f"0\tinit\t{snap['cols']} {snap['rows']}\n{len(serial)}\tcp\tend\n")
        play(rt, os.path.join(out, "rt"))
        os.replace(os.path.join(out, "rt", "0.json"), os.path.join(out, "rt.json"))
        os.rmdir(os.path.join(out, "rt"))
    tmux("kill-server", check=False)


if __name__ == "__main__":
    cmd, rec, out = sys.argv[1:4]
    play(os.path.abspath(rec), os.path.abspath(out), roundtrip=(cmd == "roundtrip"))
