"""Throughput (cat of a large file through the daemon to an attached client) and keystroke echo
latency (a raw-mode echo program), each against the same program in a plain pty with no daemon."""
import os, pty, select, time, statistics, fcntl, termios, struct, json, sys
from outer import W, BIN, core
BIG = W + "/tmp/run/big.txt"
if not os.path.exists(BIG):
    with open(BIG, "w") as f:
        for i in range(400_000):
            f.write(f"\x1b[3{i%8}mline {i:07d} " + "abcdefghij" * 10 + "\x1b[0m\n")
SIZE = os.path.getsize(BIG)
ECHO = "import os,tty;tty.setraw(0)\nwhile True:\n d=os.read(0,64)\n if d==b'q': break\n os.write(1,d)"

def spawn(argv):
    pid, fd = pty.fork()
    if pid == 0:
        os.environ.pop("TMUX", None); os.execvp(argv[0], argv)
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
    return pid, fd

def read_until(fd, marker, t):
    buf, end = b"", time.time() + t
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.05)
        if r:
            try: d = os.read(fd, 1 << 16)
            except OSError: return False
            buf = (buf + d)[-200:]
            if marker in buf: return True
    return False

def run(argv, via):
    if via:
        p = core("new", "--cwd", W + "/tmp", "--size", "120x40", "--", "sh", "-c", "sleep 1.5; " + argv)["pane"]
        pid, fd = spawn([BIN, "attach", str(p)])
    else:
        p = None
        pid, fd = spawn(["sh", "-c", "sleep 1.5; " + argv])
    return pid, fd, p

def stop(pid, fd, p):
    try: os.kill(pid, 9)
    except OSError: pass
    os.waitpid(pid, 0); os.close(fd)
    if p: core("kill", p)

def measure(via):
    pid, fd, p = run(f"cat {BIG}; echo DO''NE; sleep 5", via)
    t0 = time.time(); ok = read_until(fd, b"DONE", 120); dt = time.time() - t0 - 1.5
    stop(pid, fd, p)
    pid, fd, p = run("python3 " + os.path.dirname(os.path.abspath(__file__)) + "/echo.py", via)
    time.sleep(2.5); read_until(fd, b"\x00", 0.3)
    lat = []
    for i in range(300):
        c = bytes([97 + i % 26])
        t = time.perf_counter(); os.write(fd, c)
        if read_until(fd, c, 1): lat.append((time.perf_counter() - t) * 1000)
    stop(pid, fd, p)
    lat.sort()
    return {"ok": ok, "MB": round(SIZE / 1e6, 1), "seconds": round(dt, 2), "MB_per_s": round(SIZE / 1e6 / dt, 1),
            "echo_ms_median": round(statistics.median(lat), 3), "echo_ms_p99": round(lat[int(len(lat) * .99) - 1], 3), "samples": len(lat)}
print(json.dumps({"plain pty": measure(False), "through daemon + attach": measure(True)}, indent=1))
