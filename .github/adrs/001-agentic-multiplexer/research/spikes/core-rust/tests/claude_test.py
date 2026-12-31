"""Claude Code in a pane: prompt with tool calls and permission prompts; detach while it works,
reattach while blocked; record list-panes status at each step. Pane id is argv[1]."""
from outer import *
p = int(sys.argv[1])
def st():
    i = [x for x in core("list")["panes"] if x["pane"] == p][0]
    return f'{i["state"]} kind={i["kind"]} msg={i["msg"][:60]!r} children={i["children"]}'
def wait_for(state, t=60):
    end = time.time() + t
    while time.time() < end:
        s = st()
        if s.startswith(state): return s
        time.sleep(0.2)
    return "TIMEOUT " + st()
log = []
keys("-l", "Write a file notes.txt with the numbers 1 to 30, one per line. Then run the shell command: sleep 6 && wc -l notes.txt")
keys("Enter")
log.append(("sent prompt", wait_for("working", 20)))
keys("C-\\", "d"); time.sleep(0.5)
log.append(("detached while working", st()))
log.append(("blocked while detached", wait_for("blocked", 90)))
outer_start([BIN, "attach", str(p)]); time.sleep(1.5)
log.append(("reattached while blocked", st()))
log.append(("screen compare", compare(p)))
keys("Enter")  # first option = yes
log.append(("approved first", wait_for("working", 20)))
s = wait_for("blocked", 60)
log.append(("second", s))
if s.startswith("blocked"):
    keys("Enter"); log.append(("approved second", wait_for("working", 20)))
log.append(("final", wait_for("done", 120)))
time.sleep(1)
log.append(("final screen compare", compare(p)))
for a, b in log: print(a, "->", b)
