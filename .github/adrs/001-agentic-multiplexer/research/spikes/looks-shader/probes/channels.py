#!/usr/bin/env python3
"""Each step also prints a letter: Ghostty refreshes most uniforms only when a cell changed.
Sends the numbers channels.glsl checks. Run by probes/run.py."""
import sys, time
w = lambda s: (sys.stdout.write(s), sys.stdout.flush())
w("\x1b[2J\x1b[H")
for a in range(16, 256, 80):
    w("\x1b]4" + "".join(f";{i};#{(i*7)%256:02x}{(i*31+5)%256:02x}{255-i:02x}" for i in range(a, min(a + 80, 256))) + "\x1b\\")
w("\x1b]10;#c9cacb\x1b\\\x1b]11;#010203\x1b\\\x1b]17;#090807\x1b\\\x1b[6 q")
w("\x1b[2;1H" + "".join(f"\x1b[48;2;{(i*5&15)*17};{((i*3+1)&15)*17};{((i*11+7)&15)*17}m " for i in range(100)))
w("\x1b[3;1H" + "".join(f"\x1b[48;2;{i*5&255};{(i*13+1)&255};{(i*11+7)&255}m " for i in range(100)) + "\x1b[0m\x1b[8;5H")
time.sleep(4)
w("\x1b]12;#123457\x1b\\"); w("a")                      # colour change: stamps the clock, visible cursor
time.sleep(4)
w("\x1b[?25l"); w("b"); time.sleep(3)
w("\x1b]12;#123458\x1b\\"); w("c"); time.sleep(5)       # the same with the cursor hidden: does the stamp still come?
