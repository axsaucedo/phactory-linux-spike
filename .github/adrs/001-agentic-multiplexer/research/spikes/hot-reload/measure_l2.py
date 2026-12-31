# Level 2 measurements: reload time, client gap, keys typed in the gap,
# continuous output, full-screen programs, 1/9/22 panes, failure cases.
# Usage: python3 measure_l2.py [section...]; prints one JSON line per result.
import json, os, re, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from phx import *

SOCK = os.path.expanduser("~/.ph-hr-m.sock")
D = f"{TMP}/m"


def out(**kw):
    print(json.dumps(kw), flush=True)


def fresh():
    stop(SOCK)
    subprocess.run(["rm", "-rf", D])
    start_daemon(SOCK, D)


def reload(exe=None, n=None):
    t0 = time.time()
    r = req(SOCK, {"op": "reload", **({"text": exe} if exe else {})})
    up = wait_up(SOCK, n)
    return r, time.time() - t0


def modes(pane):
    """Cells, cursor and modes of the pane, as a fresh terminal sees its redraw."""
    r = req(SOCK, {"op": "redraw", "pane": pane}, timeout=30)
    import base64
    b = base64.b64decode(r["data"])
    st = state(SOCK)
    p = [x for x in panes(st) if x["name"] == pane][0]
    d = json.loads(subprocess.run([PH, "screen-text", str(p["w"]), str(p["h"])], input=b, capture_output=True).stdout)
    return d


def time_1():
    fresh()
    req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
    send(SOCK, "p1", "seq 1 2000\r")
    time.sleep(0.5)
    ts = []
    for _ in range(10):
        r, t = reload(n=1)
        ts.append(round(t * 1000, 1))
        time.sleep(0.2)
    out(test="reload_ms_1pane_2k_rows", runs=ts, median=sorted(ts)[5], pid_kept=len(daemon_pid(SOCK)) == 1)


def many():
    for n in (1, 9, 22):
        fresh()
        for i in range(n):
            req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
            send(SOCK, f"p{i+1}", "seq 1 5000\r")
        time.sleep(1.5)
        h0 = {f"p{i+1}": history(SOCK, f"p{i+1}") for i in range(n)}
        pids0 = [p["pid"] for p in panes(state(SOCK))]
        ts = []
        for _ in range(5):
            _, t = reload(n=n)
            ts.append(round(t * 1000, 1))
            time.sleep(0.2)
        h1 = {k: history(SOCK, k) for k in h0}
        pids1 = [p["pid"] for p in panes(state(SOCK))]
        out(test=f"reload_ms_{n}panes_5k_rows_each", runs=ts, median=sorted(ts)[2], pids_kept=pids0 == pids1, history_same=sum(h0[k] == h1[k] for k in h0), of=n)
    # One pane at the default 48 MiB cap: about 50,000 rows.
    fresh()
    req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
    send(SOCK, "p1", "seq 1 60000 | sed 's/$/ some padding text to make the row a little wider than a number/'\r")
    time.sleep(4)
    h0 = history(SOCK, "p1")
    ts = []
    for _ in range(5):
        _, t = reload(n=1)
        ts.append(round(t * 1000, 1))
    h1 = history(SOCK, "p1")
    out(test="reload_ms_1pane_60k_rows", rows=len(h0.splitlines()), runs=ts, median=sorted(ts)[2], history_same=h0 == h1, handover_bytes=os.path.getsize(f"{D}/state.json"))


def flood():
    """A program writing numbered lines without pause through 5 reloads: any
    byte lost or repeated shows as a gap or a repeat in the numbers."""
    fresh()
    req(SOCK, {"op": "newtab", "argv": ["/usr/bin/perl", "-e", "$|=1; for($i=0;$i<40000;$i++){print \"$i\\n\"; select(undef,undef,undef,0.001) if $i % 15 == 0} sleep 1000"]})
    time.sleep(0.5)
    for _ in range(5):
        reload(n=1)
        time.sleep(0.3)
    time.sleep(3)
    h = history(SOCK, "p1")
    nums = [int(x) for x in h.split() if x.isdigit()]
    bad = [(a, b) for a, b in zip(nums, nums[1:]) if b != a + 1]
    out(test="continuous_output_5_reloads", lines_seen=len(nums), first=nums[0] if nums else None, last=nums[-1] if nums else None, discontinuities=bad[:10])


def client_gap():
    """The real client attached: how long it shows nothing, whether it comes
    back, and whether keys typed during the reload reach the program."""
    fresh()
    req(SOCK, {"op": "newtab", "argv": ["/bin/cat"]})
    c = Client(SOCK)
    c.pump(1.0)
    gaps, typed_ok, alive = [], 0, True
    for i in range(10):
        c.chunks.clear()
        c.type(f"before{i}\r")
        c.pump(0.2)
        t0 = time.time()
        req(SOCK, {"op": "reload"})
        c.type(f"during{i}\r")  # typed while the daemon is being replaced
        ok = c.pump(0.6)
        if not ok:
            print("client gone:", re.sub(rb"\x1b\[[0-9;?<> ]*[a-zA-Z]", b"", b"".join(b for _, b in c.chunks))[-300:], file=sys.stderr)
        st = state(SOCK)
        txt = panes(st)[0]["text"] if st else ""
        typed_ok += f"during{i}" in txt
        after = [t for t, _ in c.chunks if t > t0]
        gaps.append(round((after[0] - t0) * 1000, 1) if after else None)
        alive = alive and c.alive()
    st = state(SOCK)
    out(test="client_gap_ms", runs=gaps, keys_typed_during_reload_arrived=f"{typed_ok}/10", client_alive=alive, clients=st["clients"])
    c.close()


def fullscreen():
    res = {}
    for name, argv, quit in [
        ("phfake_editor", [FAKE, "editor"], None),
        ("phfake_keys", [FAKE, "keys"], None),
        ("vim", ["/usr/bin/env", "TERM=xterm-256color", "vim", "-u", "NONE", "-N", f"{WT}/src/layout.rs"], ":q\r"),
        ("less", ["/usr/bin/less", f"{WT}/src/layout.rs"], "q"),
    ]:
        fresh()
        req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
        send(SOCK, "p1", "echo primary-screen-line\r")
        time.sleep(0.3)
        send(SOCK, "p1", " ".join(a if " " not in a else repr(a) for a in argv) + "\r")
        time.sleep(1.0)
        if name == "vim":
            send(SOCK, "p1", "20G")
            time.sleep(0.3)
        a = modes("p1")
        _, t = reload(n=1)
        time.sleep(0.5)
        b = modes("p1")
        same_cells = a["rows"] == b["rows"] and a["styles"] == b["styles"]
        r = dict(cells_same=same_cells, cursor_same=a["cursor"] == b["cursor"], modes_before=a["modes"], modes_after=b["modes"], ms=round(t * 1000, 1))
        # Does it still answer keys after the reload?
        if name == "vim":
            send(SOCK, "p1", "gg")
            time.sleep(0.3)
            r["keys_after"] = "pub" in panes(state(SOCK))[0]["text"].splitlines()[0] or panes(state(SOCK))[0]["cursor"].endswith(",0")
        if quit:
            send(SOCK, "p1", quit)
            time.sleep(0.5)
            r["primary_after_quit_has_line"] = "primary-screen-line" in panes(state(SOCK))[0]["text"]
        res[name] = r
    out(test="fullscreen", **res)


def failures():
    fresh()
    req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
    send(SOCK, "p1", "echo kept\r")
    time.sleep(0.3)
    pid = panes(state(SOCK))[0]["pid"]
    for name, exe in [("missing_binary", "/nonexistent/ph"), ("not_ph", "/usr/bin/false")]:
        r = req(SOCK, {"op": "reload", "text": exe})
        time.sleep(0.3)
        send(SOCK, "p1", f"echo still-{name}\r")
        time.sleep(0.3)
        st = state(SOCK)
        out(test=f"fail_{name}", reply_ok=r and r.get("ok"), daemon_same=len(daemon_pid(SOCK)) == 1, pane_pid_same=panes(st)[0]["pid"] == pid, pane_works=f"still-{name}" in panes(st)[0]["text"], stderr=open(f"{D}/daemon.stderr").read().strip().splitlines()[-1])
    V = f"{WT}/tmp/variants"
    for v in sorted(os.listdir(V)) if os.path.isdir(V) else []:
        exe = f"{V}/{v}/ph"
        if not os.path.exists(exe):
            continue
        fresh()
        req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
        send(SOCK, "p1", "sleep 1000\r")
        time.sleep(0.5)
        st0 = state(SOCK)
        pid = panes(st0)[0]["pid"]
        c = Client(SOCK)
        c.pump(0.8)
        r = req(SOCK, {"op": "reload", "text": exe})
        c.pump(2.0)
        try:
            up = round(wait_up(SOCK, None, timeout=5), 2)
        except RuntimeError:
            up = None
        st = state(SOCK)
        p = panes(st)[0] if st and panes(st) else {}
        tail = open(f"{D}/daemon.stderr").read().strip().splitlines()[-3:]
        out(test=f"variant_{v}", reply=r, daemon_up=up is not None, pane_pid_same=p.get("pid") == pid, pane_prog=p.get("prog"), client_alive=c.alive(), client_said=re.sub(r"\x1b\[[0-9;?<>]*[a-zA-Z]", "", b"".join(b for _, b in c.chunks[-3:]).decode(errors="replace"))[-160:], stderr_tail=tail)
        c.close()


if __name__ == "__main__":
    try:
        for s in sys.argv[1:] or ["time_1", "many", "flood", "client_gap", "fullscreen", "failures"]:
            globals()[s]()
    finally:
        stop(SOCK)
