#!/usr/bin/env python3
"""A pty between a Ghostty window in the background and `ph`: usage proxy.py LOG ph-binary args...

A window that never comes to the front never has the focus, and ph then draws no pane in front and lets
nothing turn. This says once that the window has the focus and drops what Ghostty says about it after that
(learnings 2026-12-23). It also writes one line for everything ph sends: the time, the bytes, and whether
numbers for the shader are in it. That is the count of pictures ph asks Ghostty for.

A line "RATE SECONDS HEX" written to LOG.fifo makes it write those bytes to the window itself, RATE times a
second: a way to ask Ghostty for pictures without ph. "%d" in the bytes is the count, as 6 hex digits.
With a k before RATE the bytes go to ph instead, as keys typed in the window would.
"""
import fcntl, os, pty, select, signal, sys, termios, threading, time, tty
log = open(sys.argv[1], "w", buffering=1)
def size(): return fcntl.ioctl(0, termios.TIOCGWINSZ, b"\0" * 8)
pid, fd = pty.fork()
if pid == 0: os.execv(sys.argv[2], sys.argv[2:])
fcntl.ioctl(fd, termios.TIOCSWINSZ, size())
signal.signal(signal.SIGWINCH, lambda *_: fcntl.ioctl(fd, termios.TIOCSWINSZ, size()))
old = termios.tcgetattr(0); tty.setraw(0)
told = False
def tickle():
    while True:
        for line in open(sys.argv[1] + ".fifo"):
            rate, secs, data = line.split(); to = fd if rate[0] == "k" else 1; rate = rate.lstrip("k")
            data = bytes.fromhex(data); end = time.time() + float(secs); n = 0
            while time.time() < end:
                n += 1; os.write(to, data.replace(b"%d", b"%06x" % n)); time.sleep(1 / float(rate))
if not os.path.exists(sys.argv[1] + ".fifo"): os.mkfifo(sys.argv[1] + ".fifo")
threading.Thread(target=tickle, daemon=True).start()
try:
    while True:
        try: r, _, _ = select.select([0, fd], [], [], 1.0)
        except InterruptedError: continue
        if fd in r:
            try: b = os.read(fd, 1 << 16)
            except OSError: break
            if not b: break
            os.write(1, b); log.write(f"{time.time():.4f} {len(b)} {int(b'\x1b]4;' in b)}\n")
            if not told and b"\x1b[?1004h" in b: os.write(fd, b"\x1b[I"); told = True     # ph asked to be told of the focus
        if 0 in r:
            b = os.read(0, 1 << 16)
            if not b: break
            b = b.replace(b"\x1b[I", b"").replace(b"\x1b[O", b"")
            if b: os.write(fd, b)
finally:
    termios.tcsetattr(0, termios.TCSANOW, old)
