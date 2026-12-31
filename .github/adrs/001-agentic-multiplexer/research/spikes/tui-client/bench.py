#!/usr/bin/env python3
"""Keystroke echo latency and CPU, measured at the client's pty (what the outer terminal gets).

The pane runs a tiny program that answers every byte with a numbered token; we time from
writing a key into the client's pty until that token comes out of it. Targets: amux attach
(pass-through), amux ui with a two-pane split, tmux 3.4 with a two-pane split.
Then CPU: both panes of the split print 200,000 lines; CPU of client and server by ps.

Usage: bench.py <tmp dir>
"""
import os, pty, select, statistics, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
AMUX = os.path.join(HERE, "bin", "amux")
TMP = os.path.abspath(sys.argv[1])
ECHO = os.path.join(TMP, "echoer.py")
open(ECHO, "w").write(
    "import os,sys,tty\ntty.setraw(0)\nn=0\nwhile True:\n b=os.read(0,64)\n if not b: break\n"
    " for _ in b:\n  n+=1; os.write(1,('#%d;\\r\\n'%n).encode())\n")
env = {k: v for k, v in os.environ.items() if not k.startswith(("TMUX", "ITERM", "TERM_PROGRAM"))}
env.update(AMUX_SOCK=os.path.expanduser("~/.r3-tb.sock"), AMUX_SHELL="/bin/zsh -f", TERM="xterm-256color")
PROG = [sys.executable, ECHO]


def spawn(argv):
    pid, fd = pty.fork()
    if pid == 0:
        os.execvpe(argv[0], argv, env)
    import fcntl, struct, termios
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    return pid, fd


def drain(fd, t=0.5):
    end = time.time() + t
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.05)
        if r:
            try: os.read(fd, 1 << 16)
            except OSError: return


def echo(fd, n=200, start=0):
    drain(fd, 1.0)
    lat, lost = [], 0
    for i in range(1, n + 1):
        tok = ("#%d;" % (start + i)).encode()
        buf = b""
        t0 = time.perf_counter()
        os.write(fd, b"x")
        while tok not in buf:
            r, _, _ = select.select([fd], [], [], 0.5)
            if not r:
                lost += 1
                break
            buf += os.read(fd, 1 << 16)
        lat.append((time.perf_counter() - t0) * 1000)
        time.sleep(0.01)
    lat.sort()
    return ("lost %d, " % lost) + "p50 %.2f ms, p90 %.2f ms, p99 %.2f ms, max %.2f ms" % (lat[len(lat) // 2], lat[int(len(lat) * .9)], lat[int(len(lat) * .99)], lat[-1])


def cpu(pid):
    out = subprocess.run(["ps", "-o", "time=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    if not out: return 0.0
    m, s = out.split(":")
    return int(m) * 60 + float(s)


def a(*args): return subprocess.run([AMUX] + list(args), env=env, capture_output=True, text=True).stdout


def main():
    res = {}
    dpid = int(subprocess.run([AMUX, "daemon", os.path.join(TMP, "bench.log")], env=env, capture_output=True, text=True).stdout)
    time.sleep(0.5)
    try:
        a("new", "-cwd", TMP, "--", *PROG)
        pid, fd = spawn([AMUX, "attach", "1"])
        res["amux attach (pass-through, one pane)"] = echo(fd)
        os.kill(pid, 9); os.waitpid(pid, 0); os.close(fd)
        a("split", "1", "h", "--", "/bin/zsh", "-f")
        a("focus", "1")
        pid, fd = spawn([AMUX, "ui"])
        time.sleep(0.8)
        res["amux ui (split, focused pane)"] = echo(fd, start=200)
        print(res, flush=True)
        # CPU while both panes scroll
        a("kill", "1")
        time.sleep(0.3)
        a("split", "2", "h", "--", "/bin/zsh", "-f")
        time.sleep(0.5)
        L = a("list")
        ids = [l.split("\t")[0] for l in L.splitlines()]
        c0, d0, t0 = cpu(pid), cpu(dpid), time.time()
        for i in ids:
            a("send", i, "for i in {1..200000}; do echo \\\"line $i of the scroll test with some text\\\"; done; echo DONE-$((40+2))\\r")
        end = time.time() + 90
        while time.time() < end:
            drain(fd, 0.2)
            if all("DONE-42" in a("text", i) for i in ids): break
        el = time.time() - t0
        res["scroll 2x200k lines: wall s"] = round(el, 1)
        res["scroll: client CPU s"] = round(cpu(pid) - c0, 2)
        res["scroll: daemon CPU s"] = round(cpu(dpid) - d0, 2)
        os.kill(pid, 9); os.waitpid(pid, 0)
    finally:
        os.kill(dpid, 15)
    # tmux 3.4, private server, same echo program in a split
    sock = "r3tb%d" % os.getpid()
    conf = os.path.join(HERE, "..", "oracle", "tmux.conf")
    pid, fd = spawn(["tmux", "-L", sock, "-f", conf, "new-session", "-s", "b", *PROG])
    time.sleep(1.0)
    subprocess.run(["tmux", "-L", sock, "split-window", "-h", "/bin/zsh", "-f"], env=env)
    subprocess.run(["tmux", "-L", sock, "select-pane", "-L"], env=env)
    res["tmux 3.4 (split, focused pane)"] = echo(fd)
    srv = subprocess.run(["tmux", "-L", sock, "display", "-p", "#{pid}"], env=env, capture_output=True, text=True).stdout.strip()
    subprocess.run(["tmux", "-L", sock, "kill-pane", "-t", "{left}"], env=env)
    subprocess.run(["tmux", "-L", sock, "split-window", "-h", "/bin/zsh", "-f"], env=env)
    time.sleep(0.5)
    panes = subprocess.run(["tmux", "-L", sock, "list-panes", "-F", "#{pane_id}"], env=env, capture_output=True, text=True).stdout.split()
    c0, d0, t0 = cpu(pid), cpu(int(srv)), time.time()
    for p in panes:
        subprocess.run(["tmux", "-L", sock, "send-keys", "-t", p, 'for i in {1..200000}; do echo "line $i of the scroll test with some text"; done; echo DONE-$((40+2))', "Enter"], env=env)
    end = time.time() + 120
    while time.time() < end:
        drain(fd, 0.2)
        if all("DONE-42" in subprocess.run(["tmux", "-L", sock, "capture-pane", "-p", "-t", p], env=env, capture_output=True, text=True).stdout for p in panes): break
    res["tmux scroll 2x200k lines: wall s"] = round(time.time() - t0, 1)
    res["tmux scroll: client CPU s"] = round(cpu(pid) - c0, 2)
    res["tmux scroll: server CPU s"] = round(cpu(int(srv)) - d0, 2)
    subprocess.run(["tmux", "-L", sock, "kill-server"], env=env)
    os.kill(pid, 9)
    for k, v in res.items():
        print("%s: %s" % (k, v))


if __name__ == "__main__":
    main()
