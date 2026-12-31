# Save-to-usable time for a one-line change, level 1 (restart) against level
# 2 (reload), release and debug builds, and what survives each.
# Usage: python3 measure_l1.py [runs]; one JSON line per result.
import json, os, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from phx import *

SOCK = os.path.expanduser("~/.ph-hr-l1.sock")
D = f"{TMP}/l1"
RUNS = int(sys.argv[1]) if sys.argv[1:2] and sys.argv[1].isdigit() else 10
MAIN = f"{WT}/src/main.rs"
ORIG = open(MAIN).read()


def out(**kw):
    print(json.dumps(kw), flush=True)


def edit(i):
    open(MAIN, "w").write(ORIG + f"// hot reload spike: one-line change {i}\n")


def build(profile):
    t0 = time.time()
    r = subprocess.run(["cargo", "build", "--quiet"] + (["--release"] if profile == "release" else []), cwd=WT)
    assert r.returncode == 0
    return time.time() - t0


def setup(binary):
    stop(SOCK)
    subprocess.run(["rm", "-rf", D])
    start_daemon(SOCK, D, binary=binary)
    req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
    send(SOCK, "p1", "seq 1 500\r")
    req(SOCK, {"op": "newtab", "argv": ["/bin/sh"]})
    send(SOCK, "p2", "cat\r")  # a program running in a shell
    req(SOCK, {"op": "newtab", "argv": [FAKE, "agent", "--session-id", "s-123"]})
    time.sleep(0.8)


def restart(binary):
    stop(SOCK)
    start_daemon(SOCK, D, restore=True, binary=binary)
    wait_up(SOCK, 3)


def reload(binary):
    req(SOCK, {"op": "reload", "text": binary})
    wait_up(SOCK, 3)


def survival(how, binary):
    setup(binary)
    st0 = state(SOCK)
    h0 = history(SOCK, "p1")
    c = Client(SOCK)
    c.pump(1.0)
    how(binary)
    c.pump(0.3)
    alive = c.alive()
    if alive:
        c.type("typed-in-gap\r")
        c.pump(1.0)
    time.sleep(0.5)
    st1 = state(SOCK)
    p0, p1 = panes(st0), panes(st1)
    out(test=f"survival_{how.__name__}",
        pane_pids_kept=[a["pid"] == b["pid"] for a, b in zip(p0, p1)],
        shell_history_same=h0 == history(SOCK, "p1"),
        running_cat_kept=p1[1]["prog"] == "cat",
        agent_argv_after=p1[2]["argv"], agent_prog_after=p1[2]["prog"],
        client_alive=alive, clients=st1["clients"],
        typed_in_gap_arrived="typed-in-gap" in (p1[1]["text"] if st1["focus"] == "p2" else "".join(p["text"] for p in p1)))
    c.close()


if __name__ == "__main__":
    if sys.argv[1:2] == ["survival"]:
        try:
            survival(restart, f"{WT}/target/release/ph")
            survival(reload, f"{WT}/target/release/ph")
        finally:
            stop(SOCK)
        sys.exit()
    try:
        bins = {"release": f"{WT}/target/release/ph", "debug": f"{WT}/target/debug/ph"}
        for profile in ("release", "debug"):
            build(profile)
            res = {"restart": [], "reload": []}
            setup(bins[profile])
            n = 0
            for i in range(RUNS):
                for how in (restart, reload):
                    n += 1
                    edit(n)
                    t0 = time.time()
                    b = build(profile)
                    t1 = time.time()
                    how(bins[profile])
                    t2 = time.time()
                    res[how.__name__].append({"build": round(b, 2), "swap": round(t2 - t1, 3), "total": round(t2 - t0, 2)})
            for k, v in res.items():
                tot = sorted(x["total"] for x in v)
                sw = sorted(x["swap"] for x in v)
                out(test=f"save_to_usable_{profile}_{k}", median_total_s=tot[len(tot) // 2], min_total_s=tot[0], max_total_s=tot[-1], median_swap_s=sw[len(sw) // 2], max_swap_s=sw[-1], runs=v)
        open(MAIN, "w").write(ORIG)
        build("release")
        survival(restart, bins["release"])
        survival(reload, bins["release"])
    finally:
        open(MAIN, "w").write(ORIG)
        stop(SOCK)
