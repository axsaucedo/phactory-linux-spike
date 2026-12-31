#!/usr/bin/env python3
"""kprobe.py <log> <kitty-flags>: like oracle/probe.py, but turns on the kitty
keyboard flags Claude Code uses (5), bracketed paste and SGR any-motion mouse,
the same modes Claude sets. Logs every read as one hex line."""
import os, sys, termios, tty
log, flags = sys.argv[1], int(sys.argv[2])
fd = 0
saved = termios.tcgetattr(fd)
tty.setraw(fd)
os.write(1, b"\x1b[>%du\x1b[?2004h\x1b[?1003h\x1b[?1006h\x1b[?1004hREADY flags=%d\r\n" % (flags, flags))
with open(log, "ab", buffering=0) as f:
    while True:
        b = os.read(fd, 4096)
        if not b:
            break
        f.write(b.hex().encode() + b"\n")
        os.write(1, repr(b)[2:-1].encode()[:200] + b"\r\n")
        if b"\x18\x18q" in b:
            break
os.write(1, b"\x1b[<u\x1b[?2004l\x1b[?1003l\x1b[?1006l\x1b[?1004l")
termios.tcsetattr(fd, termios.TCSADRAIN, saved)
