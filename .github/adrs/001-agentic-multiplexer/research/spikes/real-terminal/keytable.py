#!/usr/bin/env python3
"""keytable.py <log>...: turn probe logs from keys.sh into a table (one column per log)."""
import sys
KEYS = "ret shift+ret ctrl+ret opt+ret tab shift+tab bs opt+bs ctrl+a ctrl+shift+a opt+b opt+f ctrl+opt+b esc up shift+up ctrl+left opt+left cmd+left cmd+right f1 f3 shift+f3 f12 ctrl+i ctrl+m ctrl+shift+ret space shift+space ctrl+space".split()
def parse(path):
    raw = b"".join(bytes.fromhex(l.strip()) for l in open(path) if l.strip())
    # marker is '#' legacy or kitty-encoded '#' (plain '#' under flag 1)
    parts = raw.split(b"#")
    if parts and parts[0] == b"": parts = parts[1:]
    return parts
cols = [parse(p) for p in sys.argv[1:]]
print("| key | " + " | ".join(p.split("/")[-1].replace(".log", "") for p in sys.argv[1:]) + " |")
print("|---|" + "---|" * len(cols))
for i, k in enumerate(KEYS):
    row = []
    for c in cols:
        v = c[i] if i < len(c) else None
        row.append("(none)" if v == b"" else "?" if v is None else "`" + repr(v)[2:-1].replace("\\x1b", "ESC ").replace("|", "\\|") + "`")
    print("| %s | %s |" % (k, " | ".join(row)))
