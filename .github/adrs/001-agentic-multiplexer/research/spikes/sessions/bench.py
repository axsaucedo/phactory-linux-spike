#!/usr/bin/env python3
"""Time realistic searches two ways: SQLite FTS5 index (sx.py) vs ripgrep over the raw transcripts.

Queries live in tmp/queries.txt (one per line, sx.py syntax) because they reveal what the owner works on.
Prints per-query latency and hit counts; the write-up reports only the aggregates.
"""
import os, shlex, subprocess, sys, time, statistics
sys.path.insert(0, os.path.dirname(__file__))
import sx

ROOTS = [os.path.expanduser(p) for p in ("~/.claude/projects", "~/.codex/sessions", "~/.copilot/session-state")]


def rg_search(q):
    """ripgrep: every content word must appear in the file (case-insensitive); filters applied from the tiny metadata table."""
    words = [t for t in shlex.split(q) if ":" not in t]
    if not words:
        return None
    files = None
    for w in words:  # one full pass per word, intersected (passing candidates back overflows argv)
        out = set(subprocess.run(["rg", "-l", "-i", "-F", w, "--glob", "*.jsonl"] + ROOTS,
                                 capture_output=True, text=True).stdout.split())
        files = out if files is None else files & out
    return files or set()


def main():
    qs = [l.strip() for l in open("tmp/queries.txt") if l.strip() and not l.startswith("#")]
    fts, rgt = [], []
    for q in qs:
        t = time.time(); rows = sx.find(q, show=False); a = (time.time() - t) * 1000
        t = time.time(); hits = rg_search(q) if "--no-rg" not in sys.argv else None; b = (time.time() - t) * 1000
        fts.append(a)
        if hits is not None:
            rgt.append(b)
        print(f"fts {a:7.1f} ms {len(rows):3d} rows | rg {b:8.0f} ms {('-' if hits is None else len(hits)):>5} files | {q}")
    print(f"FTS  median {statistics.median(fts):.1f} ms  max {max(fts):.1f} ms  n={len(fts)}")
    if rgt:
        print(f"rg   median {statistics.median(rgt):.0f} ms  max {max(rgt):.0f} ms  n={len(rgt)}")


if __name__ == "__main__":
    main()
