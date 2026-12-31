# Drives the components in Firefox, once per way of building the page: python3 test.py [python nobuild astro]
# It starts on the page of today, answers there, puts the new page in its place and then changes the content.
import json, os, pathlib, re, shutil, subprocess, sys, tempfile, time
from playwright.sync_api import sync_playwright

HERE = pathlib.Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "Cargo.toml").exists())
(HERE / "tmp").mkdir(exist_ok=True)
CARD = r'<(review-card|Card) id="%s".*?</\1>\n'
passed = 0

def check(what, got, want=True):
    global passed
    if got != want: sys.exit(f"  FAILED {what}\n    got  {got!r}\n    want {want!r}")
    passed += 1

# ---- three ways from content to a page at T/docs/<name>.html ----

def source(way, name):
    return {"python": HERE / f"python/{name}.md", "nobuild": HERE / f"nobuild/{name}.html", "astro": HERE / f"astro/src/pages/{name}.mdx"}[way].read_text()

def build(way, text, name="review", fails=False):
    out = T / "docs" / f"{name}.html"
    if way == "nobuild":
        for f in ("marked.umd.js", "markdown.js"): shutil.copy(HERE / "nobuild" / f, T / "docs")
        shutil.copytree(HERE / "shared", T / "shared", dirs_exist_ok=True); out.write_text(text); return True
    if way == "python":
        (T / "in.md").write_text(text)
        r = subprocess.run(["uv", "run", "-q", "--script", HERE / "python/build.py", T / "in.md", out], capture_output=True, text=True)
    else:
        page = HERE / "astro/src/pages/under-test.mdx"; page.write_text(text)
        r = subprocess.run(["npm", "run", "-s", "build"], cwd=HERE / "astro", capture_output=True, text=True, env={**os.environ, "ASTRO_TELEMETRY_DISABLED": "1"})
        if r.returncode == 0: shutil.copy(HERE / "astro/dist/under-test.html", out)
    if not fails and r.returncode: sys.exit(r.stdout + r.stderr)
    return r.returncode == 0

def old_page():
    """The page of today, from today's generator and items, in a folder of its own."""
    src = T / "docs/review-src"; shutil.copytree(ROOT / "docs/review-src", src)
    subprocess.run([sys.executable, src / "build.py"], check=True, capture_output=True)

# ---- the walk ----

def run(way, firefox):
    global T
    T = pathlib.Path(tempfile.mkdtemp(prefix=f"{way}-", dir=HERE / "tmp")); (T / "docs").mkdir()
    old_page()
    url = (T / "docs/review.html").as_uri()
    ctx = firefox.new_context(); page = ctx.new_page(); errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    card = lambda i: page.locator(f'[id="{i}"]')
    note = lambda i: card(i).locator(".say textarea")
    ticked = lambda i: card(i).locator(".done").is_checked()
    state = lambda: json.loads(page.evaluate("localStorage.getItem('phactory-review-2')"))
    earlier = lambda i: card(i).locator(".earlier p").all_inner_texts()
    def load():
        page.goto(url); page.wait_for_selector("html[data-ready]", state="attached"); check("no mistakes in the content", page.evaluate("document.documentElement.dataset.ready"), "0")
    def review():
        page.click("#copyall"); t = page.locator("dialog textarea").input_value(); page.click("dialog form button"); return t

    # 1. He answers on the page of today. The round 1 answers are the ones its own first version left.
    page.goto(url)
    page.evaluate("""localStorage.setItem('phactory-review', JSON.stringify({ 'try-sidebar': { note: 'from round 1', n: '7', title: 'The sidebar', section: 'try' }, 'settle-quick': { note: 'one line please', n: 'T', title: 'The quick prompt' } }))""")
    page.reload()
    card("try-overview").locator(".done").check()
    card("try-sidebar").locator("[value=sidebar]").check(); note("try-sidebar").fill("typed on the old page")
    note("dec-banners").fill("no tick, only words")
    card("do-upstream").locator(".wrong").click(); note("do-upstream").fill("two\nlines")
    note("dec-hook").fill("on a card the new page does not have")
    was = {i: card(i).get_attribute("data-hash") for i in ("try-overview", "try-sidebar", "dec-banners", "do-upstream")}
    before = state()

    # 2. The new page takes its place. was= is written once, by the move.
    text = source(way, "review"); build(way, text); load()
    for i, h in was.items(): text = re.sub(rf'(<(?:review-card|Card) id="{i}")', rf'\1 was="{h}:{card(i).get_attribute("data-hash")}"', text)
    hashes = {i: card(i).get_attribute("data-hash") for i in was}
    page.evaluate("s => localStorage.setItem('phactory-review-2', s)", json.dumps(before))
    build(way, text); load()
    check("ticks carried over", [ticked(i) for i in was], [True, True, False, True])
    check("nothing marked as changed", page.locator(".is-changed").count(), 0)
    check("pick carried over", card("try-sidebar").locator("[value=sidebar]").is_checked())
    check("comments carried over", [note(i).input_value() for i in was], ["", "typed on the old page", "no tick, only words", "two\nlines"])
    check("not right carried over", card("do-upstream").get_attribute("class"), "card is-done is-wrong")
    check("earlier answer, read-only", earlier("try-sidebar"), ["from round 1"])
    check("earlier answer on an answered row", card("settle-quick").locator(".earlier p").text_content(), "one line please")
    check("progress", page.locator("#count").inner_text(), "3 of 4 done1 not right")
    r = review()
    for part in ("[x] 7. The sidebar (try-sidebar)\n    pick: Only the sidebar, C-a g\n    earlier, round 1: from round 1\n    new comment: typed on the old page",
                 "[ ] B. Do the banners", "NOT RIGHT", "NOT OPEN ANY MORE, BUT YOU WROTE THIS", "NO LONGER ON THE PAGE", "on a card the new page does not have"):
        check(f"the copy has {part[:30]!r}", part in r)

    # 3. Reorder, add, reword a quote: nothing moves.
    a, b = (re.search(CARD % i, text, re.S)[0] for i in ("try-overview", "try-sidebar"))
    more = a.replace("try-overview", "try-new").replace("The overview", "A new card").replace('n="6"', 'n="40"').replace("### 6.", "### 40.")
    more = re.sub(r' was=".*?"', "", more)
    text = text.replace(a, "\0").replace(b, a).replace("\0", more + "\n" + b).replace("Try it and say if it works.", "Another line about what we need.")
    build(way, text); load()
    check("order", page.locator("review-card").evaluate_all("l => l.map(c => c.id)"), ["try-new", "try-sidebar", "try-overview", "dec-banners", "do-upstream"])
    check("ticks after reorder and add", [ticked(i) for i in ("try-new", *was)], [False, True, True, False, True])
    check("comment after reorder", note("try-sidebar").input_value(), "typed on the old page")

    # 4. Reword one, delete one.
    gone = re.search(CARD % "do-upstream", text, re.S)[0]
    text = text.replace(gone, "").replace("Keep both", "Keep the two of them")
    build(way, text); load()
    check("only the reworded one lost its tick", [ticked("try-overview"), ticked("try-sidebar")], [True, False])
    check("and says so", page.locator(".is-changed").evaluate_all("l => l.map(c => c.id)"), ["try-sidebar"])
    check("its pick and comment stay", [card("try-sidebar").locator("[value=sidebar]").is_checked(), note("try-sidebar").input_value()], [True, "typed on the old page"])
    check("the deleted one is still in the copy", "Y5. Three contributions" in review().split("NO LONGER ON THE PAGE")[1])

    # 5. The next round: what he wrote is read-only, with an empty box under it. Twice, and in two tabs.
    text = text.replace('round="2">\n\n# ', 'round="3">\n\n# '); build(way, text); load(); load()
    check("both rounds, once each", earlier("try-sidebar"), ["from round 1", "typed on the old page"])
    check("an empty box", note("try-sidebar").input_value(), "")
    note("try-sidebar").fill("new in round 3")
    tab = ctx.new_page(); tab.goto(url); tab.locator("#dec-banners [value=week]").check(); note("try-sidebar").fill("new in round 3, longer")
    check("two tabs keep both answers", [state()["dec-banners"]["pick"], state()["try-sidebar"]["note"]], ["week", "new in round 3, longer"]); tab.close()

    # 6. The filters, and next.
    page.click("[data-f=todo]"); check("not done", page.locator("review-card:visible").count(), 2)
    page.click("[data-f=all]"); page.evaluate("scrollTo(0, 0)"); page.keyboard.press("n"); check("n goes to the first open card", page.evaluate("document.activeElement.id"), "try-new")
    page.screenshot(path=HERE / "tmp" / f"{way}-review.png", full_page=True)

    # 7. A mistake is never silent: the build stops, or the page says it at the top.
    if build(way, text.replace('id="try-new"', 'id="try-sidebar"', 1), fails=True):
        page.goto(url); check("two same ids", "two items have the id try-sidebar" in page.locator("#problems").inner_text())
    if way != "astro":
        slips = [("a tag that is none", text.replace("Pick one.", "Type ph <name> here."), "<name> is no tag of ours"),
                 ("a card not closed", text.replace("</review-card>", "", 1), "the one before it is not closed"),
                 ("no empty line after the tag", text.replace('<review-card id="try-new">\n', '<review-card id="try-new">'), "try-new: it needs a line like"),
                 ("a pick without an id", text.replace("- [popup]", "-"), "a pick needs an id")]
        for name, bad, says in slips:
            build(way, bad); page.goto(url); check(name, says in page.locator("#problems").inner_text())
    walk = source(way, "walkthrough"); bad = walk.replace("`let tmp = format!(`", "`let gone = 1`")
    if build(way, bad, "walkthrough", fails=True):
        page.goto(url.replace("review", "walkthrough")); check("a note without a line", "no line for the note" in page.locator("#problems").inner_text())

    # 8. The walkthrough: hover, pin, Escape, keyboard.
    build(way, walk, "walkthrough"); url = url.replace("review", "walkthrough"); load()
    check("five notes", page.locator(".noted").count(), 5)
    page.locator(".noted").nth(2).hover(); check("the note shows", "a crash never leaves half a file" in page.locator("#hover").inner_text())
    page.mouse.move(2, 2); page.wait_for_timeout(350); check("and goes", page.locator("#hover").is_visible(), False)
    page.locator(".noted").nth(1).click(); page.mouse.move(2, 2); page.wait_for_timeout(350); check("a click keeps it", page.locator("#hover").is_visible())
    page.screenshot(path=HERE / "tmp" / f"{way}-walkthrough.png")
    page.keyboard.press("Escape"); check("Escape closes it", page.locator("#hover").is_visible(), False)
    check("no script errors", errors, []); ctx.close()
    return hashes

with sync_playwright() as p:
    firefox = p.firefox.launch(); seen = {}
    for way in sys.argv[1:] or ["python", "nobuild", "astro"]:
        passed, t = 0, time.time(); seen[way] = run(way, firefox); print(f"{way}: {passed} checks passed in {time.time() - t:.1f} s")
    firefox.close()
if len({json.dumps(h) for h in seen.values()}) > 1: print("the ways give different hashes:", json.dumps(seen, indent=1))
elif len(seen) > 1: print("all ways give the same hash for the same card, so his ticks survive a move between them")
