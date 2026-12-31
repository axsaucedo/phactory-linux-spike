#!/usr/bin/env python3
"""Hook recorder: append one JSON line per hook event to $AGENTSTATE_LOG.

Usage (as a hook command): rec.py <harness>
Reads the hook payload on stdin. Never prints anything, never blocks.
"""
import json
import os
import subprocess
import sys
import time

KEEP = ("session_id", "hook_event_name", "notification_type", "matcher", "agent_id", "agent_type",
        "tool_name", "tool_use_id", "turn_id", "permission_mode", "reason", "source", "stop_hook_active",
        "background", "task_id", "message", "title", "trigger")


def main():
    ts = time.time()
    try:
        payload = json.load(sys.stdin)
    except Exception:
        payload = {}
    ppid = os.getppid()
    try:
        pcmd = subprocess.run(["ps", "-o", "command=", "-p", str(ppid)], capture_output=True, text=True, timeout=1).stdout.strip()
    except Exception:
        pcmd = ""
    line = {
        "ts": round(ts, 3),
        "src": "hook",
        "harness": sys.argv[1] if len(sys.argv) > 1 else "?",
        "ppid": ppid,
        "pcmd": pcmd[:80],
        "tmux_pane": os.environ.get("TMUX_PANE"),
        "entrypoint": os.environ.get("CLAUDE_CODE_ENTRYPOINT"),
        "keys": sorted(payload.keys()),
    }
    for k in KEEP:
        if k in payload:
            v = payload[k]
            line[k] = v if not isinstance(v, str) else v[:120]
    # Background work: Claude puts the list on Stop/SubagentStop; tool calls say if they go to the background.
    for k in ("background_tasks", "session_crons"):
        if k in payload:
            line[k] = json.dumps(payload[k])[:400]
    ti = payload.get("tool_input")
    if isinstance(ti, dict):
        line["tool_input"] = {k: (str(v)[:80]) for k, v in ti.items() if k in ("command", "run_in_background", "subagent_type", "description")}
    log = os.environ.get("AGENTSTATE_LOG") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "events.jsonl")
    with open(log, "a") as f:
        f.write(json.dumps(line) + "\n")


if __name__ == "__main__":
    main()
