"""Oracle harness: run a multiplexer client in a pty we own, with libghostty-vt as the outer
terminal, and drive it like a user would. Targets share one adapter shape (see Target).

Every target starts its panes in /bin/sh with a scratch HOME, so a zsh that
attaches to tmux never runs, and nothing touches other tmux, herdr or tuios servers.
"""
import json, os, pty, select, shutil, signal, struct, subprocess, termios, fcntl, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
WT = os.path.abspath(os.path.join(HERE, *[".."] * 6))
TMP = os.environ.get("ORACLE_TMP") or os.path.join(WT, "tmp", "oracle")
PID = os.getpid() % 100000
VTTERM = os.path.join(WT, "tmp", "bin", "vtterm")
os.makedirs(TMP, exist_ok=True)


class Outer:
    """The outer terminal: libghostty-vt in a helper process (vtterm.c)."""

    def __init__(self, cols, rows):
        self.p = subprocess.Popen([VTTERM, str(cols), str(rows)], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.lock = threading.Lock()

    def _cmd(self, line, payload=b""):
        with self.lock:
            self.p.stdin.write(line.encode() + b"\n" + payload)
            self.p.stdin.flush()
            return self.p.stdout.readline().decode()

    def feed(self, data):
        r = self._cmd("feed %d" % len(data), data)
        return bytes.fromhex(r[3:].strip())

    def resize(self, c, r): self._cmd("resize %d %d" % (c, r))
    def dump(self): return json.loads(self._cmd("dump"))
    def modes(self): return json.loads(self._cmd("modes"))
    def _hex(self, line): return bytes.fromhex(self._cmd(line)[3:].strip())
    def key(self, key, mods=0, text=""): return self._hex("key %d %d %s" % (key, mods, text.encode().hex() or "-"))
    def mouse(self, action, button, col, row, mods=0): return self._hex("mouse %d %d %d %d %d" % (action, button, mods, col, row))
    def focus(self, lost): return self._hex("focus %d" % (1 if lost else 0))
    def paste(self, text): return self._hex("paste %s" % text.encode().hex())
    def close(self): self.p.kill()


class PtyRun:
    """A command in a pty we own; its output goes to the outer terminal, whose replies go back."""

    def __init__(self, argv, env, cols, rows, cwd=None, filt=None):
        self.outer = Outer(cols, rows)
        self.filt = filt  # optional input filter: bytes -> bytes (used to seed bugs)
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            if cwd: os.chdir(cwd)
            os.execvpe(argv[0], argv, env)
        self.set_winsize(cols, rows)
        self.raw = bytearray(); self.last_out = time.time(); self.alive = True
        threading.Thread(target=self._pump, daemon=True).start()

    def set_winsize(self, cols, rows):
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * 8, rows * 16))

    def _pump(self):
        while self.alive:
            try:
                r, _, _ = select.select([self.fd], [], [], 0.2)
                if not r: continue
                d = os.read(self.fd, 65536)
            except OSError:
                break
            if not d: break
            self.raw += d; self.last_out = time.time()
            rep = self.outer.feed(d)
            if rep: os.write(self.fd, rep)
        self.alive = False

    def write(self, b):
        if self.filt: b = self.filt(b)
        if b: os.write(self.fd, b)

    def resize(self, cols, rows):
        self.outer.resize(cols, rows); self.set_winsize(cols, rows)
        try: os.kill(self.pid, signal.SIGWINCH)
        except ProcessLookupError: pass

    def screen(self): return self.outer.dump()

    def text(self): return "\n".join(l.rstrip() for l in self.screen()["lines"])

    def wait_text(self, s, timeout=8.0):
        end = time.time() + timeout
        while time.time() < end:
            if s in self.text(): return True
            time.sleep(0.03)
        raise TimeoutError("text %r not on screen:\n%s" % (s, self.text()))

    def wait_stable(self, quiet=0.15, timeout=5.0):
        end = time.time() + timeout
        while time.time() < end:
            if time.time() - self.last_out >= quiet: return True
            time.sleep(0.02)
        return False

    def stop(self):
        self.alive = False
        try: os.kill(self.pid, signal.SIGKILL); os.waitpid(self.pid, 0)
        except (ProcessLookupError, ChildProcessError): pass
        try: os.close(self.fd)
        except OSError: pass
        self.outer.close()


def scratch_env(name):
    """A clean environment: scratch HOME and XDG dirs, /bin/sh, no multiplexer variables."""
    home = os.path.join(TMP, "home-" + name)
    shutil.rmtree(home, ignore_errors=True)  # fresh state every start (tuios restores old sessions)
    os.makedirs(home, exist_ok=True)
    env = {k: v for k, v in os.environ.items()
           if not k.startswith(("TMUX", "ZELLIJ", "HERDR", "TUIOS", "ZDOTDIR", "ITERM", "TERM_PROGRAM"))}
    env.update(HOME=home, SHELL="/bin/sh", TERM="xterm-ghostty", COLORTERM="truecolor", LANG="en_US.UTF-8",
               XDG_CONFIG_HOME=home + "/.config", XDG_DATA_HOME=home + "/.local/share", XDG_STATE_HOME=home + "/.local/state",
               XDG_CACHE_HOME=home + "/.cache", XDG_RUNTIME_DIR=os.path.expanduser("~/.r2o-%s-%d" % (name, PID)), PS1="$ ",
               ENV="/dev/null")
    os.makedirs(env["XDG_RUNTIME_DIR"], mode=0o700, exist_ok=True)
    # Ghostty's terminfo is not installed for the scratch HOME; fall back to xterm-256color.
    if subprocess.run(["infocmp", "xterm-ghostty"], capture_output=True).returncode != 0:
        env["TERM"] = "xterm-256color"
    return env


def kill_mine(name, home):
    """Kill processes called <name> whose environment has our scratch HOME (never the owner's)."""
    for pid in subprocess.run(["pgrep", "-f", "(^|/)%s( |$)" % name], capture_output=True, text=True).stdout.split():
        env = subprocess.run(["ps", "-E", "-p", pid, "-o", "command="], capture_output=True, text=True).stdout
        if "HOME=" + home + " " in env + " ":
            os.kill(int(pid), signal.SIGTERM)


class Target:
    """Adapter interface. A target runs as a client in our pty; structural actions go through
    keys (what the user presses) or the target's CLI (what an agent would call)."""
    name = "base"
    origin = (0, 0)  # top-left cell of the first pane on the outer screen

    def __init__(self, cols=120, rows=40, filt=None):
        self.cols, self.rows, self.filt = cols, rows, filt
        self.env = scratch_env(self.name)

    def start(self): raise NotImplementedError
    def ready(self):
        """Keys typed right after start are dropped by some targets (Zellij, tuios): retry a
        harmless command until its output shows, then clear the screen."""
        for i in range(40):
            self.run.write(b"echo ok-$((40+2))\r")
            end = time.time() + 0.3 + 0.05 * i
            while time.time() < end:
                if "ok-42" in self.run.text():
                    self.run.write(b"clear\r"); time.sleep(0.3); return i + 1
                time.sleep(0.02)
        raise TimeoutError("target never echoed input")

    def stop(self):
        if getattr(self, "run", None): self.run.stop()
        shutil.rmtree(self.env["XDG_RUNTIME_DIR"], ignore_errors=True)
        if self.env.get("HERDR_SOCKET_PATH"):
            try: os.unlink(self.env["HERDR_SOCKET_PATH"])
            except OSError: pass
    def send(self, b): self.run.write(b)
    def type(self, s): self.run.write(s.encode())
    def wait_text(self, s, timeout=8.0): return self.run.wait_text(s, timeout)
    def layout(self): return None  # list of panes {id, x, y, w, h, active, cwd}
    def pane_text(self, pane=None): return None  # text of one pane, if the target can say
    def action(self, name, *args): raise NotImplementedError(name)


class Direct(Target):
    """No multiplexer: the shell runs straight in the outer terminal. The reference for keys."""
    name = "direct"

    def start(self):
        self.run = PtyRun(["/bin/sh"], self.env, self.cols, self.rows, cwd=self.env["HOME"], filt=self.filt)
        self.run.wait_text("$")


class Tmux(Target):
    name = "tmux"
    origin = (0, 1)  # status line at the top

    def __init__(self, *a, conf=os.path.join(HERE, "tmux.conf"), sock=None, **k):
        super().__init__(*a, **k)
        self.conf, self.sock = conf, sock or "oracle%d" % PID
        self.env["ORACLE_CLIP"] = os.path.join(self.env["HOME"], "clip")

    def tm(self, *args):
        return subprocess.run(["tmux", "-L", self.sock, "-f", self.conf] + list(args), env=self.env,
                              capture_output=True, text=True).stdout

    def start(self):
        self.tm("kill-server")
        self.run = PtyRun(["tmux", "-L", self.sock, "-f", self.conf, "new-session", "-s", "o", "/bin/sh"], self.env,
                          self.cols, self.rows, cwd=self.env["HOME"], filt=self.filt)
        self.run.wait_text("$")

    def stop(self):
        self.tm("kill-server"); super().stop()

    def layout(self):
        out = self.tm("list-panes", "-F", "#{pane_id} #{pane_left} #{pane_top} #{pane_width} #{pane_height} #{pane_active} #{pane_current_path}")
        return [dict(zip(["id", "x", "y", "w", "h", "active", "cwd"], l.split(" ", 6))) for l in out.splitlines()]

    def pane_text(self, pane=None):
        return self.tm("capture-pane", "-p", *(["-t", pane] if pane else []))

    def windows(self):
        return self.tm("list-windows", "-F", "#{window_index} #{window_name} #{window_active} #{window_panes}").splitlines()


class Zellij(Target):
    name = "zellij"
    origin = (0, 1)

    def start(self):
        cfg = os.path.join(self.env["HOME"], "zcfg"); os.makedirs(cfg, exist_ok=True)
        open(os.path.join(cfg, "config.kdl"), "w").write(
            'default_shell "/bin/sh"\nshow_startup_tips false\nshow_release_notes false\npane_frames true\n'
            'session_serialization false\nmouse_mode true\n')
        self.env["ZELLIJ_CONFIG_DIR"] = cfg
        self.session = "oz%d" % os.getpid()
        self.run = PtyRun(["zellij", "--config-dir", cfg, "--session", self.session], self.env, self.cols, self.rows,
                          cwd=self.env["HOME"], filt=self.filt)
        self.run.wait_text("$", timeout=15)

    def z(self, *args):
        return subprocess.run(["zellij", "--session", self.session] + list(args), env=self.env, capture_output=True, text=True).stdout

    def stop(self):
        subprocess.run(["zellij", "kill-session", self.session], env=self.env, capture_output=True)
        subprocess.run(["zellij", "delete-session", "--force", self.session], env=self.env, capture_output=True)
        super().stop(); kill_mine("zellij", self.env["HOME"])


class Herdr(Target):
    name = "herdr"

    def start(self):
        self.env["HERDR_HOME"] = os.path.join(self.env["HOME"], ".herdr")
        self.env["HERDR_SOCKET_PATH"] = os.path.expanduser("~/.r2o-h%d.sock" % PID)
        self.run = PtyRun(["herdr"], self.env, self.cols, self.rows, cwd=self.env["HOME"], filt=self.filt)
        end = time.time() + 15
        while time.time() < end and not ("esc close" in self.run.text() or "$" in self.run.text()):
            time.sleep(0.05)
        if "esc close" in self.run.text():
            self.run.write(b"\x1b")  # first-run settings dialog
        self.run.wait_text("$", timeout=15)

    def stop(self):
        subprocess.run(["herdr", "server", "stop"], env=self.env, capture_output=True, timeout=10)
        super().stop(); kill_mine("herdr", self.env["HOME"])


class Tuios(Target):
    name = "tuios"

    def start(self):
        self.run = PtyRun(["tuios"], self.env, self.cols, self.rows, cwd=self.env["HOME"], filt=self.filt)
        self.run.wait_text("new window", timeout=15)
        self.run.write(b"n")  # no window at start
        self.run.wait_text("$", timeout=15)

    def stop(self):
        super().stop(); kill_mine("tuios", self.env["HOME"])
        time.sleep(0.3); shutil.rmtree(self.env["XDG_RUNTIME_DIR"], ignore_errors=True)  # the daemon recreates it


TARGETS = {c.name: c for c in (Direct, Tmux, Zellij, Herdr, Tuios)}
