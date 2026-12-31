#!/usr/bin/env python3
"""CPU and GPU time of our own Ghostty window and the drawing program over some seconds.
usage: cost.py <mode> <scene> <seconds> [KEY=VALUE for fx ...] [-c 'ghostty key = value' ...]
Opens a window in the background. Leave it uncovered: a covered window is not drawn and costs nothing.
GPU time is this process's own (accumulatedGPUTime in ioreg), so other windows do not count."""
import json, os, re, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__)); fx = here + "/fx/target/release/fx"
mode, scene, secs = sys.argv[1], sys.argv[2], float(sys.argv[3])
rest = sys.argv[4:]; conf = []; envs = []
while rest:
    if rest[0] == "-c": conf += rest[:2]; rest = rest[2:]
    else: envs.append(rest.pop(0))
sh = lambda *a: subprocess.run(a, stdout=subprocess.PIPE, text=True).stdout
log = here + "/../../../../../../tmp/cost.jsonl"
open(log, "w").close()
pid = int(sh(here + "/open.sh", *conf, "/usr/bin/env", "FX_HOLD=1", *envs, fx, mode, scene, log))
def cpu(p):
    t = sh("ps", "-o", "cputime=", "-p", str(p)).strip().split(":")
    return sum(float(x) * m for x, m in zip(t[::-1], (1, 60, 3600))) if t[0] else 0
def gpu():
    out = sh("ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"); t = 0
    for part in out.split("+-o AGXDeviceUserClient"):
        if f'"pid {pid},' in part: t += sum(map(int, re.findall(r'"accumulatedGPUTime"=(\d+)', part)))
    return t / 1e9
time.sleep(3)
kids = [int(p) for p in sh("pgrep", "-f", fx + " " + mode + " " + scene).split()]
child = [p for p in kids if "env" not in sh("ps", "-o", "comm=", "-p", str(p)) and "ghostty" not in sh("ps", "-o", "comm=", "-p", str(p)) and "login" not in sh("ps", "-o", "comm=", "-p", str(p))]
a = cpu(pid), gpu(), [cpu(p) for p in child], time.time()
time.sleep(secs)
b = cpu(pid), gpu(), [cpu(p) for p in child], time.time()
rss = sh("ps", "-o", "rss=", "-p", str(pid)).strip()
d = b[3] - a[3]
r = {"mode": mode, "drawn": "yes" if a[1] > 0.02 and (b[1] > a[1] or scene == "idle") else "NO, window covered", "scene": scene, "with": " ".join(envs + conf), "ghostty_cpu_pct": round((b[0] - a[0]) / d * 100, 1), "ghostty_gpu_pct": round((b[1] - a[1]) / d * 100, 1),
     "fx_cpu_pct": round(max([y - x for x, y in zip(a[2], b[2])] or [0]) / d * 100, 1), "ghostty_mb": round(int(rss or 0) / 1024)}
print(json.dumps(r), flush=True)
os.kill(pid, 15)
