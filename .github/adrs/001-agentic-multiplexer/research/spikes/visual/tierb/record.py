"""Record the tier B mock headless with Python Playwright: a video plus stills at the key moments."""
import pathlib, sys, time
from playwright.sync_api import sync_playwright
here = pathlib.Path(__file__).resolve().parent
out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
shots = {"rest": 1.2, "focus-smear": 1.58, "split": 3.62, "zoom": 5.12, "close": 8.1, "blocked": 9.6, "finder": 11.5, "promoted": 12.9, "resume-fly": 15.05, "resumed": 16.5}
with sync_playwright() as p:
    b = p.chromium.launch()
    ctx = b.new_context(viewport={"width": 1280, "height": 760}, device_scale_factor=1, record_video_dir=str(out), record_video_size={"width": 1280, "height": 760})
    pg = ctx.new_page(); t0 = time.monotonic()
    pg.goto((here / "index.html").as_uri())
    for name, at in shots.items():
        time.sleep(max(0, at - (time.monotonic() - t0)))
        pg.screenshot(path=str(out / f"b-{name}.png"))
    time.sleep(max(0, 18 - (time.monotonic() - t0)))
    ctx.close(); b.close()
