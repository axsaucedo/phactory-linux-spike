#!/usr/bin/env python3
"""cost.py window    one window of ours behind his work: CPU and GPU of that Ghostty, a still of each ground, which app was in front
cost.py rest      no window: what the daemon sends and uses when all rests, on battery and with motion=off"""
from window import *
def gpu(pid):
    out = subprocess.run(["ioreg", "-r", "-c", "AGXDeviceUserClient", "-l", "-w0"], capture_output=True, text=True).stdout
    return sum(int(x) for b in out.split("+-o ")[1:] if f'"pid {pid},' in b for x in re.findall(r'"accumulatedGPUTime"=(\d+)', b)) / 1e9
def cpu(pid):
    p = subprocess.run(["ps", "-o", "cputime=", "-p", str(pid)], capture_output=True, text=True).stdout.strip().split(":")
    return sum(float(x) * 60 ** i for i, x in enumerate(reversed(p)))
def cost(pid, name, secs=6):
    a = (cpu(pid), gpu(pid), time.time()); time.sleep(secs); b = (cpu(pid), gpu(pid), time.time()); s = b[2] - a[2]
    print(f"{name:44s} cpu {100 * (b[0] - a[0]) / s:5.1f}%  gpu {100 * (b[1] - a[1]) / s:5.1f}%", flush=True)
def window():
    watch = Watch(); d = sc.Daemon(); w = None
    try:
        w = Window(d); scene(d); awake(d); d.look("colours=active level=medium"); time.sleep(8)
        for g in ("off", "rise", "swell", "aurora", "off"): d.look(f"ground={g}"); time.sleep(8); cost(w.pid, f"{g}: at rest")
        d.look("colours=always")
        for g in ("off", "rise", "off", "rise"): d.look(f"ground={g}"); time.sleep(1.5); cost(w.pid, f"{g}: you are active, all quiet")
        for p in ("a", "b", "t2"): d.say(p, "work")
        for g in ("off", *IDEAS, "off", "rise"): d.look(f"ground={g}"); time.sleep(1.5); cost(w.pid, f"{g}: 3 agents work")
        d.say("c", "ask"); time.sleep(3); d.look("ground=rise")
        for g in GROUNDS: w.change(ground=g); time.sleep(3); w.shot(TMP / f"out/window-{g}.png")
    finally:
        if w: w.close()
        d.close(); time.sleep(1); watch.end()
def rest():
    d = sc.Daemon()
    try:
        c = Log(d); c.run(0.4); scene(d); c.type(b"\x1b[I"); c.run(1); d.say("b", "work"); c.run(0.5); d.say("b", "finish"); d.say("c", "ask"); d.say("t4", "work"); c.run(0.5); d.say("t4", "fail"); c.run(1)
        for name, power, look in (("mains, motion=off", "mains", "motion=off"), ("battery, idle", "battery", "motion=on colours=auto")):
            for g in ("off", "rise"):
                d.power(power); d.look(f"{look} ground={g}"); c.run(14); n, t = len(c.log), cpu(d.p.pid); c.run(20)
                print(f"{name}, ground={g}: {sum(len(b) for _, b in c.log[n:])} bytes in 20 s, daemon {cpu(d.p.pid) - t:.2f} s of CPU", flush=True)
    finally: d.close()
if __name__ == "__main__": dict(window=window, rest=rest)[sys.argv[1]]()
