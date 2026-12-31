# After a new build crashes while taking over: are the programs gone, and
# does the next start (level 1) bring the layout back?
import os, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from phx import *
SOCK = os.path.expanduser("~/.ph-hr-c.sock")
D = f"{TMP}/crash"
try:
    stop(SOCK); subprocess.run(["rm", "-rf", D])
    start_daemon(SOCK, D)
    req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
    req(SOCK, {"op": "newtab", "argv": [FAKE, "agent", "--session-id", "s-9"]})
    send(SOCK, "p1", "sleep 1000\r")
    time.sleep(0.5)
    pids = [p["pid"] for p in panes(state(SOCK))]
    req(SOCK, {"op": "reload", "text": f"{WT}/tmp/variants/crash-at-start/ph"})
    time.sleep(1.5)
    left = subprocess.run(["pgrep", "-f", "sleep 1000|phfake agent --session-id s-9"], capture_output=True, text=True).stdout.split()
    print({"daemon_after_crash": bool(daemon_pid(SOCK)), "pane_pids_alive": [subprocess.run(["kill", "-0", str(p)], capture_output=True).returncode == 0 for p in pids], "left_processes": left})
    if os.path.exists(SOCK):
        os.remove(SOCK)
    start_daemon(SOCK, D, restore=True)
    wait_up(SOCK, 2)
    print({"restarted_layout": [(p["name"], p["prog"], p["argv"][-1]) for p in panes(state(SOCK))]})
finally:
    stop(SOCK)
