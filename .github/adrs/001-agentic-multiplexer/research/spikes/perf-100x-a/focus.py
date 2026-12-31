#!/usr/bin/env python3
"""Runs a program in the test window as if the owner were in it: says once that the window has the focus, and keeps the
real reports from it, since a window of ours never has it.   usage: focus.py PROGRAM..."""
import fcntl, os, pty, select, signal, struct, sys, termios, time, tty
pid, fd = pty.fork()
if pid == 0: os.execvp(sys.argv[1], sys.argv[1:])
def size(*_): fcntl.ioctl(fd, termios.TIOCSWINSZ, fcntl.ioctl(0, termios.TIOCGWINSZ, bytes(8)))
size(); signal.signal(signal.SIGWINCH, size); tty.setraw(0); said = time.time() + 1.5; end = time.time() + 600
while time.time() < end:
    if said and time.time() > said: os.write(fd, b"\x1b[I"); said = 0
    for f in select.select([0, fd], [], [], 0.2)[0]:
        try: b = os.read(f, 1 << 16)
        except OSError: sys.exit()
        if not b: sys.exit()
        if f == 0: b = b.replace(b"\x1b[I", b"").replace(b"\x1b[O", b"")
        os.write(fd if f == 0 else 1, b)
