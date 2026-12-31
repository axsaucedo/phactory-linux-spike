# /// script
# dependencies = ["markdown-it-py==4.0.0"]
# ///
# One Markdown file in, one HTML file out that needs nothing else: uv run --script build.py page.md page.html
import html, pathlib, re, sys
from markdown_it import MarkdownIt

HERE = pathlib.Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / ".git").exists())
SHARED = HERE.parent / "shared"

def code(m):
    """The function named by <code-notes src item>, with its doc comment, cut from the source at build time."""
    lines, name = (ROOT / m[1]).read_text().split("\n"), m[2].split("::")[-1]
    at = [i for i, l in enumerate(lines) if re.match(rf"\s*(pub(\(\w+\))? )?(fn|struct|enum) {name}\b", l)]
    if len(at) != 1: sys.exit(f"{m[1]}: {len(at)} items named {name}")
    a = at[0]; pad = re.match(r"\s*", lines[a])[0]
    b = lines.index(pad + "}", a)
    while lines[a - 1].strip().startswith("///"): a -= 1
    body = [l.removeprefix(pad) for l in lines[a:b + 1]]
    for note in re.findall(r"^- `(.+?)`", m[3], re.M):
        if not any(l.strip().startswith(note) for l in body): sys.exit(f"{m[1]} {m[2]}: no line starts with {note}")
    return f'<code-notes src="{m[1]}" item="{m[2]}">\n\n```rust\n' + "\n".join(body) + f"\n```\n{m[3]}</code-notes>"

src, out = map(pathlib.Path, sys.argv[1:])
text = src.read_text()
ids = re.findall(r'^<review-(?:card|row) id="(.+?)"', text, re.M)
if len(ids) != len(set(ids)): sys.exit("two items share an id")
text = re.sub(r'<code-notes src="(.+?)" item="(.+?)">(.*?)</code-notes>', code, text, flags=re.S)
title = html.escape(re.search(r"^# (.+)", text, re.M)[1])
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>{title}</title>
<style>{(SHARED / "pages.css").read_text()}</style></head>
<body>
{MarkdownIt("commonmark", {"html": True}).render(text)}
<script>{(SHARED / "pages.js").read_text()}</script>
</body></html>
""")
