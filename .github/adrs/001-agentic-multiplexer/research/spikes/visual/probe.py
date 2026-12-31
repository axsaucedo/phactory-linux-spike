#!/usr/bin/env python3
"""Probe: print swatches in test key colours, then cycle palette entry 250 through OSC 4."""
import sys, time
w = sys.stdout.write
w("\x1b[2J\x1b[H\x1b[?25l")
keys = [(2,200,62), (90,197,83), (255,0,255), (17,34,51), (3,200,62), (2,201,62)]
for r,g,b in keys:
    w(f"\x1b[48;2;{r};{g};{b}m{' '*12}\x1b[0m  bg {r},{g},{b}   ")
    w(f"\x1b[38;2;{r};{g};{b}m\u2588\u2588\u2588\u2588 \u2502\u2500\u2500\u2500\u2502 fg text\x1b[0m\r\n")
w("\r\nexpect: first four rows magenta in bg and in solid glyphs; last two (one step off) yellow\r\n")
sys.stdout.flush()
cols = ["ff0000", "00ff00", "0000ff", "ffffff"]
for i in range(int(sys.argv[1]) if len(sys.argv) > 1 else 20):
    w(f"\x1b]4;250;#{cols[i%4]}\x1b\\")
    w(f"\x1b[12;1Hpalette 250 = #{cols[i%4]}   ")
    sys.stdout.flush()
    time.sleep(1.0)
