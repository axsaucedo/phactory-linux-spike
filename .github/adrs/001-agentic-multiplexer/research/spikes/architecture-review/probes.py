# Four things the review claims, tried on the real binary.
#   python3 probes.py PH PHFAKE
import json, os, shutil, subprocess, sys, tempfile, time
from phsock import Ui, do

ph, fake = map(os.path.abspath, sys.argv[1:3])
tmp = tempfile.mkdtemp(dir=os.environ.get("AR_TMP", "."))
tmp = os.path.abspath(tmp)
sock = os.path.expanduser(f"~/.ph-ar-{os.getpid()}.sock")
env = {**os.environ, "PH_DEFAULT_CMD": f"{fake} sh"}


def start(*extra):
    d = subprocess.Popen([ph, "daemon", sock, f"{tmp}/state.json", f"{tmp}/log", *extra], env=env, cwd=tmp, stderr=open(f"{tmp}/err", "a"))
    while True:
        try:
            do(sock, "version"); return d
        except OSError:
            time.sleep(0.01)


def snap():
    return json.loads(do(sock, "state")["text"])


def end(d):
    if d.poll() is None:
        d.terminate()
    d.wait(5)
    if os.path.exists(sock):
        os.remove(sock)


# 1. A wheel notch over a pane squeezed to nothing by a small window.
d = start()
ui = Ui(sock, 80, 24)
do(sock, "kill", pane="p1")
do(sock, "newtab", name="A", argv=[fake, "mouse"])
ui = Ui(sock, 80, 24)
do(sock, "split", pane="A", name="B", data=b"v", argv=[fake, "mouse"])
do(sock, "ui-size", cols=80, rows=5)
time.sleep(0.5)
print("1. boxes at 80x5:", [(p["name"], p["w"], p["h"]) for p in snap()["tabs"][0]["panes"]])
ui.type(b"\x1b[<64;10;2M")
time.sleep(0.7)
print("   daemon after one wheel notch:", "alive" if d.poll() is None else f"DEAD, exit {d.poll()}")
print("   " + " / ".join(open(f"{tmp}/err").read().strip().splitlines()[-3:]))
end(d)

# 2. A state file this build cannot read.
open(f"{tmp}/state.json", "w").write('{"tabs":[],"cur":0,"next_id":1,"panes":{"1":{"name":"zebra","argv":["x"]}}}')
d = start("restore")
before = open(f"{tmp}/state.json").read()
do(sock, "newtab", name="N")
after = open(f"{tmp}/state.json").read()
print("2. unreadable layout after the first change: old content", "kept" if "zebra" in after else "OVERWRITTEN", "| files:", sorted(f for f in os.listdir(tmp) if "state" in f))
end(d)
os.remove(f"{tmp}/state.json")

# 3. Does the label follow a program that prints nothing?
def drawn(ui_bytes):
    r = subprocess.run([ph, "screen-text", "80", "24"], input=ui_bytes, capture_output=True)
    return json.loads(r.stdout)["rows"][1]


d = start()
do(sock, "ui-size", cols=80, rows=24)
do(sock, "newtab", name="S", argv=["/bin/sh", "-i"])
ui = Ui(sock, 80, 24)
got = bytearray()
import threading
def keep():
    seen = 0
    while True:
        with ui.new:
            ui.new.wait_for(lambda: ui.frames > seen)
            seen = ui.frames; got.extend(ui.last)
threading.Thread(target=keep, daemon=True).start()
time.sleep(1.5)
ui.type(b"sleep 30\r")
time.sleep(3)
print("3. 3 s after `sleep 30`: snapshot says", snap()["tabs"][0]["panes"][0]["prog"], "| drawn label:", drawn(bytes(got))[:40])
end(d)
if os.path.exists(f"{tmp}/state.json"):
    os.remove(f"{tmp}/state.json")

# 4. How long a program takes to print 200,000 lines, watched and unwatched.
d = start()
do(sock, "ui-size", cols=240, rows=60)
do(sock, "newtab", name="F", argv=[fake, "sh"])
def flood():
    time.sleep(0.5); t = time.time()
    do(sock, "send", pane="F", data=b"flood 200000\r")
    r = do(sock, "wait", pane="F", text="END", timeout_ms=60000)
    do(sock, "send", pane="F", data=b"echo " + b"z\r" * 1)
    for _ in range(70):
        do(sock, "send", pane="F", data=b"\r")
    return time.time() - t
a = flood(); a = min(a, flood())
ui = Ui(sock, 240, 60)
f0, b0 = ui.frames, ui.bytes
b = flood()
print(f"4. 200,000 lines: {a:.2f} s with no client, {b:.2f} s with one attached ({ui.frames-f0} frames, {(ui.bytes-b0)/1e6:.0f} MB sent)")
end(d)
shutil.rmtree(tmp, ignore_errors=True)
