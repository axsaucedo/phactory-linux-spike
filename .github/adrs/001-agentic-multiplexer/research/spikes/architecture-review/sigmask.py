# Which signals a pane's program starts with blocked, and whether Ctrl-C
# stops a program run from a shell in a pane.
#   python3 sigmask.py PH
import json, os, shutil, subprocess, sys, tempfile, time
from phsock import do

ph = os.path.abspath(sys.argv[1])
tmp = os.path.abspath(tempfile.mkdtemp(dir=os.environ.get("AR_TMP", ".")))
sock = os.path.expanduser(f"~/.ph-ar-{os.getpid()}.sock")
d = subprocess.Popen([ph, "daemon", sock, f"{tmp}/state.json"], cwd=tmp, stderr=subprocess.DEVNULL)
while not os.path.exists(sock):
    time.sleep(0.01)
time.sleep(0.1)
do(sock, "ui-size", cols=120, rows=30)
code = "import signal,time;print('BLOCKED',sorted(s.name for s in signal.pthread_sigmask(signal.SIG_BLOCK,[])),flush=True);time.sleep(60)"
do(sock, "newtab", name="m", argv=[sys.executable, "-c", code])
shells = {"bash": ["/bin/bash", "--norc", "-i"], "zsh": ["/bin/zsh", "-f", "-i"], "sh": ["/bin/sh", "-i"]}
for n, a in shells.items():
    do(sock, "newtab", name=n, argv=a)
time.sleep(1.5)
print("at start:", do(sock, "read", pane="m")["text"].strip())
do(sock, "send", pane="m", data=b"\x03")
for n in shells:
    do(sock, "send", pane=n, data=(sys.executable + ' -c "' + code + '"\r').encode())
time.sleep(1.5)
for n in shells:
    print(n, "child:", [l for l in do(sock, "read", pane=n)["text"].splitlines() if l.startswith("BLOCKED")])
    do(sock, "send", pane=n, data=b"\x03")
time.sleep(1)
panes = {p["name"]: p for t in json.loads(do(sock, "state")["text"])["tabs"] for p in t["panes"]}
print("after Ctrl-C, in front:", {n: panes[n]["prog"] if n in panes else "gone" for n in ["m", *shells]}, "m exit:", panes.get("m", {}).get("exit"))
do(sock, "newtab", name="bg", argv=["/bin/sh", "-c", "sleep 987 & sleep 987 & cat"])
time.sleep(0.5)
do(sock, "kill-server")
d.wait(5)
time.sleep(1.5)
left = subprocess.run(["pgrep", "-f", "^sleep 987$"], capture_output=True, text=True).stdout.split()
print("background programs left 1.5 s after kill-server:", len(left))
for p in left:
    os.kill(int(p), 9)
subprocess.run(["pkill", "-9", "-f", "import signal,time;print"])  # the ones Ctrl-C could not stop
shutil.rmtree(tmp, ignore_errors=True)
