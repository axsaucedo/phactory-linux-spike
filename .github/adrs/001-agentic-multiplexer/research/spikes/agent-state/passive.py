#!/usr/bin/env python3
"""Passive, read-only recorder for real sessions.

Every second, logs changes in:
  - ~/.claude/sessions/<pid>.json: status, entrypoint, tmux pane, and whether the pid is alive
  - the default tmux server's per-pane @agent_status option (set by hooks), via list-panes only
Writes nothing except the log. Usage: passive.py <log>. Stop it with: kill <pid>.
"""
import glob
import json
import os
import subprocess
import sys
import time

LOG = sys.argv[1]
last = {}


def emit(src, key, value):
    if last.get((src, key)) == value:
        return
    last[(src, key)] = value
    with open(LOG, "a") as f:
        f.write(json.dumps({"ts": round(time.time(), 3), "src": src, "key": key, "value": value}) + "\n")


while True:
    for f in glob.glob(os.path.expanduser("~/.claude/sessions/*.json")):
        try:
            d = json.load(open(f))
            os.kill(d["pid"], 0)
            alive = True
        except ProcessLookupError:
            alive = False
        except (OSError, ValueError, KeyError):
            continue
        pane = str(d.get("tmux", "")).rsplit(".", 1)[-1]
        emit("claude_session", str(d.get("pid")), f"{d.get('status')}|{d.get('entrypoint')}|{pane}|alive={alive}")
    try:
        out = subprocess.run(["tmux", "list-panes", "-a", "-F", "#{pane_id}\t#{@agent_status}\t#{pane_current_command}"],
                             capture_output=True, text=True, timeout=2).stdout
        for row in out.splitlines():
            pane, st, cmd = (row.split("\t") + ["", ""])[:3]
            emit("agent_status", pane, f"{st}|{cmd}")
    except Exception as e:
        emit("error", "tmux", str(e)[:100])
    time.sleep(1)
