"""Runs inside a pane: turns on the modes a modern TUI asks for, then logs every input read (hex) to argv[1]."""
import os, sys, tty, time
modes = sys.argv[2] if len(sys.argv) > 2 else ""
tty.setraw(0)
seq = {"kitty": "\x1b[>1u", "paste": "\x1b[?2004h", "mouse": "\x1b[?1000h\x1b[?1006h", "appcursor": "\x1b[?1h"}
os.write(1, "".join(seq[m] for m in modes.split(",") if m).encode() + b"keylog ready\r\n")
with open(sys.argv[1], "ab", buffering=0) as f:
    while True:
        d = os.read(0, 4096)
        f.write(f"{time.time():.4f} {d.hex()}\n".encode())
        if d == b"\x04": break
