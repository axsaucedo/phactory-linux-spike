#!/usr/bin/env python3
"""Save, kill, restore as a metamorphic check on tmux, in the tmux-resurrect file format.

For each snapshot (read-only): restore it into a private tmux server with
folders mapped to scratch folders and every command replaced by a harmless one, save, kill the
server, restore from our own save, save again. Checks: restore(snapshot) keeps windows, panes,
layouts and folders; and save(restore(save)) == save.

Usage: resurrect.py [N]   (the N newest snapshots, default 5)
"""
import glob, hashlib, os, re, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness as h

SOCK = "oracle-rs%d" % h.PID
ROOT = os.path.join(h.TMP, "rs")


def tm(*a):
    return subprocess.run(["tmux", "-L", SOCK, "-f", "/dev/null"] + list(a), capture_output=True, text=True).stdout


def scratch_dir(path):
    d = os.path.join(ROOT, hashlib.sha1(path.encode()).hexdigest()[:10])
    os.makedirs(d, exist_ok=True); return d


def parse(text):
    wins, panes = {}, []
    for line in text.splitlines():
        f = line.split("\t")
        if f[0] == "window": wins[(f[1], int(f[2]))] = {"name": f[3], "layout": f[6], "active": f[4] == "1"}
        elif f[0] == "pane": panes.append({"s": f[1], "w": int(f[2]), "p": int(f[5]), "dir": f[7].lstrip(":"), "cmd": f[9]})
    return wins, panes


def restore(text, mapdirs):
    tm("kill-server")
    wins, panes = parse(text)
    for i, (key, w) in enumerate(sorted(wins.items())):
        s, idx = key
        size = w["layout"].split(",")[1]  # e.g. 272x70
        cols, rows = size.split("x")
        ps = sorted([p for p in panes if (p["s"], p["w"]) == key], key=lambda p: p["p"])
        d0 = scratch_dir(ps[0]["dir"]) if mapdirs else ps[0]["dir"]
        if subprocess.run(["tmux", "-L", SOCK, "has-session", "-t", "=" + s], capture_output=True).returncode != 0:
            tm("new-session", "-d", "-s", s, "-x", cols, "-y", rows, "-n", "__dummy", "sh")
            # Not window-size manual: with no client attached, tmux 3.4 then segfaults in
            # clients_calculate_size on the next new-window (found by this check, 2026-12-20;
            # fixed upstream in 3.7).
            tm("set", "-g", "automatic-rename", "off")
            tm("set", "-g", "pane-base-index", "1")
        tm("set", "-g", "default-size", "%sx%s" % (cols, rows))
        tm("new-window", "-d", "-t", "%s:%d" % (s, idx), "-c", d0, "-n", w["name"], "sh")
        tm("resize-window", "-t", "%s:%d" % (s, idx), "-x", cols, "-y", rows)
        for p in ps[1:]:
            tm("split-window", "-d", "-t", "%s:%d" % (s, idx), "-c", scratch_dir(p["dir"]) if mapdirs else p["dir"], "sh")
        tm("select-layout", "-t", "%s:%d" % (s, idx), w["layout"])
    for s in {k[0] for k in wins}: tm("kill-window", "-t", s + ":__dummy")


def save():
    out = []
    for l in tm("list-windows", "-a", "-F", "window\t#{session_name}\t#{window_index}\t#{window_name}\t#{window_active}\t:#{window_flags}\t#{window_layout}\toff").splitlines():
        out.append(l)
    for l in tm("list-panes", "-a", "-F", "pane\t#{session_name}\t#{window_index}\t#{window_active}\t:#{window_flags}\t#{pane_index}\t\t:#{pane_current_path}\t#{pane_active}\t#{pane_current_command}\t:").splitlines():
        out.append(l)
    return "\n".join(sorted(out))


def norm(layout):
    """Drop the checksum and the pane ids, which legitimately change on restore."""
    return re.sub(r"(\d+x\d+,\d+,\d+),\d+", r"\1", layout.split(",", 1)[1])


def shape(text, mapdirs=False):
    wins, panes = parse(text)
    return ({k: norm(w["layout"]) for k, w in wins.items()},
            sorted(((p["s"], p["w"], p["p"]), scratch_dir(p["dir"]) if mapdirs else p["dir"]) for p in panes))


def main(n):
    snaps = sorted(glob.glob(os.path.expanduser("~/.local/share/tmux/resurrect/tmux_resurrect_*.txt")))[-n:]
    tot = {"snapshots": 0, "windows": 0, "panes": 0, "layout_ok": 0, "dirs_ok": 0, "roundtrip_ok": 0}
    for f in snaps:
        t0 = time.time()
        real = open(f).read()
        restore(real, mapdirs=True); time.sleep(0.3)
        s1 = save()
        L0, D0 = shape(real, mapdirs=True); L1, D1 = shape(s1)
        lay_ok = sum(1 for k in L0 if L1.get(k) == L0[k])
        dirs_ok = sum(1 for a, b in zip(D0, D1) if a == b)
        tm("kill-server"); time.sleep(0.2)
        restore(s1, mapdirs=False); time.sleep(0.3)
        s2 = save(); tm("kill-server")
        rt = s1 == s2
        tot["snapshots"] += 1; tot["windows"] += len(L0); tot["panes"] += len(D0)
        tot["layout_ok"] += lay_ok; tot["dirs_ok"] += dirs_ok; tot["roundtrip_ok"] += rt
        print("%s windows %d layouts kept %d panes %d folders kept %d save-restore-save identical %s (%.1fs)" % (
            os.path.basename(f)[15:30], len(L0), lay_ok, len(D0), dirs_ok, rt, time.time() - t0), flush=True)
        if lay_ok < len(L0):
            for k in L0:
                if L1.get(k) != L0[k]: print("   layout differs", k, L0[k][:60], "->", (L1.get(k) or "")[:60])
    print(tot)


if __name__ == "__main__":
    main(int(sys.argv[1]) if len(sys.argv) > 1 else 5)
