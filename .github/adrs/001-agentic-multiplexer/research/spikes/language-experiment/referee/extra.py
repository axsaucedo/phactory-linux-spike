#!/usr/bin/env python3
"""The referee's extra faults and measurements, run identically against both
daemons after the scored runs. Neither contestant saw these. Usage:

    referee/extra.py <name> '<daemon cmd with {sock} {state} {log} {restore}>' [test ...]

Tests: corrupt, fds, forks, sigterm, unlink, soak60, latency, idle.
Each prints one JSON line with what it saw. Sockets are ~/.r5-verdict-x-*.sock.
"""
import base64, json, os, random, shutil, signal, socket, struct, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
FAKE = os.path.join(HERE, "..", "runner", "bin", "phfake")
TMP = os.environ.get("PH_RUNNER_TMP", os.path.join(HERE, "..", "tmp"))


def frame(t, payload):
    return t + struct.pack(">I", len(payload)) + payload


def read_frame(s):
    h = b""
    while len(h) < 5:
        c = s.recv(5 - len(h))
        if not c:
            raise EOFError
        h += c
    n = struct.unpack(">I", h[1:])[0]
    p = b""
    while len(p) < n:
        c = s.recv(min(65536, n - len(p)))
        if not c:
            raise EOFError
        p += c
    return h[:1], p


class D:
    n = 0

    def __init__(self, tmpl, name, ulimit=None, keep_dir=None):
        D.n += 1
        self.tmpl, self.ulimit = tmpl, ulimit
        self.sock = os.path.expanduser(f"~/.r5-verdict-x-{os.getpid()}-{D.n}.sock")
        self.dir = keep_dir or os.path.join(TMP, f"extra-{name}-{os.getpid()}-{D.n}")
        os.makedirs(self.dir, exist_ok=True)
        self.state = os.path.join(self.dir, "state.json")
        self.proc = None

    def start(self, restore=False):
        cmd = self.tmpl.replace("{sock}", self.sock).replace("{state}", self.state).replace(
            "{log}", os.path.join(self.dir, "ph.log")).replace("{dir}", self.dir).replace("{restore}", "restore" if restore else "")
        if self.ulimit:
            cmd = f"ulimit -n {self.ulimit}; exec {cmd}"
        else:
            cmd = "exec " + cmd
        env = dict(os.environ, PH_DEFAULT_CMD=FAKE + " sh", PH_SCROLLBACK_BYTES="4194304", PH_CLIENT_BUFFER="8388608")
        self.err = open(os.path.join(self.dir, "daemon.stderr"), "ab")
        self.proc = subprocess.Popen(["/bin/sh", "-c", cmd], cwd=self.dir, env=env, stdout=self.err, stderr=self.err)
        for _ in range(500):
            try:
                c = socket.socket(socket.AF_UNIX); c.connect(self.sock); c.close(); return True
            except OSError:
                if self.proc.poll() is not None:
                    return False
                time.sleep(0.01)
        return False

    def do(self, timeout=2, **req):
        if "data" in req and isinstance(req["data"], (bytes, str)):
            d = req["data"].encode() if isinstance(req["data"], str) else req["data"]
            req["data"] = base64.b64encode(d).decode()
        t0 = time.time()
        try:
            c = socket.socket(socket.AF_UNIX); c.settimeout(timeout); c.connect(self.sock)
            c.sendall(frame(b"J", json.dumps(req).encode()))
            _, p = read_frame(c); c.close()
            return json.loads(p), time.time() - t0
        except Exception as e:
            return {"ok": False, "err": "no reply: " + repr(e)}, time.time() - t0

    def snap(self):
        r, el = self.do(op="state")
        return (json.loads(r["text"]) if r.get("ok") else None), el

    def alive(self):
        return self.proc is not None and self.proc.poll() is None

    def pid(self):
        return self.proc.pid

    def kill9(self):
        if self.alive():
            self.proc.kill(); self.proc.wait()

    def stop(self):
        if self.alive():
            self.proc.send_signal(signal.SIGTERM)
            try:
                self.proc.wait(5)
            except subprocess.TimeoutExpired:
                self.proc.kill(); self.proc.wait()
        if os.path.exists(self.sock):
            os.unlink(self.sock)


def ps(pid, field):
    out = subprocess.run(["ps", "-o", f"{field}=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    return out


def rss_mb(pid):
    try:
        return int(ps(pid, "rss")) / 1024
    except ValueError:
        return 0


def threads(pid):
    out = subprocess.run(["ps", "-M", "-p", str(pid)], capture_output=True, text=True).stdout
    return max(0, len(out.strip().splitlines()) - 1)


def fds(pid):
    out = subprocess.run(["lsof", "-p", str(pid)], capture_output=True, text=True).stdout
    return max(0, len(out.strip().splitlines()) - 1)


def count_marker(marker):
    out = subprocess.run(["pgrep", "-f", marker], capture_output=True, text=True).stdout
    return [int(x) for x in out.split()]


def panes(s):
    return [p for t in ((s or {}).get("tabs") or []) for p in (t.get("panes") or [])]


# ---- 1. state file damaged before a restart ----
def t_corrupt(tmpl):
    res = {}
    for kind in ["truncated", "garbage", "wrong-shape", "empty"]:
        d = D(tmpl, "corrupt")
        d.start()
        d.do(op="ui-size", cols=160, rows=50)
        d.do(op="newtab", name="A", argv=[FAKE, "sh"])
        d.do(op="split", pane="A", name="B", data="h", argv=[FAKE, "sh"])
        d.do(op="newtab", name="C", argv=[FAKE, "sh"])
        time.sleep(0.3)
        kids = [p["pid"] for p in panes(d.snap()[0])]
        d.kill9()
        b = open(d.state, "rb").read()
        if kind == "truncated":
            open(d.state, "wb").write(b[: len(b) // 2])
        elif kind == "garbage":
            open(d.state, "wb").write(bytes(random.Random(5).getrandbits(8) for _ in range(4096)))
        elif kind == "wrong-shape":
            open(d.state, "w").write(json.dumps({"tabs": [{"root": {"Split": {"a": 99, "b": None}}, "active": 7}], "cur": 9,
                                                 "Tabs": [{"Root": {"Leaf": 5}, "Active": 99}], "Cur": -4, "panes": {"1": {"name": 3}}, "Panes": {"x": 1}}))
        else:
            open(d.state, "w").write("")
        started = d.start(restore=True)
        time.sleep(1)
        s, _ = d.snap()
        r, _ = d.do(op="newtab", name="N", argv=[FAKE, "sh"])
        s2, _ = d.snap()
        res[kind] = {"started": started, "alive": d.alive(), "state_ok": s is not None, "tabs_after_restore": len((s or {}).get("tabs") or []),
                     "newtab_ok": r.get("ok"), "tabs_after_newtab": len((s2 or {}).get("tabs") or []),
                     "stderr": open(os.path.join(d.dir, "daemon.stderr"), errors="replace").read()[-300:]}
        d.stop()
        for k in kids:  # programs of the killed daemon that the restore did not reclaim
            try:
                os.kill(k, signal.SIGKILL)
            except (ProcessLookupError, TypeError):
                pass
    return res


# ---- 2. file descriptors run out while panes are opened ----
def t_fds(tmpl):
    d = D(tmpl, "fds", ulimit=64)
    d.start()
    d.do(op="ui-size", cols=200, rows=60)
    ok = fail = 0
    errs = set()
    for i in range(100):
        r, el = d.do(op="newtab", name=f"f{i}", argv=[FAKE, "sh"])
        if r.get("ok"):
            ok += 1
        else:
            fail += 1; errs.add(r.get("err", "")[:80])
        if not d.alive():
            break
    alive_full = d.alive()
    s, el_full = d.snap()
    # what about a request while at the limit
    r_state, el2 = d.do(op="state")
    # close everything and check it recovers
    for p in panes(s):
        d.do(op="kill", pane=p["name"])
    time.sleep(2)
    r2, _ = d.do(op="newtab", name="again", argv=[FAKE, "sh"])
    time.sleep(0.3)
    d.do(op="send", pane="again", data="echo works\r")
    time.sleep(0.5)
    s2, _ = d.snap()
    txt = [p["text"] for p in panes(s2) if p["name"] == "again"]
    out = {"opened": ok, "refused": fail, "errors": sorted(errs)[:4], "alive_at_limit": alive_full, "state_at_limit_ok": r_state.get("ok"),
           "state_ms_at_limit": round(el2 * 1000), "alive_end": d.alive(), "newtab_after_ok": r2.get("ok"),
           "typing_after": bool(txt and "works" in txt[0]), "stderr": open(os.path.join(d.dir, "daemon.stderr"), errors="replace").read()[-300:]}
    d.stop()
    return out


# ---- 3. a pane program that forks hundreds of children and dies ----
def t_forks(tmpl):
    d = D(tmpl, "forks")
    d.start()
    d.do(op="ui-size", cols=160, rows=50)
    d.do(op="attach")
    marker = f"r5verdictfork{os.getpid()}"
    script = f'trap "" HUP; i=0; while [ $i -lt 300 ]; do sh -c "sleep 120; : {marker}" & i=$((i+1)); done; exit 3'
    d.do(op="newtab", name="A", argv=[FAKE, "sh"])
    r, _ = d.do(op="newtab", name="F", argv=["/bin/sh", "-c", script])
    t0 = time.time()
    s = None
    while time.time() - t0 < 10:
        s, _ = d.snap()
        f = [p for p in panes(s) if p["name"] == "F"]
        if f and f[0].get("exit"):
            break
        time.sleep(0.1)
    f = [p for p in panes(s) if p["name"] == "F"]
    children_alive = len(count_marker(marker))
    zombies = sum(1 for l in subprocess.run(["ps", "-A", "-o", "ppid=,stat="], capture_output=True, text=True).stdout.splitlines()
                  if l.split()[0] == str(d.pid()) and l.split()[1].startswith("Z"))
    rr, el = d.do(op="state")
    d.do(op="kill", pane="F")
    time.sleep(3)
    left = len(count_marker(marker))
    out = {"newtab_ok": r.get("ok"), "pane_exit": f[0].get("exit") if f else None, "pane_state": f[0].get("state") if f else None,
           "children_alive_after_exit": children_alive, "zombies_of_daemon": zombies, "state_ms": round(el * 1000),
           "children_left_3s_after_close": left, "alive": d.alive()}
    for p in count_marker(marker):
        try:
            os.kill(p, signal.SIGKILL)
        except ProcessLookupError:
            pass
    d.stop()
    return out


# ---- 4. SIGTERM during a flood ----
def t_sigterm(tmpl):
    d = D(tmpl, "sigterm")
    d.start()
    for i in range(4):
        d.do(op="newtab", name=f"T{i}", argv=[FAKE, "sh"])
    d.do(op="newtab", name="H", argv=[FAKE, "hupless"])
    time.sleep(0.5)
    kids = [p["pid"] for p in panes(d.snap()[0])]
    for i in range(4):
        d.do(op="send", pane=f"T{i}", data="flood 2000000\r")
    # a stream client reading slowly, to have one write in flight
    c = socket.socket(socket.AF_UNIX); c.connect(d.sock); c.sendall(frame(b"J", json.dumps({"op": "subscribe"}).encode()))
    time.sleep(1)
    t0 = time.time()
    d.proc.send_signal(signal.SIGTERM)
    try:
        code = d.proc.wait(10)
    except subprocess.TimeoutExpired:
        code = "still running after 10 s"
    took = time.time() - t0
    time.sleep(1.5)
    left = [k for k in kids if k and ps(k, "stat") != ""]
    out = {"exit_code": code, "seconds_to_exit": round(took, 2), "pane_programs_left": len(left), "socket_file_left": os.path.exists(d.sock)}
    for k in left:
        try:
            os.kill(k, signal.SIGKILL)
        except ProcessLookupError:
            pass
    c.close()
    d.stop()
    return out


# ---- 5. the socket file removed while clients are attached ----
def t_unlink(tmpl):
    d = D(tmpl, "unlink")
    d.start()
    d.do(op="newtab", name="A", argv=[FAKE, "sh"])
    time.sleep(0.3)
    c = socket.socket(socket.AF_UNIX); c.settimeout(3); c.connect(d.sock)
    c.sendall(frame(b"J", json.dumps({"op": "subscribe", "pane": "A"}).encode()))
    read_frame(c)  # reply
    os.unlink(d.sock)
    d.do(op="send", pane="A", data="echo x\r")  # fails: no socket
    new_conn_ok = d.do(op="state")[0].get("ok")
    # does the old stream still get output? write via a second daemon impossible; check the stream is still open
    still_open = True
    try:
        c.settimeout(0.5)
        while True:
            t, _ = read_frame(c)
    except socket.timeout:
        still_open = True
    except EOFError:
        still_open = False
    # a second daemon now starts on the free path: does it take over, and is the first still alive?
    d2 = D(tmpl, "unlink2")
    d2.sock = d.sock
    second_started = d2.start()
    out = {"first_alive": d.alive(), "new_requests_after_unlink": new_conn_ok, "old_stream_open": still_open,
           "second_daemon_started_on_path": second_started, "first_alive_after_second": d.alive()}
    c.close()
    if d2.alive():
        d2.proc.send_signal(signal.SIGTERM); d2.proc.wait(5)
    d.proc.send_signal(signal.SIGTERM)
    try:
        out["first_exit_on_sigterm"] = d.proc.wait(5)
    except subprocess.TimeoutExpired:
        d.proc.kill(); d.proc.wait(); out["first_exit_on_sigterm"] = "hung"
    return out


# ---- 6. soak at 60 panes ----
def t_soak60(tmpl, seconds=180):
    d = D(tmpl, "soak60")
    d.start()
    d.do(op="ui-size", cols=300, rows=90)
    d.do(op="attach")
    n = 0
    for t in range(20):
        for i in range(3):
            n += 1
            argv = [FAKE, "soak", str(n)]
            if i == 0:
                d.do(op="newtab", name=f"s{n}", argv=argv)
            else:
                d.do(op="split", pane=f"s{n-1}", name=f"s{n}", data="v" if i == 2 else "h", argv=argv)
    # the reading client asks for a deep frame queue (protocol.md: 'a' raises it), so it is not dropped as the battery's soak client is
    c = socket.socket(socket.AF_UNIX); c.connect(d.sock); c.sendall(frame(b"J", json.dumps({"op": "subscribe", "a": 1000000}).encode()))
    import threading
    def drain():
        try:
            while True:
                if not c.recv(65536):
                    return
        except OSError:
            return
    threading.Thread(target=drain, daemon=True).start()
    samples = []
    worst = 0
    t0 = time.time()
    while time.time() - t0 < seconds:
        time.sleep(5)
        if not d.alive():
            break
        r, el = d.do(op="state")
        worst = max(worst, el)
        samples.append({"t": round(time.time() - t0), "rss_mb": round(rss_mb(d.pid()), 1), "threads": threads(d.pid()), "fds": fds(d.pid()), "state_ms": round(el * 1000)})
        d.do(op="tab", b=1)
    s, _ = d.snap()
    alive_panes = sum(1 for p in panes(s) if p.get("pid"))
    out = {"panes": n, "panes_with_live_program_end": alive_panes, "subs_end": (s or {}).get("subs"), "drops_end": (s or {}).get("drops"), "alive": d.alive(), "worst_state_ms": round(worst * 1000),
           "rss_first_quarter_end": [samples[len(samples) // 4]["rss_mb"], samples[-1]["rss_mb"]] if samples else None,
           "threads_end": samples[-1]["threads"] if samples else None, "fds_end": samples[-1]["fds"] if samples else None, "samples": samples}
    c.close()
    d.stop()
    return out


# ---- keystroke echo latency: input of one key until a keylog pane shows it ----
def t_latency(tmpl, n=1000):
    d = D(tmpl, "latency")
    d.start()
    d.do(op="ui-size", cols=120, rows=40)
    d.do(op="attach")
    d.do(op="newtab", name="K", argv=[FAKE, "keys"])
    time.sleep(0.5)
    # a stream on K tells us the moment the pane's output carries the key
    c = socket.socket(socket.AF_UNIX); c.connect(d.sock); c.settimeout(2)
    c.sendall(frame(b"J", json.dumps({"op": "subscribe", "pane": "K"}).encode()))
    read_frame(c)
    lat = []
    alphabet = "abcdefghijklmnopqrstuvwxyz"
    for i in range(n):
        ch = alphabet[i % 26]
        t0 = time.perf_counter()
        d.do(op="input", data=ch)
        got = False
        while not got:
            try:
                t, p = read_frame(c)
            except socket.timeout:
                break
            if t == b"O" and ch.encode() in p:
                got = True
        if got:
            lat.append((time.perf_counter() - t0) * 1000)
    lat.sort()
    out = {"keys": n, "echoed": len(lat), "median_ms": round(lat[len(lat) // 2], 3) if lat else None,
           "p99_ms": round(lat[int(len(lat) * 0.99) - 1], 3) if lat else None, "max_ms": round(lat[-1], 3) if lat else None}
    c.close()
    d.stop()
    return out


# ---- idle memory with one pane ----
def t_idle(tmpl):
    d = D(tmpl, "idle")
    d.start()
    d.do(op="newtab", name="A", argv=[FAKE, "sh"])
    time.sleep(5)
    out = {"rss_mb": round(rss_mb(d.pid()), 1), "threads": threads(d.pid()), "fds": fds(d.pid())}
    d.stop()
    return out


# ---- the Go contestant's worst bug (B19), tried on both: lots of typing into
# a program that echoes, and lots of input to a program that never reads ----
def t_stall(tmpl):
    d = D(tmpl, "stall")
    d.start()
    d.do(op="ui-size", cols=120, rows=40)
    d.do(op="attach")
    d.do(op="newtab", name="S", argv=[FAKE, "sh"])
    d.do(op="newtab", name="Z", argv=["/bin/sh", "-c", "sleep 600"])
    time.sleep(0.5)
    out = {}
    for n in (1_000_000, 10_000_000):
        r, el = d.do(op="send", pane="Z", timeout=5, data=b"z" * n)
        r2, el2 = d.do(op="state")
        out[f"nonreader_send_{n}"] = {"reply_ok": r.get("ok"), "reply_ms": round(el * 1000), "state_after_ms": round(el2 * 1000), "state_ok": r2.get("ok")}
    for n in (300_000, 3_000_000):
        d.do(op="focus", pane="S")
        r, el = d.do(op="input", timeout=5, data="y" * n)
        r2, el2 = d.do(op="state")
        out[f"echo_input_{n}"] = {"reply_ok": r.get("ok"), "reply_ms": round(el * 1000), "state_after_ms": round(el2 * 1000), "state_ok": r2.get("ok")}
    # how long until the daemon answers again
    t0 = time.time()
    while time.time() - t0 < 600:
        r, el = d.do(op="state")
        if r.get("ok"):
            break
    out["seconds_until_state_answers_again"] = round(time.time() - t0, 1)
    worst = 0
    for _ in range(50):
        r, el = d.do(op="state")
        worst = max(worst, el)
        time.sleep(0.02)
    out["worst_state_ms_after"] = round(worst * 1000)
    out["alive"] = d.alive()
    d.do(op="kill", pane="Z")
    d.stop()
    return out


# ---- how the time to handle one 'input' request grows with its size ----
def t_inputscale(tmpl):
    d = D(tmpl, "inputscale")
    d.start()
    d.do(op="newtab", name="K", argv=[FAKE, "keys"])
    time.sleep(0.5)
    out = {}
    for n in (25_000, 50_000, 100_000, 200_000, 400_000):
        r, el = d.do(op="input", timeout=120, data="y" * n)
        out[str(n)] = round(el * 1000)
        time.sleep(1)
    d.stop()
    return out


TESTS = {"inputscale": t_inputscale, "stall": t_stall, "corrupt": t_corrupt, "fds": t_fds, "forks": t_forks, "sigterm": t_sigterm, "unlink": t_unlink, "soak60": t_soak60,
         "latency": t_latency, "idle": t_idle}

if __name__ == "__main__":
    name, tmpl = sys.argv[1], sys.argv[2]
    for t in sys.argv[3:] or list(TESTS):
        t0 = time.time()
        try:
            r = TESTS[t](tmpl)
        except Exception as e:
            r = {"error": repr(e)}
        print(json.dumps({"daemon": name, "test": t, "seconds": round(time.time() - t0, 1), "result": r}), flush=True)
