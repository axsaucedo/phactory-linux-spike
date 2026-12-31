"""One busy day, drawn in four structures. A Day is tabs with panes, and each structure is
a function that turns it into the lines of the sidebar, so what is drawn, what changes
and how many rows it takes all come from the same data."""
import sys
from collections import Counter
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent.parent / 'sidebar-sections'))
from cells import *

from scenes import L, wrap, cut, draw, typing, content, pane_title, WAITS, AMBER, TOOL, FACE

W = 160
AM, ETH, ES, ROW, SHOP = 'agentic-multiplexer', 'lantern', 'search-api', 'sports-app', 'shop'
OTHER, HOME = 'other', 'home'

class Pane:
    def __init__(self, name, agent='', state='none', proj=None, age='', says='', by='', temp=False, sub='', front=False):
        self.name, self.agent, self.state, self.proj, self.age, self.says, self.by, self.temp, self.sub, self.front = name, agent, state, proj, age, says, by, temp, sub, front
    waits = property(lambda p: p.state in WAITS)
class Tab:
    def __init__(self, name, panes, home): self.name, self.panes, self.home = name, panes, home   # home: whose tab it is, only where projects own tabs

def the_day():
    P = Pane
    return [
        Tab('garden', [P('garden')], HOME),
        Tab('lantern', [P('newsletter', 'claude', 'working', ETH, '6m', 'Edit content/2026-12.md'), P('talks', 'claude', 'idle', ETH, '2h'), P('zsh', proj=ETH)], ETH),
        Tab('sea', [P('ranking', 'claude', 'working', ES, '3m', 'Run make eval'), P('laps', 'claude', 'idle', ROW, '1h')], ES),
        Tab('factory', [P('factory', 'claude', 'working', AM, '12m', 'waits for 4 agents', front=True), P('inbox', 'claude', 'idle', None, '40m'), P('travel', 'claude', 'idle', None, '3h')], AM),
        Tab('icons', [P('icons', 'claude', 'working', AM, '8m', 'Edit src/marks.rs', 'factory', sub='icons'), P('glyphs', 'codex', 'working', AM, '7m', '', 'factory', sub='glyphs')], AM),
        Tab('release', [P('bench', 'codex', 'working', AM, '9m', 'Run make bench', 'factory', sub='bench'), P('blog', 'claude', 'working', ETH, '', 'Read notes.md', 'factory')], AM),
        Tab('shop', [P('checkout', 'claude', 'done', SHOP, '5m', '71 tests pass'), P('e2e', 'codex', 'blocked', SHOP, '2m', 'permission: make test-e2e'), P('nvim', proj=SHOP)], SHOP),
        Tab('auto', [P('pr-digest', 'claude', 'working', SHOP, '4m', 'reads 7 pull requests'), P('deps-check', 'claude', 'idle', ES, '1h')], HOME),
        Tab('regex', [P('regex', 'claude', 'idle', None, '20m', by='', temp=True)], AM),
    ]
def pane(day, name): return next(p for t in day for p in t.panes if p.name == name)

# ---- what he does ----

def opens_shell(day):
    for t in day:
        for p in t.panes: p.front = False
    day.append(Tab(AM, [Pane('zsh', proj=AM, front=True)], AM))
    day[-1].panes[0].new = True
    return {'zsh@' + AM}
def moves(day):
    src = next(t for t in day if t.name == 'release'); p = pane(day, 'blog')
    src.panes.remove(p); next(t for t in day if t.name == 'lantern').panes.append(p)
    return {'blog'}
def closes(day):
    t = next(t for t in day if t.name == 'sea'); t.panes = [p for p in t.panes if p.name != 'laps']
    return {'ranking'}
def restarts(day):
    out = set()
    for t in day:
        for p in t.panes:
            if p.agent: p.state = 'idle'
            elif p.name != 'zsh': p.name = 'zsh'
            if not p.agent: out.add('zsh@' + t.name)
            p.age = p.says = ''
    r = pane(day, 'pr-digest'); r.state, r.says = 'working', 'goes on where it was cut off'
    return out
def eleven():
    P = Pane
    names = 'icons look docs fuzz view copy find keys logs bench input'.split()
    return [Tab('lantern', [P('newsletter', 'claude', 'working', ETH, '6m'), P('zsh', proj=ETH)], ETH),
            Tab('factory', [P('factory', 'claude', 'working', AM, '12m', 'waits for 11 agents', front=True)], AM),
            Tab('shop', [P('checkout', 'claude', 'idle', SHOP, '1h'), P('nvim', proj=SHOP)], SHOP)] + [
            Tab(n, [P(n, 'claude', 'blocked' if n == 'fuzz' else 'working', AM, '2m' if n == 'fuzz' else '8m', 'permission: make battery' if n == 'fuzz' else '', 'factory', sub=n)], AM) for n in names]
def plain(n):
    """n projects, in each a tab with an agent that works, one that is idle and a shell."""
    return [Tab(f'p{i}', [Pane(f'a{i}', 'claude', 'working', f'p{i}', '3m', 'Run make test', front=i == 0), Pane(f'b{i}', 'claude', 'idle', f'p{i}', '1h'), Pane('zsh', proj=f'p{i}')], f'p{i}') for i in range(n)]

# ---- the structures ----

def main(t):
    """The project most panes of a tab are in. None if two have as many."""
    c = Counter(p.proj for p in t.panes if p.proj and not p.temp).most_common(2)
    return None if not c or len(c) > 1 and c[0][1] == c[1][1] else c[0][0]
def called(t):
    """Where projects own tabs, a tab with only a shell is not called after its project once more."""
    return getattr(t, 'short', t.name)
def tag(t, p): return p.name + ('@' + t.name if not p.agent else '')
def fits(typed, *words): return typed in ' '.join(w or '' for w in words)

def lines_of(t, p, w, more, sel=None, step='', lead=()):
    """A pane as list::pane_lines has it. `lead`: a number before it, if it stands for its tab."""
    on, k = p.front or p.waits or sel == tag(t, p), tag(t, p)
    sign = [Logo(p.agent, p.state)] if p.agent else [] if lead else [('  ',)]
    head = [*lead, *sign] if lead else [('  ' + step,), *sign]
    ink_name = (LEAD if p.front else DIM) if lead and not p.waits else BRIGHT if on else DIM
    out = [L([*head, (called(t) if lead else p.name, ink_name, bool(lead)), (more, DIM)], [(p.age, ink(p.state) if p.waits else GREY)] if p.age else [], k, p.front)]
    at = 4 + len(step)
    if p.says: out += [L([(' ' * at + l, BRIGHT if p.waits else DIM)], tag=k, front=p.front) for l in wrap(p.says, w - at - 1, 3 if p.waits else 1)]
    return out
def heading(name, front, more='', key=None): return L([(' ' + name, LEAD if front else DIM, True), (more, DIM)], tag='# ' + (key or name))
def is_front(panes): return any(p.front for _, _, p in panes)
def spaced(blocks):
    """A blank between blocks, but those of one row stand together."""
    out, last = [], True
    for one, ls in blocks:
        if out and not (one and last): out.append(L())
        out += ls; last = one
    return out
def by(p): return f' ← {p.by}' if p.by else ''

def by_tab(day, w, sel=None, typed=''):
    """1: tabs, and a project is a dim label."""
    blocks = []
    for i, t in enumerate(day):
        m = main(t)
        ps = [p for p in t.panes if fits(typed, t.name, p.name, p.proj)]
        if not ps: continue
        said = f' · {m}' if m and m != t.name else ''
        own = lambda p: (' · temporary' if p.temp else '' if p.proj == m or not m and not p.proj else f' · {p.proj or "~"}') + by(p)
        if len(t.panes) == 1:
            p = t.panes[0]
            blocks.append((not p.says, lines_of(t, p, w, (f' · {p.name}' if p.name != t.name else '') + (own(p) if p.temp or p.by else said), sel, lead=[(f' {i+1} ', LEAD if p.front else DIM, True)])))
        else:
            blocks.append((False, [heading(f'{i+1} {t.name}', any(p.front for p in t.panes), said)] + [l for p in sorted(ps, key=lambda p: not p.waits) for l in lines_of(t, p, w, own(p), sel)]))
    return spaced(blocks)

def grouped(day, w, sel, key_of, last, more):
    groups = {}
    for i, t in enumerate(day):
        for p in t.panes: groups.setdefault(key_of(t, p), []).append((i, t, p))
    order = [k for k in groups if k not in last] + [k for k in last if k in groups]
    return spaced([(False, [heading(k, is_front(groups[k]))] + [l for i, t, p in sorted(groups[k], key=lambda x: not x[2].waits) for l in lines_of(t, p, w, more(i, t, p, k), sel)]) for k in order]), groups

def placed(day):
    owner = {p.name: p.proj for t in day for p in t.panes if p.agent}
    return lambda t, p: p.proj or (AM if p.temp else None) or owner.get(p.by) or main(t) or OTHER
def by_project(day, w, sel=None, typed=''):
    """2: projects, and where a pane was opened decides for what is in no repository."""
    return grouped(day, w, sel, placed(day), [OTHER], lambda i, t, p, k: f' · tab {i+1}' + (' · temporary' if p.temp else '') + by(p))[0]
def merged_key(t, p): return 'temporary' if p.temp else p.proj or OTHER
def merged(day, w, sel=None, typed=''):
    """4: as merged on 2026-12-25, but what is in no repository is in one group."""
    return grouped(day, w, sel, merged_key, ['temporary', OTHER], lambda i, t, p, k: f' · tab {i+1}' + by(p) + (f' · {p.sub}' if p.sub else ' · ~' if not p.proj and not p.temp else ''))[0]
def merged_tabs(day, w, sel=None, typed=''):
    return spaced([(False, [heading(f'{i+1} {t.name}', any(p.front for p in t.panes))] + [l for p in sorted(t.panes, key=lambda p: not p.waits) for l in lines_of(t, p, w, (' · temporary' if p.temp else '') + by(p) + (f' · {p.sub or p.proj or "~"}' if (p.sub or p.proj or '~') != t.name and not p.temp else ''), sel)]) for i, t in enumerate(day)])
def torn(day, key): return sum(1 for t in day if len({key(t, p) for p in t.panes}) > 1)

def owned(day):
    homes = [h for h in dict.fromkeys(t.home for t in day) if h != HOME]
    return {h: [t for t in day if t.home == h] for h in homes + ([HOME] if any(t.home == HOME for t in day) else [])}
def front_of(day): return next(t.home for t in day if any(p.front for p in t.panes))
def owns(day, w, sel=None, typed=''):
    """3: projects, their tabs, their panes."""
    blocks = []
    for h, tabs in owned(day).items():
        out = [heading(h, front_of(day) == h)]
        for i, t in enumerate(tabs):
            if t.name == h and len(t.panes) == 1 and not t.panes[0].agent: t.short = t.panes[0].name
            own = lambda p: (' · temporary' if p.temp else f' · {p.proj}' if p.proj and p.proj != h and h != HOME else '') + by(p)
            if len(t.panes) == 1:
                p = t.panes[0]
                out += lines_of(t, p, w, (f' · {p.name}' if p.name != called(t) else '') + own(p), sel, lead=[(f'  {i+1} ', LEAD if p.front else DIM, True)])
            else:
                out.append(L([(f'  {i+1} {t.name}', LEAD if any(p.front for p in t.panes) else DIM, True)]))
                out += [l for p in sorted(t.panes, key=lambda p: not p.waits) for l in lines_of(t, p, w, own(p), sel, '  ')]
        blocks.append((False, out))
    return spaced(blocks)

LINES = {'1': by_tab, '2': by_project, '3': owns, '4': merged, '4t': merged_tabs}

# ---- the window ----

def small_logo(l, px, py):
    x, y = px + CW / 2, py + int(CH * .545) + .5
    r = (min(CH * .70, 2 * CW - 1)) / 2
    return f'<g transform="translate({x:.2f} {y:.2f}) scale(.62) translate({-(px+1+r):.2f} {-y:.2f})">{logo_svg(l, px, py)}</g>'

def bar(s, kind, day):
    """draw::tab_bar: the logos in 2 cells each if there is room, else in 1. Returns how many tabs do not fit."""
    if kind == '3':
        of = front_of(day); tabs = [t for t in day if t.home == of]
    else: of, tabs = '', day
    base = CH - 1.5
    marks = lambda t: [p for p in t.panes if p.agent]
    head = 9 + (len(of) + 5 if of else 0)
    size = lambda i, t, k: 1 + len(f'{i+1} ') + len(t.name[:20]) + 1 + k * len(marks(t)) + 1 + 1
    two = head + sum(size(i, t, 2) for i, t in enumerate(tabs)) <= s.w
    x = 0
    if two or head + sum(size(i, t, 1) for i, t in enumerate(tabs)) <= s.w:  # the name goes first when it is tight
        x = s.put(1, 0, 'φactory', BRIGHT, True) + 1
        s.under.append(f'<rect x="4" y="2" width="{7*CW+8}" height="{CH-4}" rx="5" fill="#a870ff" opacity=".38" filter="url(#glow)"/>')
    if of:
        s.wash(x + 1, 0, len(of) + 2, 1, SELECTED); x = s.put(x + 2, 0, of, BRIGHT, True) + 2
    if of:
        for t in tabs:
            if t.name == of and len(t.panes) == 1 and not t.panes[0].agent: t.short = t.panes[0].name
    name = lambda t: called(t)[:20]
    line, at, gone = '', 0, 0
    for i, t in enumerate(tabs):
        if x + size(i, t, 2 if two else 1) > s.w: gone += 1; continue
        a, front = x, any(p.front for p in t.panes)
        state = next((q for q in WAITS if any(p.state == q for p in t.panes)), None)
        c = BRIGHT if front else STATE[state] if state else NAME
        x = s.put(x + 1, 0, f'{i+1} ', c if state or front else NUMBER, front)
        x = s.put(x, 0, name(t) + ' ', c, front)
        for p in marks(t):
            if two: x = s.put(x, 0, Logo(p.agent, p.state))
            else: s.over.append(small_logo(Logo(p.agent, p.state), x * CW, 0)); x += 1
        x += 1
        l, r = a * CW, x * CW
        if front:
            line += f'M{at} {base}H{l-7}Q{l-1} {base} {l} {base-6}V7Q{l} 1.5 {l+6} 1.5H{r-6}Q{r} 1.5 {r} 7V{base-6}Q{r+1} {base} {r+7} {base}'; at = r + 7
        elif state:
            s.under.append(f'<path d="M{l} {base}H{r}" stroke="url(#{state})" stroke-width="5" opacity=".5" filter="url(#glow)"/>')
            s.over.append(f'<path d="M{l} {base}H{r}" stroke="url(#{state})" stroke-width="1.6"/>')
        x += 1
    line += f'M{at} {base}H{s.w*CW}'
    s.under.append(f'<path d="{line}" fill="none" stroke="url(#turn)" stroke-width="5" opacity=".4" filter="url(#glow)"/><path d="{line}" fill="none" stroke="url(#turn)" stroke-width="1.5"/>')
    s.end = x
    return gone

def tabrow(kind, day):
    s = Screen(W, 1); s.gone = bar(s, kind, day)
    return s

def dashed(s, x, y, w, lines, marks):
    """Round what is new. Not a part of ph."""
    for m in marks:
        at = [i for i, l in enumerate(lines) if l.tag == m]
        if at: s.over.append(f'<rect x="{x*CW+2}" y="{(y+at[0])*CH+.5}" width="{w*CW-4}" height="{len(at)*CH-1}" rx="4" fill="none" stroke="#ffffff" stroke-width="1.2" stroke-dasharray="4 3" opacity=".75"/>')

ENTRY = {'New': '+', 'Automations': '@', 'Projects': '/', 'Settings': '=', 'Keys': '?'}
def entry(name): return L([(f' {ENTRY[name]} ', LEAD), (f' {name}', NAME)], tag=name)
def fixed_rows(kind): return 1 + 4 + (4 if kind[0] == '4' else 3)

def side(s, kind, day, h):
    s.box(0, 1, 32, h, [('overview', DIM)])
    draw(s, 1, 3, 30, [entry(n) for n in ('New', 'Automations', 'Projects')]); s.rule(2, 6, 28)
    lines = LINES[kind](day, 30)
    room = h - 2 - fixed_rows(kind)
    assert len(lines) <= room, f'{kind}: {len(lines)} lines, room for {room}'
    draw(s, 1, 7, 30, lines)
    foot = [entry('Settings'), entry('Keys')]
    if kind[0] == '4': foot.insert(0, L([(' ( |o)' if kind == '4' else ' (o| )', LEAD), (' projects' if kind == '4' else ' tabs', NAME)], tag='switch'))
    s.rule(2, h - len(foot) - 1, 28); draw(s, 1, h - len(foot), 30, foot)

FACTORY = [('› give logos, bench and the post to agents of their own', BRIGHT), '', [('● ', TOOL), ('Run ph new -c .github/worktrees/icons -n icons claude', BRIGHT)], ('  ⎿  p11', GREY), [('● ', TOOL), ('Run ph new --right p11 -c .github/worktrees/glyphs codex', BRIGHT)], ('  ⎿  p12', GREY), [('● ', TOOL), ('Run ph new -c .github/worktrees/bench -n bench codex', BRIGHT)], ('  ⎿  p13', GREY), [('● ', TOOL), ('Run ph new --right p13 -c ~/code/lantern', BRIGHT)], ('  ⎿  p14', GREY), '',
    ('Four agents work. I wait until one of them is done or', BRIGHT), ('asks something, and then read what it did.', BRIGHT), '', [('● ', TOOL), ('Run ph wait p11 p12 p13 p14 --any', BRIGHT)], '', [('✻ ', LEAD), ('Waiting for 4 agents', LEAD), (' 12m 40s · esc to stop', GREY)]]
INBOX = [('› which letters of this week need an answer from me?', BRIGHT), '', ('Three. The bank wants a signature by Friday, the rest', BRIGHT), ('can wait until January.', BRIGHT)]
TRAVEL = [('› trains to Lisbon in the first week of March', BRIGHT), '', ('There is one a day with a single change. It leaves at', BRIGHT), ('07:12 and takes 21 hours.', BRIGHT)]
def prompt(s, x, y, w, on):
    s.rule(x + 1, y, w - 2, GREY); s.put(x + 2, y + 1, '› ', DIM); s.rule(x + 1, y + 2, w - 2, GREY)
    if on: s.over.append(f'<rect x="{(x+4)*CW}" y="{(y+1)*CH+2}" width="{CW}" height="{CH-3}" fill="#c8c8c8"/>')

def window(kind, H):
    day = the_day(); s = Screen(W, H); h = H - 2
    bar(s, kind, day); side(s, kind, day, h)
    s.box(32, 1, 66, h, pane_title('working', 'claude', 'factory', AM, True), focused=True); content(s, 34, 3, 63, FACTORY); prompt(s, 32, h - 3, 66, True)
    top = h // 2
    for y, hh, name, text in ((1, top, 'inbox', INBOX), (1 + top, h - top, 'travel', TRAVEL)):
        s.box(98, y, 62, hh, pane_title('idle', 'claude', name, '~')); content(s, 100, y + 2, 59, text); prompt(s, 98, y + hh - 4, 62, False)
    x = W - 3; s.put(x, H - 1, ' ϟ ', mix(GREY, LEAD, .35))
    for t, st in ((' ● 1 done ', 'done'), (' ▲ 1 blocked ', 'blocked')):
        x -= len(t) + 1; s.wash(x, H - 1, len(t), 1, mix(BLACK, STATE[st], .25)); s.put(x, H - 1, t, STATE[st])
    return s

def strip(kind, day, marks=(), h=None, sel=None, typed=None):
    """The list of the sidebar alone, without the fixed entries."""
    lines = LINES[kind](day, 30, sel, typed or '')
    top = 1 if typed is not None else 0
    s = Screen(32, max(h or 0, len(lines) + 2 + top))
    s.box(0, 0, 32, s.h, [('overview', LEAD if sel else DIM, bool(sel))], focused=bool(sel))
    if typed is not None: typing(s, 1, 1, 30, typed, 'type to search')
    draw(s, 1, 1 + top, 30, lines, sel); dashed(s, 1, 1 + top, 30, lines, marks)
    return s

def palette():
    s = Screen(62, 12)
    s.ground(0, 0, 62, 12); s.box(0, 0, 62, 12, [('palette', LEAD, True)], focused=True)
    typing(s, 1, 1, 60, 'shop', '')
    s.wash(1, 3, 60)
    s.segs(2, 3, [('project  ', BLUE), ('shop', BRIGHT, True), ('  1 tab, 3 panes', DIM)]); s.put(48, 3, '▲ 1 blocked', AMBER)
    for i, (n, a, st, r) in enumerate((('e2e', 'codex', 'blocked', 'shop · tab 1'), ('checkout', 'claude', 'done', 'shop · tab 1'), ('pr-digest', 'claude', 'working', 'home · tab 2'))):
        s.segs(2, 4 + i, [('pane     ', GREY), Logo(a, st), (n, BRIGHT if st in WAITS else NAME), ('  ' + r, DIM)])
    s.segs(2, 7, [('session  ', GREY), ('round the discount once', NAME), ('  shop, yesterday', DIM)])
    return s
