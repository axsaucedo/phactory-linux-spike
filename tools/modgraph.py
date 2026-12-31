#!/usr/bin/env python3
"""Which module of src/ uses which, as the Mermaid graph in adrs/README.md.

  tools/modgraph.py          write the graph into adrs/README.md
  tools/modgraph.py check    fail if the graph there is not what src/ says

A module is a file directly in src/ and whatever is in the folder of the same
name: src/core/ is part of core and src/vt/ffi.rs of vt. A use is a path from
the crate root (`crate::x`, `use crate::{x, y}`, `super::x`), or a plain `x::`
in main.rs, which is the root. Comments and strings do not count.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "adrs/README.md"
BEGIN = "<!-- modgraph: written by `make modgraph`, do not edit by hand -->"
END = "<!-- /modgraph -->"

# Comments, raw strings, strings and char literals. A lifetime ('a) is none of them.
NOT_CODE = re.compile(r"""//[^\n]*|/\*.*?\*/|\bb?r(\#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\[^\n]+?|[^'\\\n])'""", re.S)


def top_names(group):
    """The first name of each item in the inside of a `{...}` group."""
    while "{" in group:
        group = re.sub(r"\{[^{}]*\}", "", group)
    return re.findall(r"(?:^|,)\s*(\w+)", group)


def under(root, code):
    """The names used right under `root::`, one by one or in a `{...}` group."""
    names = re.findall(rf"\b{root}::(\w+)", code)
    for m in re.finditer(rf"\b{root}::\{{", code):
        end, depth = m.end(), 1
        while depth:
            depth += {"{": 1, "}": -1}.get(code[end], 0)
            end += 1
        names += top_names(code[m.end() : end - 1])
    return names


def uses(module, code, modules):
    # At the root but not a module (`crate::fail`): main.rs's own.
    names = [n if n in modules else "main" for n in under("crate", code)]
    # These can also be a path inside the module, so only module names count, and not one that its folder has too: in
    # src/core/dialog.rs, super::tell is src/core/tell.rs.
    names += [n for n in under("super", code) if n in modules and not (ROOT / "src" / module / f"{n}.rs").exists()]
    if module == "main":
        names += [n for n in re.findall(r"(?<![\w:])(\w+)::", code) if n in modules]
    return set(names) - {module}


def graph():
    src = ROOT / "src"
    code = {}
    for f in sorted(src.rglob("*.rs")):
        module = f.relative_to(src).parts[0].removesuffix(".rs")
        code[module] = code.get(module, "") + NOT_CODE.sub(" ", f.read_text()) + "\n"
    out = [BEGIN, "```mermaid", "flowchart TD"]
    for m in sorted(code, key=lambda m: (m != "main", m)):
        to = sorted(uses(m, code[m], code))
        out.append(f"  {m} --> {' & '.join(to)}" if to else f"  {m}")
    return "\n".join(out + ["```", END])


page = PAGE.read_text()
at, end = page.index(BEGIN), page.index(END) + len(END)
new = page[:at] + graph() + page[end:]
if sys.argv[1:] != ["check"]:
    PAGE.write_text(new)
elif new != page:
    old, now = page[at:end].splitlines(), graph().splitlines()
    print("The module graph in adrs/README.md is not what src/ says:", file=sys.stderr)
    for l in old:
        if l not in now:
            print(f"  adrs/README.md: {l.strip()}", file=sys.stderr)
    for l in now:
        if l not in old:
            print(f"  src/:           {l.strip()}", file=sys.stderr)
    sys.exit("Run `make modgraph` to write it again, and say in the commit why the call structure changed.")
