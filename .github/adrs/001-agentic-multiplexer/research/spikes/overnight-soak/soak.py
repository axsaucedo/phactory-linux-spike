#!/usr/bin/env python3
"""The overnight soak: one ph daemon driven for hours, sampled once a minute.

  soak.py day    NAME HOURS SEED   a working day, compressed (run 1)
  soak.py scroll NAME HOURS SEED   panes printing past their 48 MiB scrollback (run 3)
  soak.py idle   NAME HOURS SEED   20 panes doing nothing (run 4)
  soak.py watch  NAME HOURS PID    sample the daemons a runner (PID) starts (run 2)

Everything goes under tmp/soak/NAME in the worktree; the daemon's HOME is a
folder there, its socket is ~/.ph-soak-NAME.sock. It talks to the daemon only
through its socket, as the runner does, and looks at it from outside
(proc_pid_rusage, proc_pidinfo, ps). Every wait has a time limit, and at the
end it stops the daemon and every pane program it saw, by pid.
"""
import base64, ctypes, ctypes.util, json, os, random, shutil, signal, socket, struct, subprocess, sys, threading, time

WT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 6))
PH = f"{WT}/target/release/ph"
FAKE_SRC = f"{WT}/target/tools/release/phfake"
REAL_HOME = os.path.expanduser("~")
PY = os.path.realpath(sys.executable)
HANG_S = 5.0  # a request with no answer in this long is a hang

# ---- looking at a process from outside ----
_proc = ctypes.CDLL(ctypes.util.find_library("proc"))
_sys = ctypes.CDLL(None)


class _RU(ctypes.Structure):  # rusage_info_v0
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(n, ctypes.c_uint64) for n in
        "user system idle intr pageins wired resident footprint start exit".split()]


class _TB(ctypes.Structure):
    _fields_ = [("numer", ctypes.c_uint32), ("denom", ctypes.c_uint32)]


_tb = _TB()
_sys.mach_timebase_info(ctypes.byref(_tb))
_TICK = _tb.numer / _tb.denom / 1e9


def stats(pid):
    """footprint MB, CPU seconds, fds, threads; None if gone."""
    ru = _RU()
    if _proc.proc_pid_rusage(pid, 0, ctypes.byref(ru)) != 0:
        return None
    buf = ctypes.create_string_buffer(8 * 20000)
    n = _proc.proc_pidinfo(pid, 1, 0, buf, len(buf))  # PROC_PIDLISTFDS
    ti = ctypes.create_string_buffer(96)
    threads = -1
    if _proc.proc_pidinfo(pid, 4, 0, ti, 96) == 96:  # PROC_PIDTASKINFO
        threads = struct.unpack_from("<6Q12i", ti.raw)[6 + 9]
    return dict(fp_mb=round(ru.footprint / 2**20, 1), cpu_s=round((ru.user + ru.system) * _TICK, 2),
                fds=n // 8, threads=threads)


def ps_rows():
    out = subprocess.run(["ps", "-A", "-o", "pid=,ppid=,stat=,command="], capture_output=True, text=True).stdout
    for l in out.splitlines():
        f = l.split(None, 3)
        if len(f) >= 3:
            yield int(f[0]), int(f[1]), f[2], f[3] if len(f) > 3 else ""


def kids(pid):
    rows = [r for r in ps_rows() if r[1] == pid]
    return len(rows), sum(1 for r in rows if r[2].startswith("Z"))


# ---- the socket ----
def frame(t, b):
    return t + struct.pack(">I", len(b)) + b


def read_exact(s, n):
    b = bytearray()
    while len(b) < n:
        c = s.recv(n - len(b))
        if not c:
            raise EOFError("closed")
        b += c
    return bytes(b)


def read_frame(s):
    h = read_exact(s, 5)
    return h[:1], read_exact(s, struct.unpack(">I", h[1:])[0])


class Run:
    def __init__(self, mode, name, hours, seed):
        self.mode, self.name, self.seed = mode, name, seed
        self.end = time.time() + hours * 3600
        self.dir = f"{WT}/tmp/soak/{name}"
        os.makedirs(self.dir, exist_ok=True)
        self.home = f"{self.dir}/home"
        os.makedirs(self.home, exist_ok=True)
        self.sock = f"{REAL_HOME}/.ph-soak-{name}.sock"
        self.state = f"{self.dir}/state.json"
        self.r = random.Random(seed)
        self.lock = threading.Lock()
        self.p = None
        self.pids = set()  # every pane program seen, to stop at the end
        self.n = dict(requests=0, errors=0, hangs=0, crashes=0, restarts=0, restart_bad=0, ui_bytes=0, sent_bytes=0, printed_est=0)
        self.ui = None
        self.ui_size = (200, 60)
        # our own copy of phfake, with links named like the real programs
        bin = f"{self.dir}/bin"
        os.makedirs(bin, exist_ok=True)
        self.fake = f"{bin}/phfake"
        shutil.copy(FAKE_SRC, self.fake)
        for n in ["claude", "codex", "nvim"]:
            try:
                os.remove(f"{bin}/{n}")
            except FileNotFoundError:
                pass
            os.link(self.fake, f"{bin}/{n}")
        self.bin = bin
        with open(f"{self.dir}/power", "w") as f:
            f.write("mains")

    # ---- events and samples ----
    def event(self, what, **kw):
        line = json.dumps(dict(t=time.strftime("%Y-%m-%dT%H:%M:%S"), what=what, **kw))
        with self.lock, open(f"{self.dir}/events.jsonl", "a") as f:
            f.write(line + "\n")

    def env(self):
        e = dict(HOME=self.home, USER=os.environ.get("USER", "u"), LOGNAME=os.environ.get("USER", "u"), SHELL="/bin/sh",
                 PATH=f"{self.bin}:{os.path.dirname(PH)}:/usr/bin:/bin:/usr/sbin:/sbin", LANG="en_US.UTF-8",
                 TMPDIR=f"{self.dir}/tmpdir", PH_DEFAULT_CMD=f"{self.fake} sh", PH_NOTIFY_DRY=f"{self.dir}/banners",
                 PH_NOTIFY_HELPER=f"{WT}/target/helper/release/phactory-notify", PH_POWER_FILE=f"{self.dir}/power",
                 PH_STORES=self.dir, PH_DIR=self.dir, CLAUDE_CONFIG_DIR=f"{self.dir}/claude", CODEX_HOME=f"{self.dir}/codex",
                 COPILOT_HOME=f"{self.dir}/copilot", PH_FAKE=self.fake, PH_BIN=PH, PH_SOCK=self.sock)
        os.makedirs(e["TMPDIR"], exist_ok=True)
        return e

    def start(self, restore):
        err = open(f"{self.dir}/daemon.stderr", "a")
        args = [PH, "daemon", self.sock, self.state, f"{self.dir}/ph.log"] + (["restore"] if restore else [])
        self.p = subprocess.Popen(args, env=self.env(), cwd=self.dir, stdin=subprocess.DEVNULL, stdout=err, stderr=err)
        t0 = time.time()
        while time.time() - t0 < 10:
            try:
                socket.socket(socket.AF_UNIX).connect(self.sock)
                self.event("daemon started", pid=self.p.pid, restore=restore, ms=int((time.time() - t0) * 1000))
                return True
            except OSError:
                if self.p.poll() is not None:
                    break
                time.sleep(0.02)
        self.event("daemon did not start", code=self.p.poll(), stderr=self.stderr_tail())
        return False

    def stderr_tail(self, n=800):
        try:
            with open(f"{self.dir}/daemon.stderr", "rb") as f:
                return f.read()[-n:].decode("utf8", "replace")
        except OSError:
            return ""

    def call(self, op, timeout=HANG_S, **kw):
        req = dict(op=op, **kw)
        if isinstance(req.get("data"), (bytes, str)):
            d = req["data"]
            req["data"] = base64.b64encode(d.encode() if isinstance(d, str) else d).decode()
        t0 = time.time()
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(timeout)
        self.n["requests"] += 1
        try:
            s.connect(self.sock)
            s.sendall(frame(b"J", json.dumps(req).encode()))
            _, b = read_frame(s)
            rep = json.loads(b)
        except socket.timeout:
            self.n["hangs"] += 1
            self.event("hang", op=op, req=str(kw)[:200], seconds=round(time.time() - t0, 1), alive=self.p.poll() is None)
            return None
        except (OSError, EOFError, ValueError) as e:
            self.n["errors"] += 1
            if self.p.poll() is not None:
                self.crashed(op, kw)
            else:
                self.event("request failed", op=op, err=str(e)[:200])
            return None
        finally:
            s.close()
        if not rep.get("ok"):
            self.n["errors"] += 1
        return rep

    def crashed(self, op, kw):
        self.n["crashes"] += 1
        self.event("CRASH", op=op, req=str(kw)[:300], code=self.p.poll(), stderr=self.stderr_tail(3000))
        self.ui_close()
        if self.mode == "day":  # come back as the owner would, with his layout
            self.start(True)
            self.ui_open()

    def snap(self):
        rep = self.call("state")
        if not rep or not rep.get("ok"):
            return None
        s = json.loads(rep["text"])
        for t in s["tabs"]:
            for pn in t["panes"]:
                if pn.get("pid"):
                    self.pids.add(pn["pid"])
        return s

    # ---- an attached client, as `ph` is ----
    def ui_open(self):
        self.ui_close()
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(HANG_S)
        try:
            s.connect(self.sock)
            cols, rows = self.ui_size
            s.sendall(frame(b"J", json.dumps(dict(op="ui", cols=cols, rows=rows, cwd=self.home)).encode()))
            read_frame(s)
        except (OSError, EOFError) as e:
            self.event("ui attach failed", err=str(e))
            s.close()
            return
        s.settimeout(None)
        self.ui = s

        def reader():
            try:
                while True:
                    _, b = read_frame(s)
                    self.n["ui_bytes"] += len(b) + 5
            except (OSError, EOFError):
                pass
        threading.Thread(target=reader, daemon=True).start()

    def ui_close(self):
        if self.ui:
            try:
                self.ui.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass
            self.ui.close()
            self.ui = None

    def ui_send(self, b):
        if self.ui:
            try:
                self.ui.sendall(frame(b"I", b))
                self.n["sent_bytes"] += len(b)
            except OSError as e:
                self.event("ui send failed", err=str(e))
                self.ui_close()

    # ---- the sampler ----
    def sampler(self, pids_fn):
        path = f"{self.dir}/samples.csv"
        cols = "time,hours,daemons,fp_mb,cpu_s,fds,threads,children,zombies,tabs,panes,state_ms," + ",".join(self.n)
        with open(path, "a") as f:
            f.write(cols + "\n")
        t0 = time.time()
        while time.time() < self.end + 30:
            st = dict(fp_mb=0, cpu_s=0, fds=0, threads=0)
            ch = zo = 0
            ds = pids_fn()
            for pid in ds:
                x = stats(pid)
                if x:
                    for k in st:
                        st[k] += x[k]
                    c, z = kids(pid)
                    ch, zo = ch + c, zo + z
            tabs = panes = -1
            ms = -1
            if self.mode != "watch":
                a = time.time()
                s = self.snap()
                ms = round((time.time() - a) * 1000, 1)
                if s:
                    tabs, panes = len(s["tabs"]), sum(len(t["panes"]) for t in s["tabs"])
            row = [time.strftime("%H:%M:%S"), round((time.time() - t0) / 3600, 3), len(ds), round(st["fp_mb"], 1), round(st["cpu_s"], 2),
                   st["fds"], st["threads"], ch, zo, tabs, panes, ms] + list(self.n.values())
            with open(path, "a") as f:
                f.write(",".join(map(str, row)) + "\n")
            time.sleep(max(1, 60 - (time.time() - t0) % 60))

    # ---- stopping ----
    def stop(self):
        self.ui_close()
        s = self.snap() if self.p and self.p.poll() is None else None
        if self.p and self.p.poll() is None:
            self.p.send_signal(signal.SIGTERM)
            try:
                self.p.wait(10)
            except subprocess.TimeoutExpired:
                self.p.kill()
                self.p.wait(10)
        # The daemon ends its own panes on SIGTERM. Never kill pids remembered
        # from earlier in the run: pids wrap within minutes on a busy machine,
        # so a list kept for hours names other people's processes.
        for f in [self.sock, self.sock + ".lock"]:
            try:
                os.remove(f)
            except FileNotFoundError:
                pass
        self.event("stopped", counts=self.n, tabs=len(s["tabs"]) if s else None)


# ---- run 1: a working day ----
def kitty(ch, mods):  # ctrl 4, shift 1, alt 2
    return f"\x1b[{ord(ch)};{1 + mods}u".encode()


PREFIX = kitty("a", 4)
ESC = b"\x1b[27u"


def day(R):
    r = R.r
    R.call("ui-size", cols=200, rows=60)
    R.ui_open()
    rep = R.call("notify", text="mode=on")
    R.event("notify mode=on", ok=bool(rep and rep.get("ok")), err=(rep or {}).get("err"))
    agents = []
    names = iter(range(1, 10**9))

    def nm(prefix):
        return f"{prefix}{next(names)}"

    def open_pane(how, base=None):
        kind = r.choice(["agent", "agent", "soak", "sh", "sh", "sh"])
        name = nm({"agent": "a", "soak": "k", "sh": "s"}[kind])
        if kind == "agent":
            argv = [f"{R.bin}/claude", "--session-id", f"day-{name}"]
        elif kind == "soak":
            argv = [R.fake, "soak", str(r.randrange(10**6))]
        else:
            argv = []
        kw = dict(name=name, argv=argv, cwd=R.home)
        if how == "split":
            kw.update(pane=base, data=r.choice(["h", "v"]))
        rep = R.call("newtab" if how == "tab" else "split", **kw)
        return name if rep and rep.get("ok") else None

    for t in range(6):
        first = open_pane("tab")
        for _ in range(3):
            if first:
                open_pane("split", first)
    last_restart = time.time()
    while time.time() < R.end:
        time.sleep(r.uniform(0.1, 0.9))
        s = R.snap()
        if not s:
            time.sleep(2)
            continue
        panes = [pn for t in s["tabs"] for pn in t["panes"]]
        if not panes:
            open_pane("tab")
            continue
        shells = [p for p in panes if p["argv"] == [] or p["argv"][-1:] == ["sh"] or p["prog"] in ("phfake", "sh")]
        agents = [p for p in panes if p["name"].startswith("a")]
        pick = r.random()
        if time.time() - last_restart > float(os.environ.get("SOAK_RESTART_S", 1800)):
            restart(R, s)
            last_restart = time.time()
        elif pick < 0.25 and agents:
            p = r.choice(agents)
            R.call("send", pane=p["name"], data=r.choice(["work", "ask", "y", "finish", "fail", "work"]) + "\r")
        elif pick < 0.38 and shells:
            p = r.choice(shells)
            if r.random() < 0.3:
                n = r.choice([200, 2000, 20000, 100000])
                R.call("send", pane=p["name"], data=f"flood {n}\r")
                R.n["printed_est"] += n * 93
            else:
                R.call("send", pane=p["name"], data="echo " + "w" * r.randrange(1, 300) + "\r")
        elif pick < 0.44:
            if len(panes) < 30:
                open_pane("split", r.choice(panes)["name"])
        elif pick < 0.49:
            if len(panes) > 20:
                victim = r.choice(panes)
                R.call("kill", pane=victim["name"])
        elif pick < 0.52:
            if len(s["tabs"]) < 8:
                first = open_pane("tab")
                if first:
                    open_pane("split", first)
            elif len(s["tabs"]) > 4:
                for pn in r.choice(s["tabs"])["panes"]:
                    R.call("kill", pane=pn["name"])
        elif pick < 0.55:
            R.call("rename-tab", tab=r.randrange(1, len(s["tabs"]) + 1), name=r.choice(["shop", "api", "", "infra", "notes\x07x", "日本"]))
        elif pick < 0.60:
            p = r.choice(panes)
            R.call("resize-pane", pane=p["name"], data=r.choice("LRUD"), a=r.randrange(1, 12))
        elif pick < 0.70:
            # a key of ph's, then the same key or Escape to put it away
            k = r.choice(["C-a z", "C-a f", "C-a w", "C-a g", "C-a Space", "C-a ?"])
            R.call("press", data=k)
            time.sleep(r.uniform(0.2, 2))
            if r.random() < 0.3 and k in ("C-a f", "C-a w", "C-a g"):
                R.ui_send(b"sh")  # a filter typed
                time.sleep(0.3)
            R.call("press", data=k) if r.random() < 0.6 else R.ui_send(ESC)
        elif pick < 0.75:
            # copy mode: up, select, down, copy
            R.ui_send(PREFIX + b"[")
            for b in [b"k"] * r.randrange(1, 20) + [b" ", b"j", b"j", b"l" * 5, b"\r"]:
                R.ui_send(b)
                time.sleep(0.05)
            R.ui_send(b"q")
        elif pick < 0.80:
            # a mouse selection in the focused pane, and the wheel
            f = next((p for p in panes if p["name"] == s["focus"]), panes[0])
            x, y = f["x"] + 2, f["y"] + 2
            x2 = x + r.randrange(1, max(2, f["w"] - 2))
            seq = f"\x1b[<0;{x};{y}M\x1b[<32;{x2};{y}M\x1b[<32;{x2};{y + 1}M\x1b[<0;{x2};{y + 1}m"
            if r.random() < 0.5:
                seq += f"\x1b[<64;{x};{y}M" * 5 + f"\x1b[<65;{x};{y}M" * 6
            R.ui_send(seq.encode())
        elif pick < 0.86:
            R.ui_send(r.choice([kitty("h", 4), kitty("l", 4), kitty("j", 4), kitty("k", 4), PREFIX + b"n", PREFIX + b"p", PREFIX + b"N"]))
        elif pick < 0.90:
            R.call("tab", b=r.choice([1, -1]))
        elif pick < 0.93:
            R.ui_size = (r.randrange(80, 260), r.randrange(24, 75))
            R.call("ui-size", cols=R.ui_size[0], rows=R.ui_size[1])
        elif pick < 0.95:
            R.ui_close()  # detach, as closing the window
            time.sleep(r.uniform(0.5, 5))
            R.ui_open()
        elif pick < 0.97:
            R.call("next-needy")
        else:
            # typing into the focused pane through the client
            R.ui_send(("ls -la " + "x" * r.randrange(0, 40) + "\r").encode())
    R.event("day done")


def restart(R, before):
    """SIGTERM and a start with restore, as at a logout; the layout must come back."""
    lay = lambda s: [(t.get("name"), [p["name"] for p in t["panes"]]) for t in s["tabs"]]
    want = lay(before)
    R.ui_close()
    R.p.send_signal(signal.SIGTERM)
    try:
        R.p.wait(10)
    except subprocess.TimeoutExpired:
        R.event("daemon did not stop within 10 s of SIGTERM")
        R.p.kill()
        R.p.wait(10)
    R.n["restarts"] += 1
    if not R.start(True):
        return
    R.ui_open()
    got = None
    for _ in range(50):
        s = R.snap()
        got = lay(s) if s else None
        if got == want:
            break
        time.sleep(0.2)
    agents = sum(1 for t in before["tabs"] for p in t["panes"] if p["name"].startswith("a"))
    for _ in range(40):  # the agents take a moment to say they resumed
        resumed = sum(1 for t in (s or {}).get("tabs", []) for p in t["panes"] if p["name"].startswith("a") and "resum" in p["text"])
        if resumed >= agents:
            break
        time.sleep(0.2)
        s = R.snap()
    ok = got == want
    if not ok:
        R.n["restart_bad"] += 1
    R.event("restart", same_layout=ok, agents=agents, resumed_shown=resumed, want=want if not ok else None, got=got if not ok else None)


# ---- run 3: scrollback at its limit ----
PRINTER = r'''
import sys, time, random
r = random.Random(int(sys.argv[1])); i = 0; out = sys.stdout
while True:
    t = time.time(); b = []
    for _ in range(200):
        k = r.randrange(5)
        if k == 0: s = "plain " + "p" * r.randrange(0, 120)
        elif k == 1: s = "\x1b[3%dmcolour\x1b[0m " % r.randrange(8) + "c" * r.randrange(0, 80)
        elif k == 2: s = "wide 漢字😀 " * r.randrange(1, 12)
        elif k == 3: s = "long " + "w" * r.randrange(200, 700)
        else: s = "\x1b[1;4;7mstyled\x1b[0m " + "\x1b[38;2;%d;10;200mrgb\x1b[0m " % r.randrange(256) * r.randrange(1, 10)
        b.append("L%010d %s\r\n" % (i, s)); i += 1
    out.write("".join(b)); out.flush()
    time.sleep(max(0, 0.1 - (time.time() - t)))
'''


def scroll(R):
    r = R.r
    R.call("ui-size", cols=220, rows=60)
    R.ui_open()
    prog = f"{R.dir}/printer.py"
    with open(prog, "w") as f:
        f.write(PRINTER)
    names = []
    for i in range(4):
        n = f"f{i}"
        R.call("newtab", name=n, argv=[PY, prog, str(R.seed + i)], cwd=R.home)
        names.append(n)
    R.call("split", pane="f3", name="f4", argv=[PY, prog, str(R.seed + 4)], cwd=R.home, data="h")
    names.append("f4")
    last = 0
    first_seen = {}
    while time.time() < R.end:
        time.sleep(5)
        if time.time() - last < 600:
            R.call("tab", b=1)
            continue
        last = time.time()
        for n in names:
            a = time.time()
            rep = R.call("read", pane=n, history=True, timeout=60)
            ms = round((time.time() - a) * 1000)
            if not rep or not rep.get("ok"):
                R.event("history read failed", pane=n, ms=ms, err=(rep or {}).get("err"))
                continue
            text = rep.get("text", "")
            lines = text.split("\n")
            firstn = next((l[1:11] for l in lines if l.startswith("L") and l[1:11].isdigit()), None)
            lastn = next((l[1:11] for l in reversed(lines) if l.startswith("L") and l[1:11].isdigit()), None)
            R.event("history", pane=n, ms=ms, chars=len(text), rows=len(lines), first=firstn, last=lastn, prev_first=first_seen.get(n))
            first_seen[n] = firstn
    R.event("scroll done")


# ---- run 4: idle ----
def idle(R):
    R.call("ui-size", cols=200, rows=60)
    R.ui_open()
    for t in range(5):
        first = f"i{t}0"
        R.call("newtab", name=first, cwd=R.home)
        for k in range(1, 4):
            R.call("split", pane=first, name=f"i{t}{k}", data="h" if k != 2 else "v", cwd=R.home)
    R.call("tab", a=1)
    while time.time() < R.end:
        time.sleep(10)
    R.event("idle done")


def main():
    mode, name, hours, x = sys.argv[1], sys.argv[2], float(sys.argv[3]), int(sys.argv[4])
    R = Run(mode, name, hours, x if mode != "watch" else 0)
    R.event("begin", mode=mode, hours=hours, seed_or_pid=x, ph=PH)
    if mode == "watch":
        def daemons():
            return [p for p, pp, st, cmd in ps_rows() if pp == x and " daemon " in cmd]
        R.sampler(daemons)
        return
    if not R.start(False):
        sys.exit(1)
    threading.Thread(target=R.sampler, args=(lambda: [R.p.pid] if R.p and R.p.poll() is None else [],), daemon=True).start()
    try:
        {"day": day, "scroll": scroll, "idle": idle}[mode](R)
    except Exception as e:  # keep the daemon's numbers even if the driver breaks
        import traceback
        R.event("driver error", err=traceback.format_exc()[-1500:])
    finally:
        time.sleep(5)
        R.stop()


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, lambda *a: sys.exit(0))
    main()
