# Builds ../experience.html from template.html and the scene files s1.js to s9.js.
# Run: python3 build.py (from any folder).
import pathlib
root = pathlib.Path(__file__).resolve().parent
t = (root / "template.html").read_text()
parts = "".join((root / f"s{i}.js").read_text() for i in range(1, 10) if (root / f"s{i}.js").exists())
out = root.parent / "experience.html"
out.write_text(t.replace("/*SCENES*/", parts))
print("built", out.stat().st_size)
