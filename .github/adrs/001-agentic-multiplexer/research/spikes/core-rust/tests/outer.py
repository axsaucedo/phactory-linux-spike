"""Helpers: a private tmux server (-L r2rust, empty config) plays the owner's outer terminal.
The core-rust client runs inside it; we compare what tmux shows with the daemon's own screen."""
import json, os, subprocess, sys, time

ROOT = os.path.dirname(os.path.abspath(__file__))
W = subprocess.check_output(["git", "-C", ROOT, "rev-parse", "--show-toplevel"], text=True).strip()
BIN = os.environ.get("CORE_BIN", f"{W}/tmp/run/core-rust")
EMPTY = f"{W}/tmp/dev-null.conf"
open(EMPTY, "a").close()

def tmux(*a, check=True):
    return subprocess.run(["tmux", "-L", "r2rust", "-f", EMPTY, *a], capture_output=True, text=True, check=check).stdout

def core(*a):
    out = subprocess.check_output([BIN, *map(str, a)], text=True)
    try:
        return json.loads(out)
    except json.JSONDecodeError:
        return out

def outer_start(cmd, cols=120, rows=40, name="t"):
    tmux("kill-session", "-t", name, check=False)
    tmux("new-session", "-d", "-s", name, "-x", str(cols), "-y", str(rows), "env", "-u", "TMUX", *cmd)
    tmux("set", "-g", "escape-time", "0")

def keys(*k, name="t"):
    tmux("send-keys", "-t", name, *k)

def outer_screen(name="t"):
    rows = tmux("capture-pane", "-p", "-t", name).split("\n")
    cx, cy = tmux("display", "-p", "-t", name, "#{cursor_x},#{cursor_y}").strip().split(",")
    return [r.rstrip() for r in rows], [int(cx), int(cy)]

def compare(pane, name="t"):
    d = core("dump", pane)
    rows, cur = outer_screen(name)
    drows = d["rows"]
    n = max(len(drows), len(rows))
    diff = [i for i in range(n) if (drows[i] if i < len(drows) else "") != (rows[i] if i < len(rows) else "")]
    return {"text_rows_differ": len(diff), "first": diff[:5], "cursor_daemon": d["cursor"], "cursor_outer": cur,
            "verify": core("verify", pane)["diff"]}
