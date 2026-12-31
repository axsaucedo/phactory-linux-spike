# /// script
# dependencies = ["playwright==1.65.2"]
# ///
# render.py FILE.md OUTDIR WIDTH_PX(css) STRIP_PX(css): Markdown to HTML with pandoc, then PNG strips at 2x.
import subprocess, sys, time, json, pathlib, os
from playwright.sync_api import sync_playwright
t0=time.time(); src,out,w,h=sys.argv[1],pathlib.Path(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4]); out.mkdir(exist_ok=True,parents=True)
here=pathlib.Path(__file__).parent
if src.endswith('.html'): url='file://'+os.path.abspath(src)
else:
    body=subprocess.run(['pandoc','-f','gfm','-t','html',src],capture_output=True,text=True,check=True).stdout
    p=out/'page.html'; p.write_text('<!doctype html><meta charset=utf-8><style>'+(here/'style.css').read_text()+'</style>'+body); url='file://'+str(p.resolve())
t1=time.time()
with sync_playwright() as pw:
    b=pw.firefox.launch(); c=b.new_context(viewport={'width':w,'height':h},device_scale_factor=2,java_script_enabled=src.endswith('.html')); pg=c.new_page(); pg.goto(url); t2=time.time()
    H=pg.evaluate('document.documentElement.scrollHeight') if src.endswith('.html') else int(pg.locator('html').bounding_box()['height'])
    n=0; first=None
    for y in range(0,H,h):
        pg.screenshot(path=str(out/f'{n:03}.png'),clip={'x':0,'y':y,'width':w,'height':h},full_page=True); n+=1
        first=first or time.time()
    b.close()
(out/'info.json').write_text(json.dumps({'strips':n,'height':H}))
print(f'pandoc {t1-t0:.2f}s, browser up {t2-t0:.2f}s, first strip {first-t0:.2f}s, all {n} strips {time.time()-t0:.2f}s, page {H} css px')
