"""Composing client: tab bar + two panes; compare each half of the outer screen with the daemon's pane."""
from outer import *
a = int(sys.argv[1])
b = core("new", "--cwd", W + "/tmp", "--", "/bin/zsh", "-f")["pane"]
time.sleep(0.5)
core("send", b, "printf '\\033[1;31mred\\033[0m wide: 日本語 emoji: 👋 done\\n'; ls -la ~ | head -5\\r")
time.sleep(0.5)
outer_start([BIN, "compose", str(a), str(b)], cols=161, rows=41)
time.sleep(2)
def halves():
    rows, cur = outer_screen()
    da, db = core("dump", a), core("dump", b)
    w = da["cols"]
    left = [r[:w].rstrip() for r in rows[1:]]
    right = [r[w + 1:].rstrip() for r in rows[1:]]
    diff = lambda d, h: [i for i, (x, y) in enumerate(zip(d["rows"], h)) if x != y]
    return {"tabbar": rows[0][:80], "pane_size": [w, len(da["rows"])], "left_rows_differ": diff(da, left),
            "right_rows_differ": diff(db, right), "cursor_outer": cur, "cursor_a": da["cursor"], "cursor_b": db["cursor"]}
r1 = halves()
keys("C-\\", "o"); time.sleep(0.3)
keys("-l", "echo typed-into-right"); keys("Enter"); time.sleep(0.8)
r2 = halves()
keys("C-\\", "d"); time.sleep(0.5)
core("kill", b)
print(json.dumps({"start": r1, "after_focus_switch_and_typing": r2}, indent=1, ensure_ascii=False))
