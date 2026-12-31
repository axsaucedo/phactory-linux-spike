#!/usr/bin/env python3
"""Run a program in a raw pty we own (no tmux), drive it with a scenario, and log every
OSC sequence and terminal query it writes, answering the queries a terminal must answer.

Usage: ptyrec.py <log.jsonl> <raw.bin> <scenario.json> <answer7501:yes|no> -- <command...>
Env for the child comes from our env (set TERM / TERM_PROGRAM / unset TMUX before calling).
Scenario: [["mark","S1"], ["wait",3], ["type","hello"], ["key","\r"], ...]; marks go into the log.
"""
import base64
import fcntl
import json
import os
import pty
import re
import select
import struct
import sys
import termios
import threading
import time

LOG, RAW, SCEN, ANSWER = sys.argv[1:5]
CMD = sys.argv[sys.argv.index("--") + 1:]
ROWS, COLS = 45, 160


def log(d):
    d = {"ts": round(time.time(), 3), **d}
    with open(LOG, "a") as f:
        f.write(json.dumps(d) + "\n")


def decode7501(payload):
    """payload after '7501;' -> dict, base64 fields decoded."""
    out = {}
    for pair in payload.split(":"):
        k, _, v = pair.partition("=")
        if k in ("title", "msg"):
            try:
                v = base64.b64decode(v).decode("utf-8", "replace")[:120]
            except Exception:
                pass
        out[k] = v
    return out


pid, fd = pty.fork()
if pid == 0:
    os.execvp(CMD[0], CMD)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
log({"src": "mark", "value": "pty-start", "cmd": " ".join(CMD)[:120], "TERM": os.environ.get("TERM"),
     "TERM_PROGRAM": os.environ.get("TERM_PROGRAM"), "answer7501": ANSWER})

OSC = re.compile(rb"\x1b\](\d+);?(.*?)(?:\x07|\x1b\\)", re.S)
QUERIES = [  # (regex, name, reply)
    (re.compile(rb"\x1b\[0?c"), "DA1", b"\x1b[?62;22c"),
    (re.compile(rb"\x1b\[>0?c"), "DA2", b"\x1b[>1;10;0c"),
    (re.compile(rb"\x1b\[6n"), "DSR-cursor", b"\x1b[1;1R"),
    (re.compile(rb"\x1b\[5n"), "DSR-status", b"\x1b[0n"),
    (re.compile(rb"\x1b\[>0?q"), "XTVERSION", b"\x1bP>|spike-pty 0.1\x1b\\"),
    (re.compile(rb"\x1b\[\?u"), "kitty-kbd-query", None),
    (re.compile(rb"\x1b\[\?(\d+)\$p"), "DECRQM", None),
    (re.compile(rb"\x1b\[14t"), "window-px", b"\x1b[4;900;1400t"),
    (re.compile(rb"\x1b\[16t"), "cell-px", b"\x1b[6;20;9t"),
]
buf = b""
seen_q = {}


def handle(data):
    global buf
    buf = (buf + data)[-20000:]
    for m in OSC.finditer(buf):
        num, payload = m.group(1).decode(), m.group(2).decode("utf-8", "replace")
        if num == "7501":
            if payload.startswith("?"):
                log({"src": "osc7501-probe", "value": payload})
                if ANSWER == "yes":
                    os.write(fd, b"\x1b]7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth\x1b\\")
            else:
                log({"src": "osc7501", "value": decode7501(payload), "raw": payload[:200]})
        elif num in ("10", "11", "12") and payload.startswith("?"):
            log({"src": "query", "value": f"OSC{num}?"})
            os.write(fd, f"\x1b]{num};rgb:ffff/ffff/ffff\x1b\\".encode())
        elif num in ("0", "1", "2"):
            log({"src": "osc-title", "key": num, "value": payload[:100]})
        else:
            log({"src": "osc", "key": num, "value": payload[:200]})
    for rx, name, reply in QUERIES:
        for m in rx.finditer(buf):
            log({"src": "query", "value": name, "arg": m.group(1).decode() if m.groups() else None})
            if name == "DECRQM":
                os.write(fd, b"\x1b[?" + m.group(1) + b";0$y")
            elif name == "kitty-kbd-query":
                pass  # not supported: no reply, DA1 answers after it
            elif reply:
                os.write(fd, reply)
    # drop everything up to the last complete sequence we handled so nothing is counted twice
    last = max([m.end() for m in OSC.finditer(buf)] + [m.end() for rx, _, _ in QUERIES for m in rx.finditer(buf)] + [0])
    buf = buf[last:]


def drive():
    for step in json.load(open(SCEN)):
        kind, arg = step
        if kind == "mark":
            log({"src": "mark", "value": arg})
        elif kind == "wait":
            time.sleep(arg)
        elif kind == "type":
            os.write(fd, arg.encode())
            time.sleep(0.3)
        elif kind == "key":
            os.write(fd, arg.encode().decode("unicode_escape").encode())
    log({"src": "mark", "value": "scenario-end"})


threading.Thread(target=drive, daemon=True).start()
with open(RAW, "ab") as raw:
    while True:
        try:
            r, _, _ = select.select([fd], [], [], 0.5)
            if r:
                data = os.read(fd, 65536)
                if not data:
                    break
                raw.write(data)
                handle(data)
        except OSError:
            break
log({"src": "mark", "value": "pty-exit"})
