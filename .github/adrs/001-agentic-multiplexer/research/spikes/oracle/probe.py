#!/usr/bin/env python3
"""Probe: a program that records exactly which bytes it receives on stdin.

Usage: probe.py <logfile> [kitty] [paste] [mouse] [focus]
Enables the named input modes on its terminal, prints READY, then appends every chunk it
reads to <logfile> as one hex line. Ctrl-X Ctrl-X q (18 18 71) ends it and restores the modes.
"""
import os, sys, termios, tty

log, modes = sys.argv[1], set(sys.argv[2:])
on = {"kitty": "\x1b[>1u", "paste": "\x1b[?2004h", "mouse": "\x1b[?1000h\x1b[?1006h", "focus": "\x1b[?1004h"}
off = {"kitty": "\x1b[<u", "paste": "\x1b[?2004l", "mouse": "\x1b[?1000l\x1b[?1006l", "focus": "\x1b[?1004l"}
fd = sys.stdin.fileno()
saved = termios.tcgetattr(fd)
tty.setraw(fd)
label = ",".join(sorted(modes)) or "legacy"
os.write(1, ("".join(on[m] for m in sorted(modes)) + "READY %s\r\n" % label).encode())
if "mouse" in modes:
    os.write(1, b"\x1b[6n")  # cursor report: lets the harness work out pane-relative click cells
seen = b""
with open(log, "ab", buffering=0) as f:
    while True:
        b = os.read(fd, 4096)
        if not b:
            break
        f.write(b.hex().encode() + b"\n")
        os.write(1, repr(b)[2:-1].encode()[:200] + b"\r\n")
        seen = (seen + b)[-3:]
        if seen == b"\x18\x18q":
            break
os.write(1, "".join(off[m] for m in sorted(modes)).encode())
termios.tcsetattr(fd, termios.TCSADRAIN, saved)
