#!/usr/bin/env python3
"""Run the patched ph in this window. `drive.py demo` also types a script into it (through our own pty, never as system key events)."""
import fcntl, os, pty, select, shutil, signal, subprocess, sys, termios, time, tty
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../../../../tmp")); ph = root + "/ph-fx/target/release/ph"
d = root + "/show-ph"; shutil.rmtree(d, True); os.makedirs(d)
env = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX"))}
env |= {"PH_DIR": d, "PH_SOCK": os.path.expanduser("~/.ph-lk-cells-show.sock"), "PH_FX": "1", "PH_DEFAULT_CMD": "/bin/sh", "PS1": "$ ", "LANG": "en_US.UTF-8"}
demo = [(2.0, b"\x01s"), (3.0, b"\x01i"), (4.0, b"ls\r"), (4.8, b"\x08"), (5.5, b"\x0c"), (6.1, b"\x0b"), (6.8, b"\x08"), (7.2, b"echo typing while the line moves"), (8.0, b"\x01c"), (9.0, b"\x01s"), (10.0, b"\x1b1"), (10.8, b"\x1b2"), (11.6, b"\x1b1"), (12.4, b"\x01z"), (13.4, b"\x01z")] if "demo" in sys.argv else []
pid, fd = pty.fork()
if pid == 0: os.chdir(os.path.dirname(os.path.abspath(__file__))); os.execve(ph, [ph], env)
def size(*_): fcntl.ioctl(fd, termios.TIOCSWINSZ, fcntl.ioctl(0, termios.TIOCGWINSZ, b"\0" * 8))
size(); signal.signal(signal.SIGWINCH, size); os.kill(pid, signal.SIGWINCH)
signal.signal(signal.SIGTERM, lambda *_: sys.exit())
old = termios.tcgetattr(0); tty.setraw(0); t0 = time.time()
try:
    while True:
        r = select.select([0, fd], [], [], max(0, demo[0][0] - (time.time() - t0)) if demo else None)[0]
        if 0 in r: os.write(fd, os.read(0, 65536))
        if fd in r:
            b = os.read(fd, 1 << 20)
            if not b: break
            while b: b = b[os.write(1, b):]
        if demo and time.time() - t0 >= demo[0][0]: os.write(fd, demo.pop(0)[1])
except OSError: pass
finally:
    termios.tcsetattr(0, termios.TCSADRAIN, old)
    subprocess.run([ph, "kill-server"], env=env, capture_output=True)
