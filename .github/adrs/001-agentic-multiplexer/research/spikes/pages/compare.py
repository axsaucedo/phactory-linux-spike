# Is every word of today's review page on the converted one? python3 compare.py OLD.html NEW.html
import pathlib, sys
from playwright.sync_api import sync_playwright

WORDS = "e => { const c = e.cloneNode(true); c.querySelector('.tick').remove(); return c.textContent.replace(/\\s+/g, ''); }"  # the tick stands elsewhere in the header
with sync_playwright() as p:
    browser = p.firefox.launch(); ctx = browser.new_context(); old, new = ctx.new_page(), ctx.new_page()
    old.goto(pathlib.Path(sys.argv[1]).resolve().as_uri()); new.goto(pathlib.Path(sys.argv[2]).resolve().as_uri())
    new.wait_for_selector("html[data-ready]", state="attached")
    print("mistakes on the new page:", new.evaluate("document.querySelector('#problems')?.textContent || 'none'"))
    ids = [page.locator(".card").evaluate_all("l => l.map(c => c.id)") for page in (old, new)]
    print(len(ids[0]), "cards, same order:", ids[0] == ids[1])
    for i in ids[0]:
        a, b = (page.locator(f'[id="{i}"]').evaluate(WORDS) for page in (old, new))
        if a != b:
            k = next((k for k, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
            print(f"  {i}: old {a[max(0, k - 20):k + 40]!r} new {b[max(0, k - 20):k + 40]!r}")
    old.evaluate("localStorage.setItem('probe', '1')")
    print("another file in Firefox sees the same storage:", new.evaluate("localStorage.getItem('probe')") == "1")
    browser.close()
