#!/usr/bin/env python3
"""Merged timeline of OSC 7501 records, hooks and session file / rollout changes. Usage: osc_timeline.py <log>"""
import json, sys
t0 = None
for l in open(sys.argv[1]):
    r = json.loads(l)
    s = r["src"]
    if s in ("procs", "screen", "query", "claude_tail"):
        continue
    t0 = t0 or r["ts"]
    t = f"{r['ts'] - t0:7.2f}"
    if s == "osc7501":
        v = r["value"]
        print(t, "OSC7501 ", v.get("state"), v.get("kind", ""), ("id=" + v["id"]) if "id" in v else "", (v.get("msg") or v.get("title") or "")[:50])
    elif s == "hook":
        print(t, "  HOOK  ", r["hook_event_name"], r.get("tool_name") or r.get("notification_type") or "", "[child]" if r.get("entrypoint") not in (None, "cli") else "")
    elif s == "mark":
        print(t, "=====", r["value"])
    elif s in ("claude_session", "codex_tail"):
        print(t, "    FILE", r["value"])
    else:
        print(t, s, str(r.get("value"))[:80])
