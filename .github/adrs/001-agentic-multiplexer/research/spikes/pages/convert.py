# Today's items.toml in the Markdown of the spike, to see what the move would cost: python3 convert.py > tmp/full.md
import pathlib, re, tomllib

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "Cargo.toml").exists())
D = tomllib.loads((ROOT / "docs/review-src/items.toml").read_text())
TICK = {"try": "I've tried it", "decide": "Decided", "yours": "Done"}

def text(t, pad=""):
    """A text, with its lines that start with $ as a block under it."""
    words = " ".join(l for l in t.split("\n") if not l.startswith("$ "))
    cmd = [pad + l[2:] for l in t.split("\n") if l.startswith("$ ")]
    words = re.sub(r"(?<!\])\]\((?!http)", "](../", words)
    return "\n".join([words, pad + "```sh", *cmd, pad + "```"]) if cmd else words

def listed(name, items, numbered=False):
    if not items: return []
    marks = [f"{k}. " if numbered else "- " for k in range(1, len(items) + 1)]
    return [f"#### {name}", "\n".join(m + text(t, " " * len(m)) for m, t in zip(marks, items))]

def card(i):
    trying = i["section"] == "try"
    out = [f'<review-card id="{i["id"]}">', f"### {i['n']}. {i['title']}", f"> {i['ask']}", text(i["what"])]
    out += listed("How to try it" if trying else "How", i.get("steps"), True)
    out += listed("What to look for" if trying else "Good to know", i.get("look"))
    if "soon" in i: out.append(f"> **About to change.** {i['soon']}")
    if "options" in i:
        out += listed("Your pick", [f"[{o['id']}] {o['text']}" + (" (recommended)" if o.get("rec") else "") for o in i["options"]])
        if "why" in i: out.append(i["why"])
    return out + ["</review-card>"]

def row(a, *body):
    return [f'<review-row id="{a["id"]}" round="{a.get("round", 1)}">', f"### {a['n'] or 'x'}. {a['title']}", *body, "</review-row>"]

out = [f'<review-page name="φactory" key="phactory-review-2" old="phactory-review" round="{D["round"]}">', "# φactory, your review", f"> {D['news']}"]
for s in D["section"]:
    out += [f'<review-section id="{s["id"]}" tick="{TICK[s["id"]]}">', f"## {s['title']}", s["intro"]]
    for i in D["item"]:
        if i["section"] == s["id"]: out += card(i)
    out.append("</review-section>")
out += ['<review-section id="info" closed>', "## For your information"]
for a in D["info"]: out += row({**a, "round": D["round"]}, text(a["line"]))
out += ["</review-section>", '<review-section id="answered" closed>', "## Answered"]
for a in D["answered"]: out += row(a, f"**You:** {text(a['chose'])}", f"**We:** {text(a['did'])} ({a['date']})")
print("\n\n".join(out + ["</review-section>", "</review-page>"]))
