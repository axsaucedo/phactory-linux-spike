#!/usr/bin/env python3
"""Typing echo through the real daemon, client and a pty: a key in, its letter on the wire out.
usage: echo.py <ph binary> <off|rest|loop> <panes> [keys] [flood] [stall]
  off: no pictures. rest: pictures, still. loop: pictures moving all the time. flood: another pane prints."""
import fcntl, json, os, pty, random, re, resource, select, shutil, struct, subprocess, sys, termios, time
ph, mode, panes = sys.argv[1], sys.argv[2], int(sys.argv[3])
keys = int(sys.argv[4]) if len(sys.argv) > 4 else 300
flood = "flood" in sys.argv
home = os.path.expanduser("~"); sock = f"{home}/.ph-lk-cells-echo.sock"
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../../../../tmp/echo-ph")); shutil.rmtree(root, True); os.makedirs(root)
env = {k: v for k, v in os.environ.items() if not k.startswith(("PH_", "TMUX"))}
env |= {"PH_DIR": root, "PH_SOCK": sock, "PH_DEFAULT_CMD": "/bin/cat", "TERM": "xterm-ghostty", "LANG": "en_US.UTF-8"}
if mode != "off": env["PH_FX"] = "1"
if mode == "loop": env["PH_FX_LOOP"] = "1"
daemon = subprocess.Popen([ph, "daemon", sock, root + "/layout.json"], env=env, stdout=subprocess.DEVNULL, stderr=open(root + "/err", "w"))
for _ in range(250):
    if os.path.exists(sock): break
    time.sleep(.02)
run = lambda *a: subprocess.run([ph, *a], env=env, capture_output=True, text=True)
pid, fd = pty.fork()
if pid == 0: os.execve(ph, [ph], env)
cols, rows = (110, 32) if panes < 5 else (220, 64)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * 16, rows * 33))
buf = b""; total = 0
def pump(t):
    global buf, total
    if select.select([fd], [], [], t)[0]:
        b = os.read(fd, 1 << 20); total += len(b); buf += b; return True
    return False
t0 = time.time(); told = False
while time.time() - t0 < 2.5:
    pump(.02)
    if not told and b"\x1b[16t" in buf:
        os.write(fd, b"\x1b[?0u\x1b]11;rgb:0000/0000/0000\x1b\\\x1b[6;33;16t\x1b[?62;22c"); told = True
for i in range(panes - 1):
    run("new", "/bin/cat") if panes > 4 and i % 4 == 3 else os.write(fd, b"\x01i" if i % 2 else b"\x01s"); [pump(.01) for _ in range(30)]
if flood: os.write(fd, b"\x01s"); time.sleep(.3)
t0 = time.time()
while time.time() - t0 < 2.5: pump(.02)
apc = re.compile(rb"\x1b_G.*?\x1b\\", re.S)
cpu = lambda p: sum(float(x) * m for x, m in zip(subprocess.run(["ps", "-o", "cputime=", "-p", str(p)], capture_output=True, text=True).stdout.strip().replace("-", ":").split(":")[::-1], (1, 60, 3600)))
uploads = len(re.findall(rb"a=t,", buf)); total = 0; c0, d0 = cpu(daemon.pid), cpu(pid); t0 = time.time()
while time.time() - t0 < 6: pump(.05)
idle = {"pictures": uploads, "idle_bytes_s": round(total / 6), "idle_daemon_cpu": round((cpu(daemon.pid) - c0) / 6 * 100, 2), "idle_client_cpu": round((cpu(pid) - d0) / 6 * 100, 2)}
if "stall" in sys.argv:
    # a client nobody reads for 3 s: what is waiting for it, and how fast it is current again
    time.sleep(3); total = 0; t0 = time.time()
    while time.time() - t0 < .05: pump(.005)
    idle |= {"bytes_after_3s_stall": total}
ms = []
for k in range(keys):
    end = time.time() + random.uniform(.02, .05)
    while time.time() < end: pump(max(0, end - time.time()))
    buf = b""; t = time.perf_counter(); os.write(fd, b"Q")
    while b"Q" not in apc.sub(b"", buf):
        if time.perf_counter() - t > 2: break
        pump(.5)
    ms.append((time.perf_counter() - t) * 1000)
    if k % 30 == 29: os.write(fd, b"\r")
ms.sort(); q = lambda p: round(ms[int((len(ms) - 1) * p)], 2)
print(json.dumps({"mode": mode, "panes": panes, "echo_ms_p50": q(.5), "p95": q(.95), "p99": q(.99), "max": q(1)} | idle), flush=True)
run("kill-server"); time.sleep(.3)
for p in (daemon.pid, pid):
    try: os.kill(p, 9)
    except OSError: pass
try: os.remove(sock)
except OSError: pass
