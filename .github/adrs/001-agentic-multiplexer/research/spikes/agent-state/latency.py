#!/usr/bin/env python3
"""Per scenario: when did the screen change, and when did each source say so (seconds, + means after the screen).

Usage: latency.py <log>
Columns: screen time of the first change into a state, then the delay of the hook-derived state
and of the file source (Claude session file status / Codex rollout tail) for the same change.
"""
import json
import sys

from state import Tracker, screen_state

rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
tr = Tracker()
segs, cur = [], None
for r in rows:
    d = tr.feed(r)
    if r["src"] == "mark":
        cur = {"name": r["value"], "t0": r["ts"], "ev": []}
        segs.append(cur)
        continue
    if cur is None:
        continue
    if r["src"] == "screen":
        cur["ev"].append((r["ts"], "screen", screen_state(r.get("tail", []))))
    elif r["src"] == "hook" and d and not d.startswith("ignored"):
        cur["ev"].append((r["ts"], "hook", d.split()[0]))
    elif r["src"] == "claude_session":
        st = r["value"].split("|")[0]
        st = {"busy": "working", "waiting": "waiting", "idle": "idle", "shell": "idle"}.get(st, st)
        if "alive=False" in r["value"]:
            st = "gone"
        cur["ev"].append((r["ts"], "file", st))
    elif r["src"] == "codex_tail":
        v = r["value"]
        st = "working" if v.endswith("task_started") else "idle" if v.endswith(("task_complete", "turn_aborted")) else None
        if st:
            cur["ev"].append((r["ts"], "file", st))


def first(ev, src, states, after):
    for t, s, st in ev:
        if s == src and st in states and t >= after - 0.05:
            return t
    return None


def fmt(x, ref):
    return "  -   " if x is None or ref is None else f"{x - ref:+6.2f}"


print(f"{'scenario':22} {'change':18} {'screen@':>8} {'hook':>7} {'file':>7}")
for s in segs:
    ev = s["ev"]
    for label, sstates, hstates, fstates in (
        ("-> working", {"working"}, {"working"}, {"working"}),
        ("-> wait permission", {"waiting_permission"}, {"waiting_permission"}, {"waiting"}),
        ("-> wait user", {"waiting_user"}, {"waiting_user"}, {"waiting"}),
    ):
        ts = first(ev, "screen", sstates, s["t0"])
        if ts is None:
            continue
        print(f"{s['name']:22} {label:18} {ts - s['t0']:8.2f} {fmt(first(ev, 'hook', hstates, ts - 2), ts)} {fmt(first(ev, 'file', fstates, ts - 2), ts)}")
    # end of turn: last screen change into idle within the segment
    idle = [t for t, src, st in ev if src == "screen" and st == "idle"]
    work = [t for t, src, st in ev if src == "screen" and st != "idle"]
    if work and idle and idle[-1] > work[-1]:
        ts = min(t for t in idle if t > work[-1])
        print(f"{s['name']:22} {'-> idle':18} {ts - s['t0']:8.2f} {fmt(first(ev, 'hook', {'idle', 'gone'}, ts - 2), ts)} {fmt(first(ev, 'file', {'idle', 'gone'}, ts - 2), ts)}")
