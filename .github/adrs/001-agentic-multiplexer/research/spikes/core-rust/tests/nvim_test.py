"""Neovim: open, split, scroll, detach, reattach; compare the outer screen with the daemon's."""
from outer import *
W2 = W + "/tmp/clones/libghostty-rs/crates/libghostty-vt/src/terminal.rs"
p = core("new", "--cwd", W + "/tmp", "--size", "120x40", "--", "nvim", "--clean", W2)["pane"]
time.sleep(1.5)
res = {}
outer_start([BIN, "attach", str(p)])
time.sleep(1.0)
res["attach"] = compare(p)
keys(":vsplit", "Enter"); time.sleep(0.4)
for _ in range(30): keys("C-e")
keys("C-w", "l"); time.sleep(0.2)
keys("120G"); time.sleep(0.2)
keys(":split", "Enter"); time.sleep(0.4)
keys("Gzz"); time.sleep(0.6)
res["after_split_scroll"] = compare(p)
keys("C-\\", "d"); time.sleep(0.6)
res["detached_outer_alive"] = tmux("list-panes", "-t", "t", "-F", "#{pane_dead} #{pane_current_command}", check=False).strip()
# While detached, change the screen.
core("send", p, ":help windows\\r"); time.sleep(0.8)
outer_start([BIN, "attach", str(p)])
time.sleep(1.0)
res["reattach"] = compare(p)
# Reattach at a different size: the pane is resized to the new outer terminal.
keys("C-\\", "d"); time.sleep(0.5)
outer_start([BIN, "attach", str(p)], cols=90, rows=30)
time.sleep(1.2)
res["reattach_90x30"] = compare(p)
print(json.dumps(res, indent=1))
print("PANE", p)
