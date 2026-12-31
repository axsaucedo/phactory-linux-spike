# What the process lookups cost at 22 panes: runs a daemon built with
# prof.patch and reads its counters (`op: prof`) in four situations.
#   python3 lookups.py PH FAKEBIN_DIR
import os, shutil, statistics, subprocess, sys, tempfile, time
from phsock import Ui, do

ph, fakebin = map(os.path.abspath, sys.argv[1:3])
tmp = tempfile.mkdtemp(dir=os.environ.get("AR_TMP", "."))
sock = os.path.expanduser(f"~/.ph-ar-{os.getpid()}.sock")
env = {**os.environ, "PATH": f"{fakebin}:{os.environ['PATH']}", "PH_DEFAULT_CMD": f"{fakebin}/../phfake sh",
       "CLAUDE_CONFIG_DIR": tmp, "CODEX_HOME": tmp}


def show(name, secs, ui, f0):
    import json
    p = json.loads(do(sock, "prof")["text"])
    n = max(p["render"]["n"], 1)
    per = lambda k: p[k]["us"] / n
    look = p["lookup_in_compose_us"] / n
    print(f"{name:<34} frames/s={n/secs:6.1f}  per frame us: render={per('render'):7.0f} read_pane={per('read_pane'):6.0f} "
          f"compose={per('compose'):6.0f} (lookups={look:5.0f}) diff={per('diff'):5.0f}  "
          f"save: n={p['save']['n']} each={p['save']['us']/max(p['save']['n'],1):.0f}us  "
          f"vt_write={p['vt_write']['us']/1000:.0f}ms  core busy={100*(p['render']['us']+p['save']['us']+p['vt_write']['us'])/1e6/secs:.1f}%  "
          f"client KB/s={(ui.bytes-f0)/1000/secs:.0f}")


def run(argv_of):
    d = subprocess.Popen([ph, "daemon", sock, f"{tmp}/state.json"], env=env, cwd=tmp, stderr=subprocess.DEVNULL)
    try:
        while True:
            try:
                do(sock, "version"); break
            except OSError:
                time.sleep(0.01)
        do(sock, "ui-size", cols=240, rows=60)
        n = 0
        for t in range(8):
            for i in range(3 if t < 6 else 2):
                n += 1
                r = do(sock, "newtab" if i == 0 else "split", name=f"s{n}", argv=argv_of(n),
                       **({} if i == 0 else {"pane": f"s{n-1}", "data": b"v" if i == 2 else b"h"}))
                assert r["ok"], r
        time.sleep(1.5)
        do(sock, "focus", pane="s1")
        return d, Ui(sock, 240, 60)
    except BaseException:
        d.kill(); raise


def stop(d):
    # The five sleeps per pane outlive the daemon when hangups are blocked
    # (see sigmask.py), so their groups are killed here, by pane pid.
    import json, signal
    pids = [p["pid"] for t in json.loads(do(sock, "state")["text"])["tabs"] for p in t["panes"]]
    do(sock, "kill-server")
    d.wait(5)
    left = 0
    for p in pids:
        try:
            os.killpg(p, signal.SIGKILL); left += 1
        except OSError:
            pass
    print(f"   process groups still alive after kill-server: {left} of {len(pids)}")


def measure(name, secs, ui, act=lambda: None):
    time.sleep(0.3); do(sock, "prof"); b = ui.bytes; t = time.time()
    while time.time() - t < secs:
        act(); time.sleep(0.02)
    show(name, time.time() - t, ui, b)


def typing(ui, n=200):
    ms = []
    for i in range(n):
        time.sleep(0.015)
        with ui.new:
            f = ui.frames
            t = time.perf_counter()
            ui.type(b"abcdefghij"[i % 10:i % 10 + 1])
            ui.new.wait_for(lambda: ui.frames > f, 2)
            ms.append((time.perf_counter() - t) * 1000)
    ms.sort()
    print(f"   key to next frame: p50={ms[n//2]:.2f} ms p99={ms[int(n*.99)]:.2f} ms max={ms[-1]:.2f} ms")


agent = lambda n: ["/bin/sh", "-c", f"for i in 1 2 3 4 5; do sleep 1000 & done; claude soak {n}"]
d, ui = run(agent)
measure("22 agents, bursts (8 tabs)", 15, ui)
do(sock, "split", pane="s1", name="fl", argv=["/bin/sh", "-c", "while :; do seq 1 100000; done"])
measure("the same, a flood in the tab", 8, ui)
stop(d)

shell = lambda n: [f"{fakebin}/../phfake", "sh"]
d, ui = run(shell)
do(sock, "prof"); b = ui.bytes; t = time.time(); typing(ui)
show("22 quiet shells, typing", time.time() - t, ui, b)
stop(d)
shutil.rmtree(tmp, ignore_errors=True)
