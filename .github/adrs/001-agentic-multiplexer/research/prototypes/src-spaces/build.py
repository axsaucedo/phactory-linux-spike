# Builds ../spaces-sidebar.html from template.html, page.css and the scripts.
# Run: python3 build.py (from any folder).
import pathlib
root = pathlib.Path(__file__).resolve().parent
js = "\n".join((root / f).read_text() for f in ["cells.js", "world.js", "win.js", "scenes.js", "page.js"])
out = root.parent / "spaces-sidebar.html"
out.write_text((root / "template.html").read_text().replace("/*CSS*/", (root / "page.css").read_text()).replace("/*JS*/", js))
print("built", out, out.stat().st_size, "bytes")
