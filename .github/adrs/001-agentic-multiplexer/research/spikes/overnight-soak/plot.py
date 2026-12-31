#!/usr/bin/env python3
"""Memory over time per run, as one SVG per run, from tmp/soak/*/samples.csv.

  plot.py SOAKDIR OUTDIR

No plotting library: this machine reaches no package index, and a line
chart is a few lines of SVG.
"""
import csv, os, sys

src, out = sys.argv[1], sys.argv[2]
W, H, M = 720, 300, 50
for run in ["day", "scroll", "idle", "protofuzz-watch", "termfuzz-watch", "inputfuzz-watch"]:
    path = f"{src}/{run}/samples.csv"
    if not os.path.exists(path):
        continue
    rows = [r for r in csv.DictReader(open(path)) if r["time"] != "time"]
    pts = [(float(r["hours"]), float(r["fp_mb"])) for r in rows if float(r["fp_mb"]) > 0]
    if len(pts) < 2:
        continue
    xmax = max(p[0] for p in pts) or 1
    ymax = max(p[1] for p in pts) * 1.1 or 1
    X = lambda x: M + x / xmax * (W - 2 * M)
    Y = lambda y: H - M - y / ymax * (H - 2 * M)
    line = " ".join(f"{X(x):.1f},{Y(y):.1f}" for x, y in pts)
    ticks = "".join(f'<text x="{M - 6}" y="{Y(ymax * k / 4) + 4:.0f}" text-anchor="end">{ymax * k / 4:.0f}</text>'
                    f'<line x1="{M}" x2="{W - M}" y1="{Y(ymax * k / 4):.0f}" y2="{Y(ymax * k / 4):.0f}" stroke="#ddd"/>' for k in range(5))
    xt = "".join(f'<text x="{X(h):.0f}" y="{H - M + 18}" text-anchor="middle">{h}h</text>' for h in range(int(xmax) + 1))
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="Helvetica" font-size="12">
<rect width="{W}" height="{H}" fill="white"/>{ticks}{xt}
<text x="{M}" y="24" font-size="14">{run}: daemon physical footprint, MB</text>
<polyline points="{line}" fill="none" stroke="#2a6fdb" stroke-width="1.5"/></svg>'''
    with open(f"{out}/memory-{run}.svg", "w") as f:
        f.write(svg)
    print(run, len(pts), "points")
