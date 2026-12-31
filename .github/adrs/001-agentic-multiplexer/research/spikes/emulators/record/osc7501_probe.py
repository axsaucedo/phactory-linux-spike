"""Run an agent CLI in a raw pty we own (no tmux), act as a minimal terminal that answers its queries,
and log every OSC 7501 record it writes, with timestamps.

Usage: osc7501_probe.py <claude|codex> <variant> <cwd> <outdir>
Variants set TERM/TERM_PROGRAM/TMUX and whether we answer `OSC 7501 ; ?`.
"""
import os, pty, re, select, sys, time, fcntl, termios, struct, signal

AGENT, VARIANT, CWD, OUT = sys.argv[1:5]
VARIANTS = {
    "xterm-answer": dict(TERM="xterm-256color", answer=True),
    "xterm-silent": dict(TERM="xterm-256color", answer=False),
    "ghostty-silent": dict(TERM="xterm-ghostty", TERM_PROGRAM="ghostty", answer=False),
    "kitty-silent": dict(TERM="xterm-kitty", answer=False),
    "tmux-env-answer": dict(TERM="tmux-256color", TMUX="/tmp/fake,1,0", TERM_PROGRAM="tmux", answer=True),
}
v = VARIANTS[VARIANT]
PROMPT = "Create a file hi.txt containing the word hi. Nothing else."
CMD = {
    "claude": [os.path.expanduser("~/.local/bin/claude"), "--permission-mode", "default"],
    "codex": [os.path.expanduser("~/.local/bin/codex"), "--ask-for-approval", "on-request", "--sandbox", "read-only"],
}[AGENT]

env = {k: val for k, val in os.environ.items() if k not in ("TMUX", "TMUX_PANE", "TERM_PROGRAM", "TERM_PROGRAM_VERSION", "ITERM_SESSION_ID", "LC_TERMINAL")}
env.update({k: val for k, val in v.items() if k != "answer"})
os.makedirs(OUT, exist_ok=True)
pid, fd = pty.fork()
if pid == 0:
    os.chdir(CWD)
    os.execvpe(CMD[0], CMD, env)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))

t0 = time.time()
buf = b""
log = open(os.path.join(OUT, f"{AGENT}-{VARIANT}.log"), "w")
raw = open(os.path.join(OUT, f"{AGENT}-{VARIANT}.bin"), "wb")
seen = 0


def ev(msg):
    log.write(f"{time.time() - t0:7.2f} {msg}\n"); log.flush()


REPLIES = [
    (rb"\x1b\[>0?q", b"\x1bP>|spike-term 0.1\x1b\\"),
    (rb"\x1b\[>0?c", b"\x1b[>1;10;0c"),
    (rb"\x1b\[0?c", b"\x1b[?62;22c"),
    (rb"\x1b\[6n", b"\x1b[1;1R"),
    (rb"\x1b\[\?u", b"\x1b[?0u"),
    (rb"\x1b\[\?(\d+)\$p", None),
    (rb"\x1b\](1[01]);\?(\x07|\x1b\\)", None),
]


def answer(chunk):
    if v["answer"] and re.search(rb"\x1b\]7501;\?(\x07|\x1b\\)", chunk):
        os.write(fd, b"\x1b]7501;?\x1b\\"); ev("answered OSC 7501 query")
    elif re.search(rb"\x1b\]7501;\?", chunk):
        ev("saw OSC 7501 query (not answered)")
    for pat, rep in REPLIES:
        for m in re.finditer(pat, chunk):
            if pat.startswith(rb"\x1b\[\?(\d+)"):
                rep = b"\x1b[?" + m.group(1) + b";2$y"
            elif pat.startswith(rb"\x1b\](1"):
                rep = b"\x1b]" + m.group(1) + b";rgb:0000/0000/0000\x1b\\"
            os.write(fd, rep)


def pump(secs):
    global buf, seen
    end = time.time() + secs
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if not r:
            continue
        try:
            chunk = os.read(fd, 65536)
        except OSError:
            return False
        raw.write(chunk); buf += chunk
        answer(chunk)
        for m in re.finditer(rb"\x1b\]7501;([^\x07\x1b]*)(\x07|\x1b\\)", buf[seen:]):
            ev(f"OSC7501 {m.group(1).decode(errors='replace')}")
            last = seen + m.end()
        if "last" in dir():
            pass
        m2 = buf.rfind(b"\x1b]7501;")
        seen = len(buf) if m2 < 0 or re.search(rb"\x1b\]7501;[^\x07\x1b]*(\x07|\x1b\\)", buf[m2:]) else m2
    return True


def text():
    return re.sub(rb"\x1b\[[0-9;?<>=]*[a-zA-Z]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)", b"", buf[-6000:]).decode(errors="replace")


pump(6)
if re.search(r"trust", text(), re.I):
    ev("trust dialog"); os.write(fd, b"\x1b[B"); time.sleep(0.3); os.write(fd, b"\r"); pump(4)
ev("typing prompt")
os.write(fd, PROMPT.encode()); pump(0.5); os.write(fd, b"\r"); ev("sent prompt")
t = time.time(); approved = 0
while time.time() - t < 90:
    pump(1)
    if os.path.exists(os.path.join(CWD, "hi.txt")) and approved:
        pump(8); break
    if re.search(r"Do you want|Allow|approve|Yes, proceed|1\. Yes", text()[-1500:]) and approved < 3:
        ev("approval prompt visible on screen"); pump(1.5); os.write(fd, b"\r"); approved += 1; ev("approved"); pump(2)
ev("done; sending ctrl-c twice")
os.write(fd, b"\x03"); pump(0.5); os.write(fd, b"\x03"); pump(3)
try:
    os.kill(pid, signal.SIGTERM)
except ProcessLookupError:
    pass
ev(f"queries seen: {sorted(set(m.decode(errors='replace') for m in re.findall(rb'\x1b\[[>?]?[0-9;]*[cnqu]|\x1b\[\?[0-9]+\$p|\x1b\]7501;\?', buf)))}")
