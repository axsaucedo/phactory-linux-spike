# Small helpers for the hot reload spike: talk to a ph daemon, start and stop
# one, and drive the real client on a pty of our own. Standard library only.
import base64, json, os, pty, select, signal, socket, struct, subprocess, time

WT = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 6))
PH = os.path.join(WT, "target/release/ph")
FAKE = os.path.join(WT, "target/tools/phfake")
TMP = os.path.join(WT, "tmp/hr")


def frame(kind, payload):
    return kind + struct.pack(">I", len(payload)) + payload


def req(sock, obj, timeout=5):
    """One request on its own connection; the reply as a dict, or None."""
    try:
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(timeout)
        s.connect(sock)
        s.sendall(frame(b"J", json.dumps(obj).encode()))
        out = b""
        while True:
            b = s.recv(1 << 20)
            if not b:
                break
            out += b
        s.close()
        return json.loads(out[5:]) if len(out) > 5 else None
    except OSError:
        return None


def state(sock):
    r = req(sock, {"op": "state"})
    return json.loads(r["text"]) if r and r.get("ok") else None


def panes(st):
    return [p for t in st["tabs"] for p in t["panes"]] if st else []


def b64(s):
    return base64.b64encode(s.encode() if isinstance(s, str) else s).decode()


def send(sock, pane, text):
    return req(sock, {"op": "send", "pane": pane, "data": b64(text)})


def history(sock, pane):
    r = req(sock, {"op": "read", "pane": pane, "history": True}, timeout=30)
    return r["text"] if r and r.get("ok") else None


def start_daemon(sock, d, restore=False, binary=PH, env=None):
    os.makedirs(d, exist_ok=True)
    args = [binary, "daemon", sock, f"{d}/state.json", f"{d}/log.jsonl"] + (["restore"] if restore else [])
    e = dict(os.environ, PH_DEFAULT_CMD="/bin/sh", **(env or {}))
    e.pop("TMUX", None)
    p = subprocess.Popen(args, cwd=d, env=e, stdin=subprocess.DEVNULL, stdout=open(f"{d}/daemon.stderr", "a"), stderr=subprocess.STDOUT, start_new_session=True)
    wait_up(sock)
    return p


def wait_up(sock, n=None, timeout=20):
    """Time until the daemon answers state (with n panes, if given)."""
    t0 = time.time()
    while time.time() - t0 < timeout:
        st = state(sock)
        if st is not None and (n is None or len(panes(st)) == n):
            return time.time() - t0
        time.sleep(0.002)
    raise RuntimeError(f"daemon on {sock} not up")


def daemon_pid(sock):
    out = subprocess.run(["pgrep", "-f", f"ph daemon {sock}"], capture_output=True, text=True).stdout.split()
    return [int(x) for x in out]


def stop(sock):
    for pid in daemon_pid(sock):
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    t0 = time.time()
    while daemon_pid(sock) and time.time() - t0 < 5:
        time.sleep(0.01)
    for pid in daemon_pid(sock):
        os.kill(pid, signal.SIGKILL)
    if os.path.exists(sock):
        os.remove(sock)


class Client:
    """The real ph client on a pty of ours, with every output chunk timed."""

    def __init__(self, sock, cols=120, rows=40):
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            os.environ.update(PH_SOCK=sock, TERM="xterm-256color", LANG="en_US.UTF-8")
            os.environ.pop("TMUX", None)
            os.execv(PH, [PH])
        import fcntl, termios
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
        self.chunks = []  # (time, bytes)
        self.answered = False

    def pump(self, secs):
        end = time.time() + secs
        while time.time() < end:
            r, _, _ = select.select([self.fd], [], [], max(0, end - time.time()))
            if not r:
                continue
            try:
                b = os.read(self.fd, 1 << 16)
            except OSError:
                return False
            if not b:
                return False
            self.chunks.append((time.time(), b))
            # Answer the client's probe once, as a terminal would (DA1 last).
            if not self.answered and b"\x1b[c" in b:
                os.write(self.fd, b"\x1b[?62;22c")
                self.answered = True
        return True

    def type(self, s):
        os.write(self.fd, s.encode() if isinstance(s, str) else s)

    def alive(self):
        try:
            return os.waitpid(self.pid, os.WNOHANG) == (0, 0)
        except ChildProcessError:
            return False

    def close(self):
        try:
            os.kill(self.pid, signal.SIGTERM)
            os.waitpid(self.pid, 0)
        except (ProcessLookupError, ChildProcessError):
            pass
        os.close(self.fd)
