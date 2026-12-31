#!/usr/bin/env python3
"""Re-score a battery JSON's soak memory with the fixed rule (mean of the
second quarter against mean of the last quarter), from the samples the run
recorded. Usage: referee/soak_rule.py results/battery-*.json"""
import json, sys

for f in sys.argv[1:]:
    soak = [p for p in json.load(open(f))["parts"] if p["name"] == "soak"][0]["numbers"]
    s = soak["samples"]
    q = len(s) // 4
    mean = lambda xs: sum(x["rss_mb"] for x in xs) / len(xs)
    a, z = mean(s[q:2 * q]), mean(s[-q:])
    fa, fz = s[q]["fds"], s[-1]["fds"]
    ta, tz = s[q]["threads"], s[-1]["threads"]
    ok = soak["worst_state_ms"] < 1000 and z - a < max(20, a * 0.2) and fz - fa <= 2 and tz - ta <= 4
    print(f"{f}: rss mean q2 {a:.1f} MB, q4 {z:.1f} MB, growth {z - a:+.1f} MB; min {min(x['rss_mb'] for x in s):.0f} max {max(x['rss_mb'] for x in s):.0f}; "
          f"fds {fa}->{fz}; threads {ta}->{tz}; worst state {soak['worst_state_ms']:.1f} ms; pass={ok}")
