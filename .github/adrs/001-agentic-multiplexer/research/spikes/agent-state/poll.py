#!/usr/bin/env python3
"""Poller: every 100 ms, log changes in the sources that are not hooks.

Usage: poll.py <log> <cwd-prefix> [tmux-socket-name]

Sources (each line logged only when its value changes):
  claude_session  ~/.claude/sessions/<pid>.json  status field, for sessions whose cwd starts with prefix
  claude_tail     the last record of that session's transcript JSONL
  codex_tail      the last record of Codex rollout files whose cwd starts with prefix
  screen          capture-pane of every pane on our own tmux server (ground truth), last lines
  procs           process tree under each pane
Read-only everywhere except the log file.
"""
import glob
import hashlib
import json
import os
import subprocess
import sys
import time

LOG, PREFIX = sys.argv[1], sys.argv[2]
SOCK = sys.argv[3] if len(sys.argv) > 3 else None
HOME = os.path.expanduser("~")
last = {}


def emit(src, key, value, extra=None):
    if last.get((src, key)) == value:
        return
    last[(src, key)] = value
    line = {"ts": round(time.time(), 3), "src": src, "key": key, "value": value}
    if extra:
        line.update(extra)
    with open(LOG, "a") as f:
        f.write(json.dumps(line) + "\n")


def tail_record(path):
    """Last complete JSON line of a file, read from the end."""
    try:
        with open(path, "rb") as f:
            f.seek(0, 2)
            size = f.tell()
            f.seek(max(0, size - 65536))
            lines = f.read().splitlines()
        for raw in reversed(lines):
            try:
                return json.loads(raw)
            except ValueError:
                continue
    except OSError:
        pass
    return None


def summarize_claude(rec):
    t = rec.get("type")
    if t == "assistant":
        msg = rec.get("message", {})
        kinds = [c.get("type") for c in msg.get("content", []) if isinstance(c, dict)]
        return f"assistant:{msg.get('stop_reason')}:{','.join(kinds)}"
    if t == "user":
        c = rec.get("message", {}).get("content")
        kinds = [x.get("type") for x in c if isinstance(x, dict)] if isinstance(c, list) else ["text"]
        return f"user:{','.join(kinds)}"
    return f"{t}:{rec.get('subtype', '')}"


def poll_claude():
    for f in glob.glob(f"{HOME}/.claude/sessions/*.json"):
        try:
            d = json.load(open(f))
        except (OSError, ValueError):
            continue
        if not str(d.get("cwd", "")).startswith(PREFIX):
            continue
        pid = d.get("pid")
        alive = True
        try:
            os.kill(pid, 0)
        except OSError:
            alive = False
        emit("claude_session", str(pid), f"{d.get('status')}|alive={alive}",
             {"session_id": d.get("sessionId"), "kind": d.get("kind"), "entrypoint": d.get("entrypoint"), "tmux": d.get("tmux")})
        sid = d.get("sessionId")
        slug = str(d.get("cwd")).replace("/", "-").replace(".", "-")
        rec = tail_record(f"{HOME}/.claude/projects/{slug}/{sid}.jsonl")
        if rec:
            emit("claude_tail", str(pid), summarize_claude(rec))


codex_files = {}


def poll_codex():
    day = time.strftime("%Y/%m/%d")
    for f in glob.glob(f"{HOME}/.codex/sessions/{day}/rollout-*.jsonl"):
        if f not in codex_files:
            try:
                first = json.loads(open(f).readline())
                codex_files[f] = str(first.get("payload", {}).get("cwd", "")).startswith(PREFIX)
            except (OSError, ValueError):
                continue
        if not codex_files[f]:
            continue
        rec = tail_record(f)
        if rec:
            p = rec.get("payload", {})
            emit("codex_tail", os.path.basename(f)[-20:], f"{rec.get('type')}:{p.get('type', '')}")


def tmux(*args):
    cmd = ["tmux"] + (["-L", SOCK] if SOCK else []) + list(args)
    return subprocess.run(cmd, capture_output=True, text=True, timeout=2).stdout


def poll_screen():
    if not SOCK:
        return
    for row in tmux("list-panes", "-a", "-F", "#{pane_id} #{pane_pid}").splitlines():
        pane, pid = row.split()
        text = tmux("capture-pane", "-p", "-t", pane)
        lines = [l.rstrip() for l in text.splitlines() if l.strip()]
        h = hashlib.md5("\n".join(lines).encode()).hexdigest()[:8]
        emit("screen", pane, h, {"tail": lines[-8:]})
        ps = subprocess.run(["ps", "-A", "-o", "pid=,ppid=,comm="], capture_output=True, text=True).stdout
        kids, tree = {}, []
        for l in ps.splitlines():
            a = l.split(None, 2)
            if len(a) == 3:
                kids.setdefault(a[1], []).append((a[0], os.path.basename(a[2])))
        stack = [pid]
        while stack:
            p = stack.pop()
            for c, name in kids.get(p, []):
                tree.append(name)
                stack.append(c)
        emit("procs", pane, ",".join(sorted(tree)))


while True:
    for fn in (poll_claude, poll_codex, poll_screen):
        try:
            fn()
        except Exception as e:  # keep polling whatever happens
            emit("error", fn.__name__, str(e)[:200])
    time.sleep(0.1)
