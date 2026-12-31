# Builds ../sidebar-value.html from the files here plus the grid, the made-up
# agents and the window code of the earlier page (../src-spaces), unchanged.
# Run: python3 build.py (from any folder).
import pathlib
root = pathlib.Path(__file__).resolve().parent
old = root.parent / "src-spaces"
js = "\n".join(f.read_text() for f in [old / "cells.js", old / "world.js", old / "win.js", root / "data.js", root / "desk.js", root / "text.js", root / "page.js"])
css = (old / "page.css").read_text() + (root / "page.css").read_text()
out = root.parent / "sidebar-value.html"
out.write_text((root / "template.html").read_text().replace("/*CSS*/", css).replace("/*JS*/", js))
print("built", out, out.stat().st_size, "bytes")
