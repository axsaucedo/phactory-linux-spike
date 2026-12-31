"""Input pass-through: a Python pty plays the outer terminal and sends the bytes a modern terminal
(Ghostty-like) sends for each key; a key logger in the pane records what arrives.
Usage: input_test.py attach|compose"""
import os, pty, select, subprocess, sys, time, json
from outer import W, BIN, core
mode = sys.argv[1]
LOG = f"{W}/tmp/run/keylog-{mode}.txt"
open(LOG, "w").close()
KL = os.path.dirname(os.path.abspath(__file__)) + "/keylog.py"
pane = core("new", "--cwd", W + "/tmp", "--size", "100x30", "--", "python3", KL, LOG, "kitty,paste,mouse")["pane"]
other = core("new", "--cwd", W + "/tmp", "--", "/bin/sh")["pane"] if mode == "compose" else None
time.sleep(2.0)
cases = [
    ("shift-enter (kitty)", b"\x1b[13;2u"),
    ("shift-enter (legacy terminal)", b"\r"),
    ("alt-x", b"\x1bx"),
    ("ctrl-a", b"\x01"),
    ("ctrl-c", b"\x03"),
    ("ctrl-alt-f (kitty)", b"\x1b[102;7u"),
    ("arrow up", b"\x1b[A"),
    ("arrow up, app cursor", b"\x1bOA"),
    ("shift-arrow", b"\x1b[1;2A"),
    ("F3 with shift (CSI 1;2R)", b"\x1b[1;2R"),
    ("bracketed paste, 3 lines", b"\x1b[200~line one\nline two\nline three\x1b[201~"),
    ("mouse SGR click", b"\x1b[<0;10;5M\x1b[<0;10;5m"),
    ("focus in", b"\x1b[I"),
    ("utf-8 emoji", "héllo 👋".encode()),
    ("ctrl-\\ twice (literal)", b"\x1c\x1c"),
]
pid, fd = pty.fork()
if pid == 0:
    os.environ.pop("TMUX", None)
    args = [BIN, "attach", str(pane)] if mode == "attach" else [BIN, "compose", str(pane), str(other)]
    os.execv(BIN, args)
import fcntl, termios, struct
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
def drain(t):
    end, buf = time.time() + t, b""
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.05)
        if r:
            try: buf += os.read(fd, 65536)
            except OSError: break
    return buf
seen = drain(1.0)
res = []
for name, b in cases:
    before = open(LOG).read().splitlines()
    os.write(fd, b); drain(0.4)
    after = open(LOG).read().splitlines()
    got = bytes.fromhex("".join(l.split()[1] for l in after[len(before):]))
    expect = b"\x1c" if name.startswith("ctrl-\\") else b
    res.append((name, "same" if got == expect else f"DIFF got {got!r}"))
os.write(fd, b"\x1cd"); drain(0.5)
os.waitpid(pid, 0)
core("kill", pane)
if other: core("kill", other)
# Which mode switches reached the outer terminal (a real terminal would act on these)?
reached = {k: (v in seen) for k, v in {"kitty": b"\x1b[=1;1u", "paste": b"\x1b[?2004h", "mouse": b"\x1b[?1000h"}.items()}
print(json.dumps({"mode": mode, "modes_reached_outer": reached, "cases": res}, indent=1))
