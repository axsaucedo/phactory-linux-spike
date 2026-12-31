"""Cells and lines as ph draws them: colours from src/look.rs and src/draw.rs,
the shapes of the logos from src/marks.rs. Every text goes through Screen.put,
which stops the build when something does not fit."""
import html

CW, CH = 8, 17
def mix(a, b, u): return tuple(round(x + (y - x) * u) for x, y in zip(a, b))
def css(c): return '#%02x%02x%02x' % c
BLACK = (0, 0, 0)
LEAD, BLUE, PINK = (168, 112, 255), (0, 176, 255), (255, 94, 135)      # look::THEMES[0], purple
GREY, NUMBER, NAME, DIM, BRIGHT = (88, 88, 92), (112, 112, 120), (176, 176, 186), (150, 150, 150), (230, 230, 230)
MODE, SELECTED, FRONT = (240, 200, 90), (50, 34, 77), mix(BLACK, LEAD, .14)
STATE = dict(working=(79, 163, 255), blocked=(251, 183, 41), done=(41, 201, 121), idle=(138, 138, 138), error=(255, 92, 92), unknown=(180, 140, 255))
FACE = dict(working='(•ᴗ•)', blocked='(°□°)', done='(^ᴗ^)', idle='(-ᴗ-)', error='(×_×)')
MARK = dict(working='◐', blocked='▲', done='●', idle='○', error='✕')

def ink(state): return (150, 150, 162) if state == 'idle' else STATE[state]

class Logo:
    def __init__(self, agent, state): self.agent, self.state = agent, state
class Icon:
    def __init__(self, name, colour): self.name, self.colour = name, colour

def logo_svg(l, px, py):
    r = (min(CH * .70, 2 * CW - 1)) / 2
    x, y, c = px + 1 + r, py + int(CH * .545) + .5, css(ink(l.state))
    if l.agent == 'claude':
        h = r * .74
        return f'<rect x="{x-h:.2f}" y="{y-h:.2f}" width="{2*h:.2f}" height="{2*h:.2f}" rx="{r*.14:.2f}" fill="{c}" transform="rotate(45 {x:.2f} {y:.2f})"/>'
    if l.agent == 'codex':
        a, b = r * .86, r * .36
        return f'<rect x="{x-a:.2f}" y="{y-a:.2f}" width="{2*a:.2f}" height="{2*a:.2f}" rx="{r*.26:.2f}" fill="none" stroke="{c}" stroke-width="{r*.2:.2f}"/><rect x="{x-b:.2f}" y="{y-b:.2f}" width="{2*b:.2f}" height="{2*b:.2f}" rx="{r*.08:.2f}" fill="{c}"/>'
    d = ''.join(f'M{x-.78*r:.2f} {y+(t+.56)*r:.2f}L{x:.2f} {y+t*r:.2f}L{x+.78*r:.2f} {y+(t+.56)*r:.2f}' for t in (-.62, .14))
    return f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{r*.28:.2f}" stroke-linecap="round" stroke-linejoin="round"/>'

ICONS = {  # in a box of 12 by 12, in the line weight of the logos
    'new': 'M6 1.6V10.4M1.6 6H10.4',
    'auto': 'M6 1.2A4.8 4.8 0 1 0 6 10.8A4.8 4.8 0 1 0 6 1.2M6 3.4V6L8 7.3',
    'projects': 'M1.2 9.9V2.4H4.6L5.9 3.9H10.8V9.9Z',
    'waiting': 'M6 1.6L10.9 10.2H1.1ZM6 4.9V7.2M6 8.7V8.8',
    'settings': 'M1.2 3.4H5.6M8.6 3.4H10.8M1.2 8.6H3.4M6.4 8.6H10.8M7.1 1.9A1.5 1.5 0 1 0 7.1 4.9A1.5 1.5 0 1 0 7.1 1.9M4.9 7.1A1.5 1.5 0 1 0 4.9 10.1A1.5 1.5 0 1 0 4.9 7.1',
    'keys': 'M1.2 2.8H10.8V9.2H1.2ZM3.4 5H3.5M6 5H6.1M8.5 5H8.6M4 7.2H8',
}
def icon_svg(i, px, py):
    return f'<path d="{ICONS[i.name]}" transform="translate({px+1.5} {py+3.2})" fill="none" stroke="{css(i.colour)}" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/>'

def width(s): return 2 if isinstance(s, (Logo, Icon)) else len(s)

class Screen:
    def __init__(self, w, h):
        self.w, self.h, self.layers = w, h, []
        self.layer()
    def layer(self):
        """What comes after this floats over what is there, which is dimmed."""
        self.cells, self.under, self.over = {}, [], []
        self.layers.append((self.cells, self.under, self.over))
    def put(self, x, y, s, colour=BRIGHT, bold=False, end=None, line=None):
        end = self.w if end is None else end
        if isinstance(s, (Logo, Icon)):
            assert x + 2 <= end, f'no room for a logo at {x},{y}'
            self.over.append((logo_svg if isinstance(s, Logo) else icon_svg)(s, x * CW, y * CH))
            for i in (0, 1): self.cells.pop((x + i, y), None)
            return x + 2
        assert x >= 0 and x + len(s) <= end and 0 <= y < self.h, f'{s!r} at {x},{y} does not fit before {end}'
        for i, ch in enumerate(s): self.cells[x + i, y] = (ch, css(colour), bold, line)
        return x + len(s)
    def segs(self, x, y, segs, end=None):
        for s in segs:
            s = s if isinstance(s, tuple) else (s,)
            x = self.put(x, y, s[0], s[1] if len(s) > 1 else BRIGHT, len(s) > 2 and s[2], end)
        return x
    def wash(self, x, y, w, h=1, colour=SELECTED):
        self.under.append(f'<rect x="{x*CW}" y="{y*CH}" width="{w*CW}" height="{h*CH}" rx="4" fill="{css(colour)}"/>')
    def ground(self, x, y, w, h):
        self.under.append(f'<rect x="{x*CW}" y="{y*CH}" width="{w*CW}" height="{h*CH}" rx="7" fill="#000"/>')
    def box(self, x, y, w, h, title=(), state=None, focused=False, foot=()):
        """A pane: its line begins after its title and ends before it."""
        l, t, r, b = (x + .5) * CW, (y + .5) * CH, (x + w - .5) * CW, (y + h - .5) * CH
        n = sum(width(s[0] if isinstance(s, tuple) else s) for s in title)
        a, z = ((x + 2) * CW, (x + 4 + n) * CW) if title else (l + 40, l + 40)
        c, q = 7, 'fill="none"'
        d = f'M{z} {t}H{r-c}Q{r} {t} {r} {t+c}V{b-c}Q{r} {b} {r-c} {b}'
        if foot:
            m = sum(width(s[0] if isinstance(s, tuple) else s) for s in foot)
            d += f'H{(x+4+m)*CW}M{(x+2)*CW} {b}'
            self.segs(x + 3, y + h - 1, foot, x + w - 1)
        d += f'H{l+c}Q{l} {b} {l} {b-c}V{t+c}Q{l} {t} {l+c} {t}H{a}'
        news = state in ('blocked', 'error', 'done')
        stroke = 'url(#turn)' if focused or not news else f'url(#{state})'
        if focused or news:
            self.under.append(f'<path d="{d}" {q} stroke="{stroke}" stroke-width="7" opacity="{.42 if focused else .28}" filter="url(#glow)"/>')
        self.under.append(f'<path d="{d}" {q} stroke="{stroke}" stroke-width="1.5" opacity="{1 if focused or news else .38}"/>')
        if title: self.segs(x + 3, y, title, x + w - 2)
    def rule(self, x, y, w, colour=None):
        self.under.append(f'<path d="M{x*CW} {(y+.5)*CH:.1f}H{(x+w)*CW}" stroke="{css(colour or mix(BLACK, LEAD, .38))}" stroke-width="1"/>')
    def upright(self, x, y, h):
        self.under.append(f'<path d="M{(x+.5)*CW} {y*CH}V{(y+h)*CH}" stroke="{css(mix(BLACK, LEAD, .35))}" stroke-width="1"/>')
    def html(self):
        out = [f'<div class=scr style="width:{self.w*CW}px;height:{self.h*CH}px">']
        for n, (cells, under, over) in enumerate(self.layers):
            dim = ' dim' if n + 1 < len(self.layers) else ''
            svg = lambda s: f'<svg width="{self.w*CW}" height="{self.h*CH}">{"".join(s)}</svg>'
            out.append(f'<div class="lay{dim}">{svg(under)}')
            run, at, st = '', None, None
            def flush():
                if run.strip():
                    x, y = at
                    c, b, u = st
                    out.append(f'<i style="left:{x*CW}px;top:{y*CH}px;color:{c}{";font-weight:700" if b else ""}{";width:8px;text-align:center" if len(run)==1 and ord(run)>126 else ""}">{html.escape(run)}</i>')
            for (x, y), (ch, c, b, u) in sorted(cells.items(), key=lambda k: (k[0][1], k[0][0])):
                odd = ord(ch) > 126
                if at and st == (c, b, u) and y == at[1] and x == at[0] + len(run) and not odd and not (len(run) == 1 and ord(run) > 126):
                    run += ch
                else:
                    flush()
                    run, at, st = ch, (x, y), (c, b, u)
            flush()
            out.append(f'{svg(over)}</div>')
        return ''.join(out) + '</div>'

DEFS = '''<svg width="0" height="0" style="position:absolute"><defs>
<linearGradient id="turn" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="380" y2="240" spreadMethod="repeat"><stop offset="0" stop-color="#a870ff"/><stop offset=".33" stop-color="#00b0ff"/><stop offset=".67" stop-color="#ff5e87"/><stop offset="1" stop-color="#a870ff"/></linearGradient>
<linearGradient id="blocked" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="300" y2="0" spreadMethod="reflect"><stop offset="0" stop-color="#fbb729"/><stop offset="1" stop-color="#ffd648"/></linearGradient>
<linearGradient id="done" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="300" y2="0" spreadMethod="reflect"><stop offset="0" stop-color="#29c979"/><stop offset="1" stop-color="#6cff9e"/></linearGradient>
<linearGradient id="error" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="300" y2="0" spreadMethod="reflect"><stop offset="0" stop-color="#ff5c5c"/><stop offset="1" stop-color="#ff8080"/></linearGradient>
<filter id="glow" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="4"/></filter></defs></svg>'''
