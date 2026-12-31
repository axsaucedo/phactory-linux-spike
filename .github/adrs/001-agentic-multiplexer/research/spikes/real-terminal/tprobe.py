#!/usr/bin/env python3
"""tprobe.py <log>: raw mode; log the arrival time of every read (one line: time hex)."""
import os, sys, termios, time, tty
fd = 0
tty.setraw(fd)
os.write(1, b"READY\r\n")
with open(sys.argv[1], "a", buffering=1) as f:
    while True:
        b = os.read(fd, 4096)
        f.write("%.6f %s\n" % (time.time(), b.hex()))
        if b"q" in b:
            break
