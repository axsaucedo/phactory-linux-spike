#!/usr/bin/env python3
"""One table row per run from tmp/soak/*/samples.csv.

  summarize.py SOAKDIR

Growth per hour is the slope of a least-squares line through the footprint
from the end of the first half hour on, when the panes and scrollbacks have
filled; start is the first sample after that half hour.
"""
import csv, sys

src = sys.argv[1]
print("| Run | Hours | Memory at 0.5 h | Memory at end | Min / max | Growth per hour | CPU (share of a core) | Descriptors start / end | Threads start / end |")
print("|---|---|---|---|---|---|---|---|---|")
for run in ["day", "scroll", "idle", "protofuzz-watch", "termfuzz-watch", "inputfuzz-watch"]:
    try:
        rows = [r for r in csv.DictReader(open(f"{src}/{run}/samples.csv")) if r["time"] != "time"]
    except FileNotFoundError:
        continue
    rows = [r for r in rows if float(r["fp_mb"]) > 0]
    later = [r for r in rows if float(r["hours"]) >= 0.5] or rows
    xs = [float(r["hours"]) for r in later]
    ys = [float(r["fp_mb"]) for r in later]
    n = len(xs)
    mx, my = sum(xs) / n, sum(ys) / n
    den = sum((x - mx) ** 2 for x in xs) or 1
    slope = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / den
    # CPU: the daemon's own seconds; for the fuzz runs daemons change every
    # round, so add up the increases between samples instead.
    cpu = 0.0
    for a, b in zip(rows, rows[1:]):
        d = float(b["cpu_s"]) - float(a["cpu_s"])
        cpu += d if d >= 0 else float(b["cpu_s"])
    hours = float(rows[-1]["hours"]) - float(rows[0]["hours"])
    share = cpu / (hours * 3600) if hours else 0
    print(f"| {run} | {hours:.2f} | {ys[0]:.0f} MB | {ys[-1]:.0f} MB | {min(ys):.0f} / {max(ys):.0f} MB | {slope:+.1f} MB | {share * 100:.1f} % | {later[0]['fds']} / {later[-1]['fds']} | {later[0]['threads']} / {later[-1]['threads']} |")
