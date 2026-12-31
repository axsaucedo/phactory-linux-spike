"""The scenes of the mockups: one invented working day, in every variant the same."""
from cells import *

AMBER, GREEN, RED, WORK = STATE['blocked'], STATE['done'], STATE['error'], STATE['working']
HEADC = LEAD
W, H = 160, 45
NOW = '09:12'

# ---- the tree, as list::lines makes it ----

TABS = [('shop', True), ('docs', False), ('auto', False)]
# tab, depth, agent, state, name, folder if it differs, age, words, in front
ROWS = [
    (0, 0, 'claude', 'working', 'checkout', '', '4m', 'Update src/cart.rs', True),
    (0, 1, 'codex', 'blocked', 'e2e', '', '2m', 'permission: make test-e2e', False),
    (0, 0, '', 'none', 'nvim', '', '', '', False),
    (1, 0, 'codex', 'error', 'api-ref', '', '9m', 'login expired', False),
    (1, 0, 'claude', 'done', 'guide', '', '6m', 'docs/setup.md is written', False),
    (1, 0, 'copilot', 'idle', 'links', '', '1h', '', False),
    (2, 0, 'claude', 'working', 'pr-digest', '', '12m', 'reads 7 pull requests', False),
]
WAITS = ('blocked', 'error', 'done')

def cut(s, w): return s if len(s) <= w else s[:max(w - 1, 0)].rstrip() + '…'
def wrap(s, w, most):
    out = []
    for word in s.split():
        if out and len(out[-1]) + 1 + len(word) <= w: out[-1] += ' ' + word
        else: out.append(word)
    return [cut(l, w) for l in out[:most - 1] + ([' '.join(out[most - 1:])] if len(out) >= most else [])]

class L:
    """A line of a list: what is in it, at its right, and what a key on it means."""
    def __init__(self, text=(), right=(), tag=None, front=False): self.text, self.right, self.tag, self.front = list(text), list(right), tag, front

def tree(w, sel=None, words=True, typed=''):
    out = []
    for t, (name, front) in enumerate(TABS):
        mine = [r for r in ROWS if r[0] == t and typed in r[4]]
        if not mine: continue
        if out: out.append(L())
        out.append(L([(f' {t+1} {name}', HEADC if front else DIM, True)]))
        for _, depth, agent, state, n, folder, age, says, infront in mine:
            waits, step = state in WAITS, '  ' * depth
            on = infront or waits or sel == n
            sign = [Logo(agent, state)] if agent else [('  ',)]
            out.append(L([('  ' + step,), *sign, (n, BRIGHT if on else DIM)], [(age, ink(state) if waits else GREY)] if age else [], n, infront))
            if words and says:
                for l in wrap(says, w - 5 - len(step), 3 if waits else 1):
                    out.append(L([('    ' + step + l, BRIGHT if waits else DIM)], tag=n, front=infront))
    return out

def draw(s, x, y, w, lines, sel=None):
    for i, l in enumerate(lines):
        if l.tag and (l.tag == sel or l.front):
            if i == 0 or lines[i - 1].tag != l.tag:
                n = sum(1 for m in lines[i:] if m.tag == l.tag)
                s.wash(x, y + i, w, n, SELECTED if l.tag == sel else FRONT)
        right = sum(width(r[0] if isinstance(r, tuple) else r) for r in l.right)
        end = x + w - (right + 2 if right else 1)
        at = x
        for t in l.text:
            t = t if isinstance(t, tuple) else (t,)
            c = BRIGHT if l.tag and l.tag == sel and len(t) > 1 and t[1] == DIM else (t[1] if len(t) > 1 else BRIGHT)
            v = t[0] if isinstance(t[0], (Logo, Icon)) else cut(t[0], end - at)
            at = s.put(at, y + i, v, c, len(t) > 2 and t[2], end)
        if right: s.segs(x + w - 1 - right, y + i, [(r[0], DIM if l.tag and l.tag == sel and r[1] == GREY else r[1]) for r in l.right], x + w - 1)

def typing(s, x, y, w, typed, hint, cursor=True):
    e = s.put(x + 1, y, '› ', HEADC, True)
    s.put(e, y, cut(typed or hint, w - 4), BRIGHT if typed else GREY)
    if cursor: s.over.append(f'<rect x="{(e+len(typed))*CW}" y="{y*CH+2}" width="1.6" height="{CH-4}" fill="#e6e6e6"/>')

def fixed(name, icon, w, sel, right=()):
    on = sel == name
    return L([(' ',), Icon(icon, LEAD if not on else BRIGHT), (' ' + name, BRIGHT if on else NAME)], right, name)

def counts(w): return [('2', AMBER)] if w < 28 else [('1 late', AMBER), (' 1 now', WORK)]

def shift(lines, sel, h):
    """As list::scroll: the selected one in view with its tab's name."""
    at = [i for i, l in enumerate(lines) if l.tag == sel]
    return max(0, at[-1] + 1 - h) if at else 0

USED = {}
def side(s, kind, x, y, w, h, sel=None, typed='', middle=None, title='overview'):
    """The sidebar in one of the three ways. `sel`: who has the selection, if it has the keys."""
    focus = sel is not None
    foot = ()
    ix, iy, iw, ih = x + 1, y + 1, w - 2, h - 2
    if kind == 'b':
        on = lambda n: BRIGHT if sel == n else DIM
        foot = [Icon('settings', on('Settings')), ' ' if w < 28 else (' Settings ', on('Settings')), (' ',), Icon('keys', on('Keys'))] + ([] if w < 28 else [(' Keys', on('Keys'))])
    s.box(x, y, w, h, [(title, DIM if not focus else HEADC, focus)], focused=focus, foot=foot)
    if kind == 'b' and focus and sel in ('Settings', 'Keys'):
        s.wash(x + 2 + (0 if sel == 'Settings' else 13), y + h - 1, 13 if sel == 'Settings' else 9)
    if kind == 'today':
        if focus: typing(s, ix, iy, iw, typed, 'type to search')
        body = tree(iw, sel, typed=typed)
        USED[kind, w] = (len(body), ih - 1)
        return draw(s, ix, iy + 1, iw, body, sel)
    if kind == 'a':
        top = [fixed('New', 'new', iw, sel), fixed('Automations', 'auto', iw, sel, counts(w)), fixed('Projects', 'projects', iw, sel)]
        end = [fixed('Settings', 'settings', iw, sel), fixed('Keys', 'keys', iw, sel)]
        if typed:  # one list of all that fits, under the line he types in
            top, end = [l for l in top + end if typed in l.tag.lower()], []
        if middle is not None: top[1].front = True
        if focus: typing(s, ix, iy, iw, typed, 'type to search' if middle is None else '/ to filter', middle is None)
        draw(s, ix, iy + 1, iw, top, sel)
        y0 = iy + 1 + len(top)
        if top and not typed: s.rule(ix + 1, y0, iw - 2); y0 += 1
        room = iy + ih - y0 - (len(end) + 1 if end else 0)
        body = middle if middle is not None else tree(iw, sel, typed=typed)
        USED[kind, w] = (len(body), room)
        o = shift(body, sel, room)
        draw(s, ix, y0, iw, body[o:o + room], sel)
        if end:
            if middle is not None:
                keys_line(s, ix + 1, iy + ih - len(end) - 2, (('enter', 'read it'), ('esc', 'back')) if title == 'flaky-tests' else (('r', 'run'), ('p', 'pause'), ('e', 'edit'), ('n', 'new')), ix + iw + 2, 1)
            s.rule(ix + 1, iy + ih - len(end) - 1, iw - 2)
            draw(s, ix, iy + ih - len(end), iw, end, sel)
    if kind == 'b':
        if typed: typing(s, ix, iy, iw, typed, '')
        else:
            at = ix + 1
            for name, icon, n in (('New', 'new', ()), ('Automations', 'auto', (('2', AMBER),)), ('Waiting', 'waiting', (('3', AMBER),)), ('Projects', 'projects', ())):
                on = sel == name
                label = ([(' ' + name, BRIGHT, True)] if on and w > 28 else []) + [(' ',), *n] if (on and w > 28) or n else []
                wide = 2 + sum(width(q[0]) for q in label)
                if on: s.wash(at - 1, iy, wide + 2)
                s.put(at, iy, Icon(icon, BRIGHT if on else LEAD))
                s.segs(at + 2, iy, label, ix + iw)
                at += wide + (2 if w > 28 and sel not in ('New', 'Automations', 'Waiting', 'Projects') else 1)
                assert at <= ix + iw + 1, 'the strip is too wide'
        room = ih - 2
        body = tree(iw, sel, typed=typed)
        USED[kind, w] = (len(body), room)
        draw(s, ix, iy + 2, iw, body[:room], sel)
    if kind == 'c':
        if focus: typing(s, ix, iy, iw, typed, 'type to search')
        head = lambda n, c=(): L([(' ▾ ', GREY), (n, DIM, True)], c, n)
        wait = []
        for _, _, agent, state, n, _, age, says, _ in sorted((r for r in ROWS if r[3] in WAITS), key=lambda r: WAITS.index(r[3])):
            wait += [L([('  ',), Logo(agent, state), (n, BRIGHT)], [(age, ink(state))], 'w-' + n), L([('    ' + cut(says, iw - 5), BRIGHT)], tag='w-' + n)]
        body = [fixed('New', 'new', iw, sel), fixed('Automations', 'auto', iw, sel, counts(w)), fixed('Projects', 'projects', iw, sel), L(),
                head('Waiting', [('3', AMBER)]), *wait, L(), head('Tabs', [('3', GREY)]), *[l for l in tree(iw, sel, words=False)]]
        if typed: body = [l for l in body if l.tag and typed in l.tag.lower()]
        if sel == 'Settings': s.wash(ix, iy + ih - 1, 14)
        end = [L([(' ',), Icon('settings', BRIGHT if sel == 'Settings' else LEAD), (' Settings', BRIGHT if sel == 'Settings' else NAME)], [(('? Keys' if w > 28 else '?'), BRIGHT if sel == 'Keys' else NAME)])]
        room = ih - 1 - 2
        USED[kind, w] = (len(body), room)
        draw(s, ix, iy + 1, iw, body[:room], sel)
        s.rule(ix + 1, iy + ih - 2, iw - 2)
        draw(s, ix, iy + ih - 1, iw, end, sel)

# ---- the window round it ----

def bar(s, front=0, tabs=None):
    y, base = 0, CH - 1.5
    x = s.put(1, 0, 'φactory', BRIGHT, True) + 2
    s.under.append(f'<rect x="4" y="2" width="{7*CW+8}" height="{CH-4}" rx="5" fill="#a870ff" opacity=".38" filter="url(#glow)"/>')
    line, at = '', 0
    for i, (name, marks, state) in enumerate(tabs or [('shop', [('claude', 'working'), ('codex', 'blocked')], 'blocked'), ('docs', [('codex', 'error'), ('claude', 'done'), ('copilot', 'idle')], 'error'), ('auto', [('claude', 'working')], None)]):
        a = x
        c = BRIGHT if i == front else STATE[state] if state else NAME
        x = s.put(x + 1, 0, f'{i+1} ', c if state or i == front else NUMBER, i == front)
        x = s.put(x, 0, name + ' ', c, i == front)
        for m in marks: x = s.put(x, 0, Logo(*m))
        x += 1
        l, r = a * CW, x * CW
        if i == front:
            line += f'M{at} {base}H{l-7}Q{l-1} {base} {l} {base-6}V7Q{l} 1.5 {l+6} 1.5H{r-6}Q{r} 1.5 {r} 7V{base-6}Q{r+1} {base} {r+7} {base}'
            at = r + 7
        elif state:
            s.under.append(f'<path d="M{l} {base}H{r}" stroke="url(#{state})" stroke-width="5" opacity=".5" filter="url(#glow)"/>')
            s.over.append(f'<path d="M{l} {base}H{r}" stroke="url(#{state})" stroke-width="1.6"/>')
        x += 1
    line += f'M{at} {base}H{s.w*CW}'
    s.under.append(f'<path d="{line}" fill="none" stroke="url(#turn)" stroke-width="5" opacity=".4" filter="url(#glow)"/><path d="{line}" fill="none" stroke="url(#turn)" stroke-width="1.5"/>')
    e, o = s.w * CW, (s.w - 46) * CW
    for k, c in enumerate(('#a870ff', '#00b0ff', '#ff5e87', '#5b6bd8')):
        s.under.append(f'<path d="M{o} {base}C{o+120} {base-2-k} {o+150+18*k} {3+2*k} {o+215} {6+k}S{e-60} {13-3*k} {e} {4+2.4*k}" fill="none" stroke="{c}" stroke-width="1" opacity=".5"/>')

def status(s, says=()):
    y, x = s.h - 1, s.w - 3
    s.put(x, y, ' ϟ ', mix(GREY, LEAD, .35))
    for t, st in ((' ● 1 done ', 'done'), (' ✕ 1 error ', 'error'), (' ▲ 1 blocked ', 'blocked')):
        x -= len(t) + 1
        s.wash(x, y, len(t), 1, mix(BLACK, STATE[st], .25)); s.put(x, y, t, STATE[st])
    at = 0
    for k, d in says:
        s.wash(at, y, len(k) + 2, 1, mix((16, 16, 20), LEAD, .18))
        at = s.put(s.put(at + 1, y, k) + 2, y, d, DIM) + 2

def pane_title(state, agent, name, folder, front=False):
    c = LEAD if front else DIM
    return [(FACE[state] + ' ', STATE[state]), Logo(agent, state), (state, STATE[state]), (' · ', DIM), (f'{name} · {folder}', c, front)]

ADD, DEL, TOOL = (126, 200, 126), (224, 108, 108), (150, 140, 255)
def content(s, x, y, w, rows):
    for i, r in enumerate(rows):
        s.segs(x, y + i, r if isinstance(r, list) else [r], x + w)

CHECKOUT = [('› the cart loses its discount when a line is removed', BRIGHT), '', [('● ', TOOL), ('Read src/cart.rs', BRIGHT)], ('  ⎿  212 lines', GREY), [('● ', TOOL), ('Search "fn total"', BRIGHT)], ('  ⎿  3 files', GREY), '',
    ('The total is taken before the line goes, so the discount', BRIGHT), ('is worked out on the old sum.', BRIGHT), '', [('● ', TOOL), ('Update src/cart.rs', BRIGHT)],
    ('  - let sum = self.total();', DEL), ('  - self.lines.remove(i);', DEL), ('  + self.lines.remove(i);', ADD), ('  + let sum = self.total();', ADD), ('    self.discount = rate(sum);', DIM), '', [('● ', TOOL), ('Run make test', BRIGHT)], ('  ⎿  71 passed', GREY), '',
    [('✻ ', LEAD), ('Working', LEAD), (' 4m 10s · esc to stop', GREY)]]
E2E = [[('● ', TOOL), ('Read tests/e2e/checkout.spec', BRIGHT)], ('  ⎿  88 lines', GREY), '', ('Run this command?', BRIGHT), '', ('  make test-e2e', AMBER), '', ('› 1  yes', BRIGHT), ('  2  yes, and do not ask again', DIM), ('  3  no, and say what to do', DIM)]
VIM = [[('  1 ', GREY), ('use', (180, 140, 255)), (' crate::money::Sum;', NAME)], ('  2 ', GREY), [('  3 ', GREY), ('pub struct', (180, 140, 255)), (' Cart {', NAME)], ('  4     lines: Vec<Line>,', NAME), ('  5     discount: Sum,', NAME), ('  6 }', NAME), ('  7 ', GREY), [('  8 ', GREY), ('impl', (180, 140, 255)), (' Cart {', NAME)], [('  9 ', GREY), ('    pub fn', (180, 140, 255)), (' remove(&mut self, i: usize) {', NAME)], ('~', GREY), ('~', GREY)]

def panes(s, x, focus=True):
    w = s.w - x
    a = w // 2
    s.box(x, 1, a, 43, pane_title('working', 'claude', 'checkout', 'shop', True), focused=focus)
    content(s, x + 2, 3, a - 3, CHECKOUT)
    s.rule(x + 1, 40, a - 2, GREY); s.put(x + 2, 41, '› ', DIM); s.rule(x + 1, 42, a - 2, GREY)
    if focus: s.over.append(f'<rect x="{(x+4)*CW}" y="{41*CH+2}" width="{CW}" height="{CH-3}" fill="#c8c8c8"/>')
    s.box(x + a, 1, w - a, 21, pane_title('blocked', 'codex', 'e2e', 'shop'), state='blocked')
    content(s, x + a + 2, 3, w - a - 3, E2E)
    s.box(x + a, 22, w - a, 22, [('nvim · shop', DIM)])
    content(s, x + a + 1, 23, w - a - 3, VIM)

def window(kind, w=32, sel=None, **k):
    s = Screen(W, H)
    bar(s); side(s, kind, 0, 1, w, 43, sel, **k); panes(s, w, sel is None); status(s)
    return s
def strip(kind, w=32, sel=None, **k):
    s = Screen(w, 43)
    side(s, kind, 0, 0, w, 43, sel, **k)
    return s

# ---- automations ----

# name, agent, when, last outcome, when that was, next, note
AUTOS = [
    ('deps-check', 'claude', 'every Thursday at 08:00', 'missed', 'today 08:00', 'overdue 1h', 'the Mac slept'),
    ('flaky-tests', 'codex', 'every hour, on the hour', 'failed', '12m ago', '10:00', 'exit 1'),
    ('pr-digest', 'claude', 'every day at 09:00', 'running', 'since 09:00', 'tomorrow', '12m'),
    ('dep-updates', 'codex', 'every day at 07:00', 'nothing-to-do', 'today 07:00', 'tomorrow', ''),
    ('inbox-notes', 'copilot', 'every day at 18:00', 'ok', 'Tue 18:00', 'paused', ''),
]
OUT = {'ok': ('●', GREEN, DIM), 'nothing-to-do': ('○', GREY, DIM), 'failed': ('✕', RED, RED), 'blocked-on-owner': ('▲', AMBER, AMBER), 'missed': ('◌', AMBER, AMBER), 'running': ('◐', WORK, WORK)}
RUNS = [  # of flaky-tests: start, outcome, took, id, note
    ('today 09:00', 'failed', '4 min', 'exit 1'), ('today 08:00', 'ok', '6 min', ''), ('today 07:00', 'nothing-to-do', '2 s', 'skip-if said so'),
    ('today 06:00', 'blocked-on-owner', '9 min', 'may it push?'), ('today 05:00', 'missed', '', 'the Mac slept'), ('today 04:00', 'nothing-to-do', '2 s', 'skip-if said so'), ('today 03:00', 'ok', '5 min', ''),
]
LOG = [[('● ', TOOL), ('Run make test, 20 times', BRIGHT)], ('  ⎿  19 passed, 1 failed', GREY), '', ('checkout::keeps_discount failed in round 14:', BRIGHT), ('  left:  1200', DEL), ('  right: 1080', DEL), '',
       [('● ', TOOL), ('Read tests/checkout.rs', BRIGHT)], ('  ⎿  140 lines', GREY), '', ('The test reads the clock twice. Between the two the', BRIGHT), ('discount of the hour can end. I could not make it', BRIGHT), ('fail again in 40 rounds, so I changed nothing.', BRIGHT), '', ('RESULT: failed, checkout::keeps_discount is flaky', RED)]

def says(o): return [(OUT[o][0] + ' ', OUT[o][1]), (o, OUT[o][2])]
def next_ink(n): return AMBER if n.startswith('overdue') else GREY if n == 'paused' else DIM

def auto_lines(sel, w):
    """Two lines for each: its name and how it went, then when. In the sidebar and in the popup."""
    out = []
    for name, agent, when, last, at, nxt, note in AUTOS:
        off = nxt == 'paused'
        out.append(L([('  ',), Logo(agent, 'idle'), (name, GREY if off and sel != name else BRIGHT if name == sel or last in ('failed', 'missed', 'running') else NAME)], [(OUT[last][0] + ' ', OUT[last][1]), (last if w > 30 or last != 'nothing-to-do' else 'nothing', OUT[last][2])], name))
        short = when.replace(', on the hour', '')
        out.append(L([('    ' + short, GREY if off else DIM)] if w > 30 else [('    ' + (nxt if off or nxt.startswith('overdue') else 'next ' + nxt), next_ink(nxt))], [(nxt, next_ink(nxt))] if w > 30 else (), name))
        out.append(L())
    return out[:-1]

def run_lines(sel, w):
    out = []
    for i, (at, o, took, note) in enumerate(RUNS):
        if w > 40: out.append(L([(' ' + at + '  ', BRIGHT if i + 1 == sel else NAME), *says(o)], [(took, GREY)] if took else [], i + 1))
        else: out += [L([(' ',), *says(o)], [(took, GREY)] if took else [], i + 1), L([('   ' + at, DIM)], tag=i + 1)]
    return out

def keys_line(s, x, y, pairs, end, gap=2):
    for k, d in pairs:
        x = s.put(s.put(x, y, k, PINK, True, end), y, ' ' + d, DIM, end=end) + gap

def popup(s, title, w=144, h=36, y=4):
    s.layer()
    x = (s.w - w) // 2
    s.ground(x, y, w, h); s.box(x, y, w, h, title, focused=True)
    return x + 1, y + 1, w - 2, h - 2

def about(s, x, y, w, name):
    a = next(a for a in AUTOS if a[0] == name)
    _, agent, when, last, at, nxt, note = a
    s.put(s.put(x, y, name, BRIGHT, True) + 2, y, '~/work/shop', DIM)
    rows = [('when', [(when, BRIGHT)]), ('last', says(last) + [('  ' + at + (', ' + note if note else ''), DIM)]), ('next', [(nxt, next_ink(nxt) if nxt.startswith('over') else BRIGHT)]), ('agent', [Logo(agent, 'idle'), (agent, BRIGHT)]),
            ('prompt', [('Run the tests 20 times. Name the ones that', BRIGHT)]), ('', [('fail only sometimes, and say why.', BRIGHT)]), ('skip-if', [('git diff --quiet @{1.hour.ago} HEAD', BRIGHT)]), ('file', [('~/.ph/auto/flaky-tests.conf', DIM)])]
    for i, (k, v) in enumerate(rows):
        s.put(x, y + 2 + i, k, GREY); s.segs(x + 9, y + 2 + i, v, x + w)
    return y + 2 + len(rows)

ACTS = [('enter', 'its runs', 'ph auto log flaky-tests'), ('r', 'run it now', 'ph auto run flaky-tests'), ('p', 'pause it, or go on', 'ph auto pause flaky-tests'), ('e', 'edit it', 'ph auto edit flaky-tests --when WHEN'), ('n', 'a new one', 'ph auto add NAME --when WHEN PROMPT')]
def acts(s, x, y, rows):
    for i, (k, d, c) in enumerate(rows):
        s.put(x, y + i, k, PINK, True); s.put(x + 7, y + i, d, BRIGHT); s.put(x + 28, y + i, c, GREY)

def log_view(s, x, y, w):
    content(s, x, y, w, LOG)

def auto_popup(step):
    s = window('a')
    runs = step == 'runs'
    x, y, w, h = popup(s, [('automations', LEAD, True)] + ([(' · flaky-tests', LEAD, True)] if runs else []))
    lw, rx = 52, x + 55
    s.upright(x + 53, y, h)
    typing(s, x, y, lw, '', '/ to filter', cursor=False)
    if not runs:
        draw(s, x, y + 2, lw, auto_lines('flaky-tests', lw), 'flaky-tests')
        e = about(s, rx, y, w - 56, 'flaky-tests')
        acts(s, rx, e + 1, ACTS)
        s.put(rx, e + 8, 'the end of the last run', GREY); s.rule(rx, e + 9, w - 57)
        content(s, rx, e + 10, w - 56, LOG[-5:])
        keys_line(s, x + 1, y + h - 1, [('enter', 'runs'), ('r', 'run now'), ('p', 'pause'), ('e', 'edit'), ('n', 'new')], x + lw)
    else:
        draw(s, x, y + 2, lw, run_lines(1, lw), 1)
        s.put(s.put(rx, y, 'today 09:00', BRIGHT, True) + 2, y, 'flaky-tests-20261224-0900', DIM)
        s.segs(rx, y + 1, says('failed') + [(' · 4 min · exit 1 · codex', DIM)])
        log_view(s, rx, y + 3, w - 56)
        s.segs(rx, y + h - 1, [('enter', PINK, True), (' reads it: ', DIM), ('ph view ~/.ph/auto/runs/flaky-tests-20261224-0900/log', GREY)], x + w)
        keys_line(s, x + 1, y + h - 1, [('enter', 'read it'), ('o', 'go on with it'), ('esc', 'back')], x + lw)
    return s

def auto_side(step, w=32):
    if step == 'log':
        s = window('a', w, sel=1, middle=run_lines(0, w - 2), title='flaky-tests')
        x, y, pw, h = popup(s, [('flaky-tests · today 09:00', LEAD, True)], 100, 32, 5)
        s.segs(x + 2, y + 1, says('failed') + [(' · 4 min · exit 1 · codex', DIM)])
        s.rule(x + 2, y + 2, pw - 4)
        log_view(s, x + 2, y + 4, pw - 4)
        keys_line(s, x + 2, y + h - 1, [('space', 'a page'), ('/', 'search'), ('c', 'a note'), ('q', 'leave')], x + pw)
        return s
    if step == 'runs': return strip('a', w, sel=1, middle=run_lines(0, w - 2), title='flaky-tests')
    return window('a', w, sel='flaky-tests', middle=auto_lines('flaky-tests', w - 2), title='automations')

def auto_tab():
    s = Screen(W, H)
    bar(s, 3, [('shop', [('claude', 'working'), ('codex', 'blocked')], 'blocked'), ('docs', [('codex', 'error'), ('claude', 'done'), ('copilot', 'idle')], 'error'), ('auto', [('claude', 'working')], None), ('automations', [], None)])
    side(s, 'a', 0, 1, 32, 43)
    x, w = 32, 128
    s.box(x, 1, w, 43, [('automations', LEAD, True)], focused=True)
    cols = [3, 19, 47, 66, 82, 98]
    for c, t in zip(cols, ('name', 'when', 'last run', 'at', 'next', '')): s.put(x + c, 3, t, GREY)
    s.rule(x + 2, 4, w - 4)
    for i, (name, agent, when, last, at, nxt, note) in enumerate(AUTOS):
        y, on = 5 + i, name == 'flaky-tests'
        off = nxt == 'paused'
        if on: s.wash(x + 1, y, w - 2)
        s.segs(x + 3, y, [Logo(agent, 'idle'), (name, GREY if off else BRIGHT)])
        s.put(x + cols[1], y, when, GREY if off else DIM); s.segs(x + cols[2], y, says(last)); s.put(x + cols[3], y, at, DIM); s.put(x + cols[4], y, nxt, next_ink(nxt)); s.put(x + cols[5], y, note, DIM)
    s.put(x + 3, 12, 'runs of flaky-tests', LEAD, True); s.rule(x + 2, 13, 50)
    draw(s, x + 2, 14, 50, run_lines(None, 50))
    s.upright(x + 54, 12, 30)
    s.segs(x + 57, 12, [('today 09:00  ', BRIGHT, True), *says('failed')]); s.rule(x + 57, 13, w - 60)
    log_view(s, x + 57, 15, w - 60)
    keys_line(s, x + 3, 42, [('enter', 'to its runs, then into one'), ('r', 'run now'), ('p', 'pause'), ('e', 'edit'), ('n', 'new'), ('/', 'filter'), ('q', 'leave')], x + w - 1)
    status(s)
    return s

def new_auto():
    s = Screen(92, 21)
    s.ground(0, 0, 92, 21); s.box(4, 1, 84, 18, [('quick prompt · automation', LEAD, True)], focused=True)
    s.put(s.put(8, 3, '› ', LEAD, True), 3, 'Run the tests 20 times. Name the ones that fail only')
    s.put(10, 4, 'sometimes, and say why.')
    s.rule(8, 12, 76)
    s.segs(8, 13, [('when', LEAD, True), ('   hourly', BRIGHT), ('   every hour, on the hour, next today 10:00', GREEN)])
    s.segs(8, 14, [('name', LEAD, True), ('   flaky-tests', BRIGHT)])
    s.segs(8, 15, [('agent', LEAD, True), ('  ',), Logo('codex', 'idle'), ('codex', BLUE, True), ('  in ', DIM), ('~/work/shop', BRIGHT)])
    keys_line(s, 8, 17, [('enter', 'add'), ('tab', 'next line'), ('^t', 'tool'), ('^o', 'folder'), ('esc', 'leave')], 86)
    return s

def live_run():
    s = Screen(92, 21)
    s.box(0, 0, 92, 21, pane_title('working', 'claude', 'pr-digest', 'shop', True), focused=True)
    content(s, 2, 2, 88, [('› Read the open pull requests of this repository and say which need me.', BRIGHT), '', [('● ', TOOL), ('Run gh pr list --limit 30', BRIGHT)], ('  ⎿  7 open', GREY), [('● ', TOOL), ('Run gh pr diff 412', BRIGHT)], ('  ⎿  +212 -40 in 6 files', GREY), '', ('412 changes how a discount is rounded. It has no test for a cart with one line.', BRIGHT), '', [('● ', TOOL), ('Run gh pr diff 415', BRIGHT)], '', [('✻ ', LEAD), ('Working', LEAD), (' 12m 04s · esc to stop', GREY)]])
    s.rule(1, 17, 90, GREY); s.put(2, 18, '› ', DIM); s.rule(1, 19, 90, GREY)
    s.over.append(f'<rect x="{4*CW}" y="{18*CH+2}" width="{CW}" height="{CH-3}" fill="#c8c8c8"/>')
    return s

# ---- settings ----

# name, value, what it does, the choices, the command
def look(n, v, what, choices): return (n, v, what, choices.split(), 'ph look')
def note(n, v, what, choices): return (n, v, what, choices.split(), 'ph notify')
SETTINGS = [
    ('Look', [look('theme', 'purple', 'the colours of what is in front', 'purple three ice'), look('glow', 'medium', 'the light round a line', 'off low medium high'), look('colours', 'auto', 'when they turn; auto rests them on battery when you are idle', 'off always active auto'),
              look('motion', 'on', 'whether anything moves by itself', 'off on'), look('cursor', 'sparks', 'a smear behind the cursor and sparks as you type', 'plain sparks'), look('flow', 'on', 'the waves at the right of the tab bar', 'off on'),
              look('tools', 'on', "an agent's state is the colour of its tool's logo", 'off on'), look('shader', 'on', "Ghostty's shader draws the lines and tabs, or plain cells do", 'off on')]),
    ('Layout', [look('sidebar', 'on', 'every tab and pane at the left', 'off on'), look('width', '32', 'the columns the sidebar takes, 20 to 64', ''), look('pad', '0', 'blank cells between things', '0 1 2')]),
    ('Notifications', [note('mode', 'on', 'send them, only write them down, or neither', 'log on off'), note('wait', '6', 'seconds a blocked agent waits before one is sent', ''), note('sound', 'none', 'which of them make a sound', 'none blocked all'), note('hook', 'send', "what a Claude Code hook of yours announces too", 'send skip')]),
    ('Keys', [look('direct', 'on', 'the keys without C-a, like ctrl+p', 'off on'), ('all keys', '', 'the list, to look one up or press it', [], 'ph keys')]),
]
def command(n, v, choices, c):
    if c == 'ph keys': return c
    after = str(int(v) + 1) if not choices else choices[(choices.index(v) + 1) % len(choices)]
    return f'{c} {n}={after}'

def settings_list():
    s = window('a')
    x, y, w, h = popup(s, [('settings', LEAD, True)])
    typing(s, x, y, w, '', '/ to filter', cursor=False)
    for c, t in ((18, 'now'), (34, 'what it does'), (100, 'what Enter runs')): s.put(x + c, y, t, GREY)
    at = y + 2
    for group, rows in SETTINGS:
        s.put(x + 1, at, group, LEAD if group == 'Look' else DIM, True); at += 1
        for n, v, what, choices, c in rows:
            on = n == 'glow'
            if on:
                s.wash(x, at, w, 2)
                s.segs(x + 16, at, [('‹ ', PINK, True), (v, BRIGHT, True), (' ›', PINK, True)])
                e = x + 34
                for q in choices:
                    e = s.put(e, at + 1, q, BRIGHT if q == v else DIM, q == v) + 3
            else: s.put(x + 18, at, v, BRIGHT)
            s.put(x + 3, at, n, BRIGHT if on else NAME)
            s.put(x + 34, at, what, BRIGHT if on else DIM, end=x + 99); s.put(x + 100, at, command(n, v, choices, c), BRIGHT if on else GREY)
            at += 2 if on else 1
        at += 1
    keys_line(s, x + 1, y + h - 1, [('enter', 'the next value'), ('left right', 'back and on'), ('j k', 'move'), ('/', 'filter'), ('esc', 'close')], x + w)
    return s

def settings_palette():
    s = window('a')
    x, y, w, h = popup(s, [('palette', LEAD, True)], 128, 34, 5)
    s.segs(x + 1, y, [('> ', LEAD, True), ('look', BRIGHT)]); s.over.append(f'<rect x="{(x+7)*CW}" y="{y*CH+2}" width="1.6" height="{CH-4}" fill="#e6e6e6"/>')
    s.put(x + 1, y + 1, 'enter runs it · empty the line for panes and sessions', (138, 134, 160))
    at = y + 3
    rows = [(n, q, v, c) for _, g in SETTINGS for n, v, _, ch, c in g if c == 'ph look' for q in ch]
    s.put(x + 57, y, f'{len(rows)}/{len(rows)+46}', BLUE)
    assert len(rows) <= h - 3
    for i, (n, q, v, c) in enumerate(rows):
        k = at + i
        if n == 'glow' and q == 'high':
            s.wash(x, k, 62, 1, mix((16, 14, 24), LEAD, .22)); s.put(x, k, '▌', BLUE)
        a = s.put(x + 2, k, 'ph ', DIM); a = s.put(a, k, 'look', BLUE); s.put(a, k, f' {n}={q}', BRIGHT)
        if q == v: s.put(x + 40, k, 'now', GREEN)
    s.upright(x + 63, y, h)
    r = x + 66
    s.put(r, y, 'glow', BRIGHT, True); s.put(r, y + 1, 'the light round a line', DIM)
    s.segs(r, y + 3, [('now    ', GREY), ('medium', BRIGHT)]); s.segs(r, y + 4, [('to be  ', GREY), ('high', BRIGHT)]); s.segs(r, y + 5, [('runs   ', GREY), ('ph look glow=high', BRIGHT)])
    return s
