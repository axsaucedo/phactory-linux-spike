#!/usr/bin/env python3
"""Writes gallery.html, one page with nothing loaded from anywhere.
  PH_BUILD=<a checkout with a build> <its tmp/venv/bin/python> build.py [again]
`again` takes the windows of ph once more; without it the last ones are used. The venv is that of `make shader-check`."""
import base64, io, pickle, sys, zlib
import numpy as np
from PIL import Image
import click, icons as I, proof, window as W

CACHE = W.ROOT / 'tmp/keycaps/shots.pkl'
if 'again' in sys.argv or not CACHE.exists(): shots = W.windows(); CACHE.parent.mkdir(parents=True, exist_ok=True); CACHE.write_bytes(pickle.dumps(shots))
SHOTS = pickle.loads(CACHE.read_bytes())
CW, CH, MID = I.CW, I.CH, 17

def pil(a): return Image.fromarray((np.clip(a, 0, 1) * 255).round().astype('uint8'))
def img(a, k=1, alt=''):
    """A picture of which each pixel is k pixels of the screen, whatever the screen."""
    b = io.BytesIO(); pil(a).save(b, 'WEBP', lossless=True, quality=100, method=6); return tag(b, a.shape[1], k, alt, 'webp')
def tag(b, w, k, alt, kind): return f'<img src="data:image/{kind};base64,{base64.b64encode(b.getvalue()).decode()}" data-w="{w*k}" style="width:{w*k/2:g}px" alt="{alt}">'
def film(frames, ms, k, alt=''):
    b = io.BytesIO(); f = [pil(a) for a in frames]; f[0].save(b, 'PNG', save_all=True, append_images=f[1:], duration=ms, loop=0); return tag(b, frames[0].shape[1], k, alt, 'apng')

def strip(kind, S, lit, pitch, names=I.ALL, pad=5, at=0):
    a = np.zeros((S + 2 * pad, len(names) * pitch, 3))
    for i, n in enumerate(names): x = i * pitch + (pitch - S) // 2; I.onto(a, I.icon(kind, n, S, lit, 9, (at + i * 56, 0)), x - 9, pad - 9)
    return a
def corner(x, y, S=23): return x * CW + (4 if y else 1 if S == 23 else 0), y * CH + MID - S // 2
def placed(shot, kind, tabs=23, but=None):
    im, side, row, turn = shot[:4]; im = im.copy()
    for n, x, y, lit in side + row:
        if n == but: continue
        S = 23 if y else tabs; X, Y = corner(x, y, S); I.onto(im, I.icon(kind, n, S, lit, 9, (X, Y), turn), X - 9, Y - 9)
    return im

KINDS = {   # name, what, good, cost, at 23, at 15
 'deep': ('Deep glass', 'Your reference: a bright rim, a dark body with a shadow inside it, a light tile with the glyph, and a second tile behind.', 'It is the closest to the picture. But the glyph has only 9 pixels left of the 23, so clock, folder and gear are hard to tell apart. When you first saw it the glyph was 1.5 pixels off the middle; it is in the middle now.', 'Yes, but only just', 'No. The tile is 8 pixels and the glyph 6: clock and gear are mush, and 6, 8 and 9 look alike'),
 'liquid': ('Liquid glass', 'A clear drop with rounder corners. The colour bends at the edge, and two corners catch a white light. There is no tile inside.', 'The glyph is white and has 13 of the 23 pixels, so it reads well, also at half. It looks like glass and not like a box.', 'Yes', 'Yes. The digits are clear. The gear is a star'),
 'flat': ('Flat glass', 'A thin rim and a faint body, with the glyph in a pale form of the colour.', 'It is quiet and sharp, and it fits the lines of the panes. It does not say glass at first sight.', 'Yes', 'Yes, all but the gear'),
 'frosted': ('Frosted tile', 'A soft filled square. The glyph is a hole in it.', 'It is the easiest to see from afar. It is also a block of colour, which you have kept out of the tabs so far, and in pink it is near the red of an error.', 'Yes', 'Yes, the clearest of the caps'),
 'neon': ('Neon outline', "ph's own line, 2 sharp pixels with its light, bent into a square. The glyph is inside.", 'It is the most like the rest of ph. In the tab in front there is then a line inside a line.', 'Yes', 'Only just. The rim takes the room, and its light blurs the glyph'),
 'key': ('Solid key', 'A key of a real keyboard: a face, and the side of it that shows below.', 'It is the only one that says "press me" while nothing moves. It has the plainest click. It is not glass.', 'Yes', 'Only just. The side below takes 3 pixels, and 2, 3 and 5 look smudged'),
 'rise': ('Rise', "Mine. The language of ph's tabs: a line under each icon, which rises over the one in front.", 'The shape says what is in front, not only the brightness. In the tab row it says the same as the tab does, so it is one line too many there.', 'Yes', 'Only just. The arch touches the folder'),
 'bare': ('Glyph only', 'No cap. The glyph has 18 of the 23 pixels, as the logos of the tools do.', 'It is the calmest, and the glyphs are the largest. It is a better sign, not a key.', 'Yes', 'Yes, the best of all 8'),
}
CSS = '''
:root{color-scheme:dark;--bg:#0f1115;--fg:#e6e6e6;--dim:#9aa0aa;--line:#2a2e37;--panel:#171a21;--on:#a870ff}
*{box-sizing:border-box}html{scroll-padding-top:60px}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.55 -apple-system,system-ui,sans-serif}
header{position:sticky;top:0;background:var(--bg);border-bottom:1px solid var(--line);padding:10px 20px;display:flex;gap:8px 14px;align-items:center;z-index:9}
header b{font-size:16px;margin-right:8px}header a{color:var(--fg);text-decoration:none;border:1px solid var(--line);border-radius:6px;padding:3px 10px}header a.pick{border-color:var(--on)}
main{padding:0 22px 80px;width:1640px}section{padding:8px 0 12px}h2{margin:32px 0 4px;font-size:25px}h3{margin:34px 0 4px;font-size:19px}h4{margin:20px 0 6px;font-size:14px;color:var(--dim);font-weight:600}
p{max-width:960px;margin:6px 0}.dim{color:var(--dim)}img{display:block;image-rendering:pixelated;background:#000;border-radius:3px}
.tag{display:inline-block;margin-left:10px;padding:1px 9px;border-radius:9px;border:1px solid var(--on);color:#cdb2ff;font-size:12.5px;font-weight:600;vertical-align:2px}
.row{display:flex;gap:20px;align-items:flex-start}.tight{gap:12px}.grid{display:grid;grid-template-columns:auto 1fr;gap:8px 22px;align-items:center;justify-items:start;background:#000;border:1px solid var(--line);border-radius:8px;padding:10px 12px;width:max-content;margin:10px 0}
.small{font-size:13.5px;color:var(--dim);margin:6px 0 0}table{border-collapse:collapse;margin:10px 0 6px;font-size:14.5px}td,th{border-bottom:1px solid var(--line);padding:7px 18px 7px 0;text-align:left;vertical-align:top}th{color:var(--dim);font-weight:600}td.n,th.n{text-align:right}td.m{vertical-align:middle}
code{font:13px Menlo,monospace;color:#cdb2ff}ol li,ul li{max-width:940px;margin:5px 0}.pickbox{border:1px solid var(--on);background:var(--panel);border-radius:10px;padding:12px 20px 14px;margin:16px 0;max-width:1100px}
'''
o = []; h = o.append
REC = '<span class=tag>recommended</span>'
def name(k): return f'{list(KINDS).index(k)+1}. {KINDS[k][0]}'

# ---- 1 ----
h('<section id=treat><h2>1. Eight treatments</h2><p>Each has the whole set: new, automations, projects, the switch by project and by tab, settings, keys, and the digits 1 to 9. At the left each pixel of the picture is one pixel of your screen, so that is the real size. At the right the same picture has each pixel 6 times as large.</p>')
h("<p>From top to bottom: 23 pixels in front, 23 at rest, 15 in front, 15 at rest. At rest is half as bright, as ph's lines are. I also made it 30% paler, because the pink of the theme at half is the dark red of an error.</p>")
h('<p class=dim>This is for a Retina screen with a cell of 16 by 33 pixels, and 23 and 15 are pixels of that screen. So they are already the Retina sizes, about 11 and 7 points, and must not be doubled again. The table after the treatments has the other sizes.</p>')
off = SHOTS['off']
for k, (n, what, good, a23, a15) in KINDS.items():
    h(f'<h3 id={k}>{name(k)}{REC if k == "liquid" else ""}</h3><p>{what} {good}</p><p class=dim>Survives at 23: {a23}. At 15: {a15}.</p><div class=grid>')
    for S, lit in ((23, True), (23, False), (15, True), (15, False)):
        h(img(strip(k, S, lit, 32), 1, f'{n}, {S} pixels') + img(strip(k, S, lit, S + 2, pad=3), 6, 'enlarged'))
    h('</div>')
h('<h3>With the shader off</h3><p>This is the third state, and it is the same for all 8: the signs and numbers of today, as text in cells. Nothing is lost there and nothing is new. In a terminal without pictures it is the same.</p><div class=row>')
h(img(np.vstack([off[:CH * 6, :CW * 72], off[CH * 15:CH * 18, :CW * 72]]), 1, 'cells') + '</div>')
h('<h3>Other sizes</h3><p>Each is drawn for its size and not scaled. 46 is a font twice as large, or 23 points. 11 is this font on a screen that is not Retina. All are at real size.</p><table><tr><th></th><th>46</th><th>23</th><th>15</th><th>11</th></tr>')
few = ['new', 'auto', 'projects', 'settings', '2', '8']
for k in KINDS: h(f'<tr><td class=m>{name(k)}</td>' + ''.join(f'<td class=m>{img(strip(k, S, True, S + 14, few, 6), 1)}</td>' for S in (46, 23, 15, 11)) + '</tr>')
h('</table><p>At 11 most still keep their digits, but the clock is a blot and the gear a star in all 8, and deep glass is mush. On such a screen I would show the sign as text.</p></section>')

# ---- 2 ----
h("<section id=context><h2>2. In a window of ph</h2><p>These are real frames: a ph of its own with test agents, its cells drawn as pixels, and ph's own shader run over them. Only the icons are laid on top, in the cells that hold the sign or the number today. Each is at real size. At the left the sidebar has 32 cells and the selection is on Automations, so that icon is lit. At the right it has 22 cells and the keys are in a pane, so all rest.</p>")
h('<p>The tab row has room for the 23 pixel size, which I did not expect: after the number there is a blank cell, so an icon can have both. No tab gets wider, and a click hits the same places. The 15 pixel size is only needed when the tabs fill the row, as with the logos. It is the thin strip under each window.</p>')
h('<p class=dim>The row "By project" and its <code>~</code> are a stand-in of mine, since the real row is being built on another branch. The letters are Meslo at 26 pixels, set by Pillow and not by Ghostty. The logos of the agents are the neutral stand-in of ph.</p>')
def pair(a, b, c): h('<div class=row><div>' + img(a) + '<div style="height:8px"></div>' + img(b) + '</div>' + img(c) + '</div>')
def crop22(im): return im[:, :CW * 38]
h('<h3>Today</h3>' + img(SHOTS['plain'][0]))
for k in KINDS:
    h(f'<h3>{name(k)}{REC if k == "liquid" else ""}</h3>')
    pair(placed(SHOTS['32'], k), placed(SHOTS['32'], k, 15)[:CH], crop22(placed(SHOTS['22'], k)))
h('<h3>The colour follows the place</h3><p>The same lit icon at 3 places of the window, at 2 moments of the turn of the colours, a third of a turn apart. The line under each is the line of ph at that place. One turn of the colours takes 56 cells. The edge of liquid glass is a tenth of a turn ahead of its line, on purpose: glass shows what is beside it.</p><table><tr><th></th><th>column 4</th><th>column 24</th><th>column 43</th><th class=dim>later: column 4</th><th>column 24</th><th>column 43</th></tr>')
def there(k, col, turn):
    a = np.zeros((37, 96, 3)); x0 = col * CW
    for i, n in enumerate(('settings', '3')): I.onto(a, I.icon(k, n, 23, True, 9, (x0 + 8 + i * 40, 4), turn), 8 + i * 40 - 9 + 10, 4 - 9)
    a[33:35] = I.field(x0 + np.arange(96), 34, turn); return a
for k in KINDS: h(f'<tr><td class=m>{name(k)}</td>' + ''.join(f'<td class=m>{img(there(k, c, t))}</td>' for t in (0, 1 / 3) for c in (4, 24, 43)) + '</tr>')
h('</table></section>')

# ---- 3 ----
SHOT = SHOTS['32']; TURN = SHOT[3]
bg = placed(SHOT, 'liquid', but='auto')[:CH * 7, :CW * 12]; X, Y = corner(2, 4)
tab = placed(SHOT, 'liquid', but='1')[:CH * 4, CW * 8:CW * 20]; TX, TY = corner(11, 0)
def at(how, ms, tabbed=False):
    if not tabbed: return click.frame(bg, how, ms, X, Y, 'auto', 'liquid', TURN)
    return click.frame(tab, how, ms, TX - CW * 8, TY, '1', 'liquid', TURN + CW * 8 / I.SPAN, True)
def show(how, times, tabbed=False):
    n = click.LASTS[how]; loop = [at(how, t, tabbed) for t in [*range(0, n, 25)] + [n]]; ms = [25] * (len(loop) - 1) + [900]
    h('<div class="row tight">' + ''.join(f'<div>{img(at(how, t, tabbed), 2)}<p class=small>{t} ms</p></div>' for t in times) + f'<div>{film(loop, ms, 2)}<p class=small>it runs, enlarged</p></div><div>{film(loop, ms, 1)}<p class=small>real size</p></div></div>')
h('<section id=click><h2>3. The click</h2><p>All on liquid glass, with each pixel 2 times as large, and at the right as it would run. Every one works on the other treatments too.</p>')
h(f"<h3>A. Sparks{REC}</h3><p>The 9 sparks of the cursor, with its own numbers: thrown up, falling, gone after 450 ms. They are light behind the letters, so no name gets harder to read. From a tab they have to go down, because over the first row there is nothing.</p>")
show('sparks', (0, 50, 100, 150, 225, 325)); h('<h4>From a tab</h4>'); show('sparks', (0, 50, 100, 150, 225, 325), True)
h('<h3>B. Press</h3><p>The cap goes down by 2 pixels, one point, and comes back, and a glow round it fades in 300 ms. It is the calmest, and it says "pressed" and not "party". It suits the solid key best.</p>'); show('press', (0, 50, 100, 125, 175, 250))
h('<h3>C. A ring round the rim</h3><p>A light runs once round the cap in 400 ms, as the one that runs round the pane of an agent that has finished. That is its weakness: in ph a light that goes round already means an agent at work or done.</p>'); show('ring', (25, 75, 125, 175, 250, 325))
h('''<h3>What it needs in ph</h3><ul>
<li><b>The channel of the cursor cannot carry a click.</b> The place and the time of the sparks come from Ghostty itself (<code>iCurrentCursor</code>, <code>iTimeCursorChange</code>). ph only adds 2 bits that say for how long there is something to draw. A click on an entry does not put the cursor there.</li>
<li><b>The numbers for the shader can.</b> A click needs a cell (24 bits) and a time (16 bits). All 240 entries are taken, but the 4 of the selection (232 to 235) are free while nothing is selected, and a click and a drag never happen at once. One spare bit of entry 235 says which of the two it is. The version of the numbers goes up by one.</li>
<li><b>The drawing is there already.</b> The loop of the sparks takes a place and a time, so it becomes a function that both use. The press needs the cap drawn by the shader, or read 2 pixels higher. The ring is about 6 lines.</li>
<li><b><code>motion=off</code></b> sends no sparks for the cursor today, and the same test would send none for a click. <code>cursor=plain</code> should end them too.</li>
<li><b>Most clicks open a popup,</b> which dims all under it within 200 ms. So the light has to be drawn in the second part of the shader, over the popup, as the light of the cursor is. A key that opens an entry, Enter for example, should do the same as a click.</li></ul></section>''')

# ---- 4 ----
def sent(w, hh, cells):
    """The bytes of marks::Logos::upload for a picture of w by hh."""
    n = 4 * ((w * hh * 4 + 2) // 3); parts = -(-n // 4096); i = '5259264'
    head = f'a=t,i={i},f=32,s={w},v={hh},'
    return n + len(head) + parts * len('\x1b_Gq=2,m=1;\x1b\\') + len(f'\x1b_Ga=p,U=1,q=2,i={i},p={i},c={cells},r=1\x1b\\')
two, one = sent(32, 33, 2), sent(16, 33, 1); SHAPES = len(I.ALL)
def packed(k):
    """The mean of a picture in 2 cells if ph packed it (zlib), which it does not today."""
    out = []
    for n in I.ALL:
        a = np.zeros((51, 50, 4)); p = I.icon(k, n, 23, True, 9); a[5:5 + 41, 1:1 + 41] = p; a = a[9:42, 9:41]
        rgb = np.divide(a[..., :3], a[..., 3:], out=np.zeros_like(a[..., :3]), where=a[..., 3:] > 0)
        out.append(4 * ((len(zlib.compress((np.dstack([np.clip(rgb, 0, 1), a[..., 3]]) * 255).round().astype('uint8').tobytes(), 9)) + 2) // 3))
    return np.mean(out)
BY = {'deep': ('Yes, about 25 lines, the most', 'No'), 'liquid': ('<b>Yes, tried:</b> 14 lines for the cap', 'No, tried'), 'flat': ('Yes, about 6 lines', 'Only the rim'), 'frosted': ('Yes, about 4 lines', 'Yes, in one tone'),
      'neon': ('<b>Yes, about 4 lines.</b> The line and its light are there', 'Yes, tried, if the glyph has the same hue'), 'key': ('Yes, about 8 lines', 'No'), 'rise': ('Yes. The function for the tabs is there (<code>rise</code>)', 'Yes, in one tone'), 'bare': ('Yes, only the glyphs', 'Yes, tried on the glyphs of neon')}
kb = lambda b: f'{b/1000:.1f} KB'
total = SHAPES * 2 * two + 9 * 2 * one
ga, ma, mb = proof.drawn(SHOT); py = placed(SHOT, 'liquid')
far = np.abs(ga - py).max(axis=2) * 255
print('shader against python: most', far.max(), 'pixels over 20:', (far > 20).sum(), 'ms', ma, mb)
h(f'''<section id=cost><h2>4. What each costs</h2><p>A picture is sent as plain pixels, so <b>all 8 cost the same</b>: only its size counts. A logo of today is {kb(two)} in 2 cells and {kb(one)} in one.</p>
<table><tr><th></th><th class=n>pictures</th><th class=n>each</th><th class=n>all</th></tr>
<tr><td>6 entries, 2 states, in 2 cells</td><td class=n>12</td><td class=n>{kb(two)}</td><td class=n>{kb(12*two)}</td></tr>
<tr><td>the second side of the switch, 2 states</td><td class=n>2</td><td class=n>{kb(two)}</td><td class=n>{kb(2*two)}</td></tr>
<tr><td>digits 1 to 9, 2 states, in 2 cells</td><td class=n>18</td><td class=n>{kb(two)}</td><td class=n>{kb(18*two)}</td></tr>
<tr><td>digits 1 to 9, 2 states, in 1 cell</td><td class=n>18</td><td class=n>{kb(one)}</td><td class=n>{kb(18*one)}</td></tr>
<tr><td><b>the full set</b></td><td class=n><b>50</b></td><td></td><td class=n><b>{kb(total)}</b></td></tr>
<tr><td>what a window with 5 tabs shows at first</td><td class=n>11</td><td class=n>{kb(two)}</td><td class=n>{kb(11*two)}</td></tr></table>
<p>Each is sent once for a window, and again when the font changes. The dimmer ones under a popup would double the set, as with the logos. If ph packed the pixels they would be much smaller, but that takes a crate, and ph has none for it.</p>
<h3>A picture cannot turn with the colours</h3><p>This is the real cost. The colour is in the picture, as it is in a logo, where it is the state and stands still. The spec wants both: pictures as the logos are, and the colour of the place, turning with the lines. That needs a new picture for each place and each moment, {kb(two)} each, or the shader has to give the colour. There are two ways for that, and I tried both on the real shader.</p>
<table><tr><th></th><th class=n>one, packed</th><th>drawn by the shader, with no picture at all</th><th>a picture in the neon hue, which the shader recolours today</th></tr>''')
for k in KINDS: h(f'<tr><td>{name(k)}</td><td class=n>{kb(packed(k))}</td><td>{BY[k][0]}</td><td>{BY[k][1]}</td></tr>')
def bands(a): return np.vstack([a[:CH * 6, :CW * 72], a[CH * 14 + 16:CH * 18, :CW * 72]])
h(f'''</table><p class=dim>The lines are my guess, except for liquid glass. The glyphs of the entries and the digits come on top: 24 lines, once, for any of them.</p>
<div class=row><div><h4>Liquid glass, drawn by the shader: 0 bytes of pictures</h4>{img(bands(ga))}<p class=small>liquid.glsl put into ph's shader. Compare it with number 2 above: {int((far > 20).sum())} pixels of the window differ by more than 20 of 255.</p></div>
<div><h4>Neon outline, as pictures in the neon hue</h4>{img(bands(proof.hued(SHOT, "neon")))}<p class=small>The rims get the colour of their place. The glyphs are paler than the hue, so the shader does not know them and they stay purple. So no glass can go this way.</p></div></div>
<p>One picture of this window took {ma:.1f} ms off screen without the caps and {mb:.1f} ms with them, reading it back included. Over 4 runs the caps added 0.1 to 1 ms, which is hardly more than the noise. The real test is <code>make bench</code> and a look at the GPU in Ghostty.</p>
<p>For this the shader has to know that the sidebar shows its entries and how many are over and under the list. The low 8 bits of entry 229 are unused and are enough. The tabs it knows already.</p></section>''')

# ---- 5 ----
h('''<section id=pick><h2>5. What I would do</h2><div class=pickbox>
<p><b>Liquid glass, in the sidebar and in the tab row, drawn by the shader. Sparks for the click.</b></p>
<p>You asked for liquid glass, and of the 3 glass ones its white glyph reads best at this size. Your reference, deep glass, spends 14 of its 23 pixels on rims and tiles. The tab row can have the same 23 pixels, so it needs no lighter form, and one form is less to build. When the tabs fill the row, the 15 pixel one still reads.</p>
<p>The shader and not pictures, because only then the colours turn. It costs nothing to send, and the click can move the cap. This is not what the spec says, so it is yours to decide.</p></div>
<h3>In this order</h3><ol>
<li>The caps in the shader for the sidebar, from <code>liquid.glsl</code>. The signs stay in the cells for everybody else. The colours are pinned for one theme.</li>
<li>The same for the tab numbers 1 to 9. A tab past 9 keeps its plain number.</li>
<li>The place and time of a click in the numbers, and the sparks. If they are too much every day, the press is a small change.</li></ol>
<h3>Yours to decide</h3><ol>
<li>Which treatment? I would take 2, liquid glass. If it should be calmer, 3, flat glass.</li>
<li>Drawn by the shader, or pictures as the spec says, with colours that do not turn?</li>
<li>The number of a tab that waits for you is amber today, and of one that is done green. As an icon it has the theme's colour, and only the name says the state. Is that fine? I think so, because the name and the line under it still say it.</li>
<li>At rest the icons are paler than the lines beside them, so that pink does not look like an error. Is that fine?</li></ol></section>''')

page = f'''<!doctype html><html lang=en><meta charset=utf-8><title>ph: icons for the entries and the tab numbers</title><style>{CSS}</style>
<header><b>Keycap icons</b><a href="#treat">1. Treatments</a><a href="#context">2. In a window</a><a href="#click">3. The click</a><a href="#cost">4. Cost</a><a class=pick href="#pick">5. What I would do</a><span class=dim id=dpr></span></header><main>{''.join(o)}</main>
<script>function fit(){{const d=devicePixelRatio;document.querySelectorAll('img[data-w]').forEach(i=>i.style.width=i.dataset.w/d+'px');document.getElementById('dpr').textContent='this screen: '+Math.round(d*100)/100+' pixels a point'}}fit();addEventListener('resize',fit)</script></html>'''
for bad in '\u2013\u2014\u2018\u2019\u201c\u201d': assert bad not in page, repr(bad)
(W.HERE / 'gallery.html').write_text(page); print(len(page) // 1000, 'KB')
