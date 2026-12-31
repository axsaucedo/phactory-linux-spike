#!/usr/bin/env python3
"""What reaches the outer terminal when ph runs inside tmux (a private tmux server, not yours), and
what ph leaves behind on detach. No window: a pty stands in for the terminal."""
import fcntl, os, pathlib, pty, re, select, struct, subprocess, sys, termios, time
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "tools"))
from stage import PH, TMP, Stage
def run(argv, env, secs, during=lambda fd: None):
    pid, fd = pty.fork()
    if pid == 0: os.execvpe(argv[0], argv, env)
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 34, 120, 1920, 1122)); out = b""; t = time.time(); done = False
    while time.time() - t < secs:
        if select.select([fd], [], [], 0.05)[0]:
            try: out += os.read(fd, 65536)
            except OSError: break
        if not done and time.time() - t > secs / 2: during(fd); done = True
    return pid, out
s = Stage("btw", window=False)
try:
    s.do("newtab", argv=["/bin/cat"], cwd="/"); env = {**s.env, "TERM": "xterm-256color"}
    pid, out = run([str(PH), "attach"], env, 4, lambda fd: os.write(fd, b"\x01d"))
    print("plain: palette writes", len(re.findall(rb"\x1b\]4;\d+;#", out)), "| after detach: palette reset", b"\x1b]104\x1b" in out, ", cursor colour reset", b"\x1b]112\x1b" in out)
    pid, out = run(["tmux", "-L", "lk-shader", "-f", "/dev/null", "new-session", str(PH), "attach"], env, 4)
    print("in tmux:", subprocess.run(["tmux", "-V"], capture_output=True, text=True).stdout.strip(), "palette writes that got through", len(re.findall(rb"\x1b\]4;\d+;", out)))
finally:
    subprocess.run(["tmux", "-L", "lk-shader", "kill-server"]); s.close()
