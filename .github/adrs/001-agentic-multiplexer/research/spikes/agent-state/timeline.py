#!/usr/bin/env python3
"""Print the log as a compact timeline, with the derived state next to the screen's state.

Usage: timeline.py <log> [from-mark] [to-mark]
"""
import json
import sys

from state import Tracker, screen_state

rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
start = sys.argv[2] if len(sys.argv) > 2 else None
stop = sys.argv[3] if len(sys.argv) > 3 else None
on = start is None
t0 = None
tr = Tracker()
for r in rows:
    if r["src"] == "mark":
        if r["value"] == start:
            on = True
        if stop and r["value"] == stop:
            on = False
    derived = tr.feed(r)
    if not on:
        continue
    t0 = t0 or r["ts"]
    dt = f"{r['ts'] - t0:7.2f}"
    s = r["src"]
    if s == "hook":
        extra = " ".join(str(r.get(k)) for k in ("notification_type", "tool_name", "agent_type", "reason", "source") if r.get(k))
        sub = " [child " + str(r.get("entrypoint")) + "]" if r.get("entrypoint") not in (None, "cli") else ""
        sub += " [agent]" if r.get("agent_id") else ""
        print(f"{dt} HOOK {r['harness']:6} {r['hook_event_name']:18} {extra}{sub}  sid={str(r.get('session_id'))[:8]}  => {derived}")
    elif s == "screen":
        print(f"{dt} SCREEN {r['key']} truth={screen_state(r.get('tail', []))}  | {' / '.join(x.strip()[:60] for x in r.get('tail', [])[-4:])}")
    elif s == "mark":
        print(f"{dt} ===== {r['value']}")
    elif s == "procs":
        print(f"{dt} PROCS {r['key']} {r['value'][:100]}")
    else:
        print(f"{dt} {s.upper()} {r.get('key')} {r.get('value')}  => {derived}")
