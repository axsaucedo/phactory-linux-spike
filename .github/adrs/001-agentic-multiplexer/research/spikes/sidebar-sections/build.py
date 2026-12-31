#!/usr/bin/env python3
"""Writes mockups.html, one page with nothing loaded from anywhere: python3 build.py"""
from pathlib import Path
from cells import DEFS
import scenes as S

CSS = '''
:root{color-scheme:dark;--bg:#0f1115;--fg:#e6e6e6;--dim:#9aa0aa;--line:#2a2e37;--panel:#171a21;--on:#a870ff}
*{box-sizing:border-box}html{scroll-padding-top:60px}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.55 -apple-system,system-ui,sans-serif}
header{position:sticky;top:0;background:var(--bg);border-bottom:1px solid var(--line);padding:10px 20px;display:flex;gap:8px 14px;align-items:center;z-index:9}
header b{font-size:16px;margin-right:8px}header a{color:var(--fg);text-decoration:none;border:1px solid var(--line);border-radius:6px;padding:3px 10px}header a.pick{border-color:var(--on)}
main{padding:0 22px 80px;width:1600px}section{padding-top:8px}h2{margin:36px 0 4px;font-size:25px}h3{margin:44px 0 4px;font-size:19px}h4{margin:26px 0 8px;font-size:15px;color:var(--dim);font-weight:600}
p{max-width:920px;margin:6px 0}p.cap{font-size:15.5px;margin:4px 0 14px}.dim{color:var(--dim)}
.tag{display:inline-block;margin-left:10px;padding:1px 9px;border-radius:9px;border:1px solid var(--on);color:#cdb2ff;font-size:12.5px;font-weight:600;vertical-align:2px}
.row{display:flex;gap:20px;align-items:flex-start}.row>div>p{font-size:14px;color:var(--dim);margin:8px 0 0;line-height:1.45}.row>div>p b{color:var(--fg)}
.scr{position:relative;background:#000;border-radius:8px;overflow:hidden;box-shadow:0 0 0 1px var(--line);font:13px/17px Menlo,"DejaVu Sans Mono",monospace;letter-spacing:.173px;flex:none}
.lay,.lay svg{position:absolute;inset:0}.lay i{position:absolute;font-style:normal;white-space:pre;height:17px}.lay.dim{opacity:.36}
table{border-collapse:collapse;margin:10px 0 6px;font-size:14.5px}td,th{border-bottom:1px solid var(--line);padding:7px 18px 7px 0;text-align:left;vertical-align:top}th{color:var(--dim);font-weight:600}td.n{text-align:right}
code{font:13px Menlo,monospace;color:#cdb2ff}ol li,ul li{max-width:900px;margin:5px 0}.pickbox{border:1px solid var(--on);background:var(--panel);border-radius:10px;padding:12px 20px 14px;margin:16px 0;max-width:1280px}
'''
o = []
def h(s): o.append(s)
def row(*cells): h('<div class=row>' + ''.join(f'<div style="width:{s.w*8}px">{s.html()}<p>{t}</p></div>' for s, t in cells) + '</div>')
def big(s, narrow=None): h('<div class=row>' + s.html() + (f'<div style="width:176px">{narrow.html()}<p>The same at 22 cells.</p></div>' if narrow else '') + '</div>')

TOPS = {}
def variant(kind, title, caption, strips, tag=''):
    h(f'<h3>{title}{tag}</h3><p class=cap>{caption}</p>')
    big(S.window(kind), S.strip(kind, 22))
    h('<h4>How the selection moves</h4>')
    row(*strips)

h('<section id=side><h2>1. The sidebar with three zones</h2><p>The same day in every picture: 3 tabs, 6 agents and an editor. One agent asks you something, one failed, one has finished, two work and one is idle. The window has 160 by 45 cells, the sidebar 32. Of 5 automations one is late and one runs now.</p>')
h('<p class=dim>Keys that stay as they are in all three: <code>C-a g</code> opens the sidebar and goes into it, <code>C-h</code> and <code>C-l</code> go in and out, <code>j</code> and <code>k</code> move, typing filters, Enter goes there, Escape leaves. One is new in all three: <code>C-j</code> and <code>C-k</code> jump from zone to zone. They do nothing in the sidebar today while nothing is typed.</p>')
REC = '<span class=tag>recommended</span>'
variant('a', 'A. Plain lines', 'The fixed entries are rows like all the others: 3 at the top, 2 at the bottom, with a thin line between them and the tabs. There is nothing new to learn, because j, k, Enter and the filter work on them as they do on a pane. It costs 7 rows of the list.', [
    (S.strip('a', 32, 'checkout'), '<b>C-h</b> from the leftmost pane. As today, the pane in front is selected.'),
    (S.strip('a', 32, 'Automations'), '<b>C-k</b> goes to the zone above, then <b>j</b> and <b>k</b> as usual. <b>k</b> from checkout gets there too. Enter opens the automations.'),
    (S.strip('a', 32, 'Settings'), '<b>C-j</b> goes to the zone below, here from the tabs to the bottom one. Enter opens the settings.'),
    (S.strip('a', 32, 'Settings', typed='se'), 'Typing <b>se</b> filters all three zones, and what fits is one list. So <b>se</b> and Enter opens the settings.'),
], REC)
variant('b', 'B. A strip of icons, and a foot on the line', 'The entries are 4 icons on the row where you type: New, Automations, Waiting and Projects, 2 of them with a count. The foot sits on the bottom line of the box. It costs 1 row, but the icons have to be learned, and in an earlier round you said a compact strip does not look good.', [
    (S.strip('b', 32, 'checkout'), '<b>C-h</b> from the leftmost pane, as today.'),
    (S.strip('b', 32, 'Automations'), '<b>C-k</b> goes to the strip, then left and right move. The selected icon says its name and pushes the others along.'),
    (S.strip('b', 32, 'Settings'), '<b>C-j</b> goes to the foot. Left and right move there too.'),
    (S.strip('b', 32, 'e2e', typed='e2'), 'Typing takes the place of the strip. The filter finds panes only, since an icon has no text to match.'),
])
variant('c', 'C. Sections with headings', 'Like the Copilot app: the fixed entries, then Waiting, then Tabs, each with a heading that Enter folds. Waiting gathers who needs you from all tabs, with what each one says. It costs the most rows, and those agents are in the list twice.', [
    (S.strip('c', 32, 'checkout'), '<b>C-h</b> from the leftmost pane, as today. What an agent says is only under Waiting.'),
    (S.strip('c', 32, 'w-e2e'), '<b>C-k</b> goes one section up, here to the first that waits. Enter goes to its pane.'),
    (S.strip('c', 32, 'Automations'), '<b>C-k</b> again goes to the fixed entries.'),
    (S.strip('c', 32, 'Settings'), '<b>C-j</b> goes down section by section. Settings and Keys share the last row.'),
])
S.strip('today', 32); S.strip('today', 22)
u = S.USED
def cost(k, name, what):
    base, (n, room), (n2, room2) = u['today', 32][1], u[k, 32], u[k, 22]
    return f'<tr><td>{name}</td><td class=n>{room}</td><td class=n>{n} of {room}</td><td class=n>{n2} of {room2}</td><td>{what}</td></tr>'
h('<h3>What each costs in rows</h3><p>A window of 45 rows leaves the sidebar 41 inside its line. Today one of them is for typing and 40 are for the list.</p><table><tr><th></th><th>rows for what moves</th><th>this day needs, at 32</th><th>at 22</th><th>what loses space</th></tr>')
h(cost('today', 'Today', 'Nothing.'))
h(cost('a', 'A. Plain lines', 'The last 7 rows of the list. The lowest tabs scroll out of view first, as today. The fixed rows never scroll.'))
h(cost('b', 'B. Strip', 'One row, the blank one under the strip.'))
h(cost('c', 'C. Sections', 'The 2 rows of the foot always. The fixed entries, headings and Waiting take their rows from the same list and scroll with it, so the tabs start at row %d.' % 14))
h('</table><p class=dim>At 22 cells the 2 counts of the Automations row become one number, for what is late or runs now, in the colour of the more urgent. Names of up to 11 letters still fit beside a time.</p>')
h('<p class=dim>The small icons are drawn as pictures, the way the logos of the tools are. A terminal without pictures needs one letter for each, and no emoji: one in the sidebar moved a whole row on 24 December.</p></section>')

h('<section id=auto><h2>2. The Automations view</h2><p>5 automations: deps-check is overdue, flaky-tests failed, pr-digest runs now, dep-updates had nothing to do and inbox-notes is paused. The words for schedules and outcomes are those of <code>ph auto</code> as it is being built.</p>')
h('<p>A run that had nothing to do is a hollow grey ring with grey words. A failed one is a red cross with red words. So the two differ in shape, in colour and in text. Amber is for what needs you: overdue, missed, and blocked-on-owner.</p>')
h('<p class=dim>Letters are keys here, not a filter: <code>r</code> run now, <code>p</code> pause or go on, <code>e</code> edit, <code>n</code> new. <code>/</code> starts the filter, as in <code>ph view</code> and in copy mode. This differs from the overview, where typing filters at once.</p>')
h('<h3>A. In the sidebar</h3><p class=cap>The list takes the place of the tabs between the fixed rows, and Escape brings them back. Your panes stay in full view. At 32 cells there is no room for the schedule, and nothing-to-do is cut to nothing. Also, there is no sidebar at all in a window under 110 columns.</p>')
big(S.auto_side('list'))
h('<h4>Enter on flaky-tests: its runs. Enter on a run: its log over the window</h4>')
row((S.auto_side('runs'), 'The runs of one, the latest first, in the same place.'), (S.auto_side('log'), 'The log of a run that has ended opens as a page in <code>ph view</code>. This is the same in all three variants.'))
h(f'<h3>B. In a popup, like the overview{REC}</h3><p class=cap>The list is at the left, and what is known of the selected one at the right, as in <code>C-a w</code>. It has room for the schedule, the prompt, the commands and the end of the last run, and it works without the sidebar. It covers your panes while it is open.</p>')
big(S.auto_popup('list'))
h('<h4>Enter on flaky-tests: its runs, with the log of the selected one beside them. <code>o</code> resumes the session of the run with <code>ph open</code></h4>')
big(S.auto_popup('runs'))
h('<h3>C. In a tab of its own</h3><p class=cap>One table with a column for each thing, the runs under it and the log beside them. It shows the most at once and can stay open. It takes a place in the tab bar, next to the tab auto where the runs are, and it is a new full-screen program to build and keep.</p>')
big(S.auto_tab())
h('<h3>The same in every variant</h3>')
row((S.new_auto(), '<b>n</b> opens the quick prompt with 2 more lines, when and name. What it understood of the schedule is shown in green as you type. Enter runs <code>ph auto add flaky-tests --when hourly --agent codex -c ~/work/shop PROMPT</code>. <b>e</b> opens the same box, filled in, and runs <code>ph auto edit</code>.'),
    (S.live_run(), '<b>Enter</b> on a run that still goes on, here pr-digest, goes to its pane in the tab auto. It is an ordinary pane: you can type into it, zoom it or move it.'))
h('</section>')

h('<section id=set><h2>3. The Settings view</h2><p>These are all the settings ph has today: the 12 of <code>ph look</code> and the 4 of <code>ph notify</code>, and the way to the list of keys. A change shows at once, as it does when you type the command.</p>')
h(f'<h3>A. A list to move through{REC}</h3><p class=cap>Every setting is a row with its value, what it does and the command that Enter runs. Enter takes the next value, left and right go back and on. It is one more view to build, on the popup and the rows of the overview.</p>')
big(S.settings_list())
h('<h3>B. The palette, with only settings</h3><p class=cap>Settings opens the palette with "&gt; look" typed, and every value is a command of its own. It needs little new code, only more rows in the palette, and you can find a setting there at any time. But it is 28 rows for 11 settings, the width has no row and notifications are a second search, and it closes after each change.</p>')
big(S.settings_palette())
h('</section>')

h('''<section id=else><h2>4. What else could sit in the fixed zones</h2><table><tr><th>entry</th><th>for</th><th>against</th><th>where</th></tr>
<tr><td>New</td><td>It is the start of most work, and it shows the quick prompt to someone who does not know <code>C-Space</code>.</td><td>You have the key in your fingers.</td><td><b>top</b></td></tr>
<tr><td>Automations</td><td>It has a count that changes while you do something else. Nothing else in ph shows it.</td><td>None, once <code>ph auto</code> is there.</td><td><b>top</b></td></tr>
<tr><td>Projects</td><td>The picker has no key of its own: today it is <code>C-t</code> inside the palette, or <code>cdp</code> in a shell.</td><td>It has no count, so it only saves a key.</td><td><b>top</b></td></tr>
<tr><td>Waiting</td><td>It gathers who needs you from all tabs, and you are not happy with <code>C-a N</code>.</td><td>The tree shows them already, first in each tab, and the bottom row counts them.</td><td>palette, with <code>C-a w</code></td></tr>
<tr><td>Sessions</td><td>Past work is one step away.</td><td>The palette opens on exactly this list.</td><td>palette</td></tr>
<tr><td>Review</td><td>Your open decisions would have a count.</td><td>It is a page of this repository and not a part of ph. Another project has none.</td><td>not in ph</td></tr>
<tr><td>Settings</td><td>You asked for it at the bottom. No key leads to the settings today.</td><td>You will use it rarely.</td><td><b>bottom</b></td></tr>
<tr><td>Keys</td><td>It is the help, and help should be in sight.</td><td><code>C-a ?</code> does the same.</td><td><b>bottom</b></td></tr></table>
<p>So 3 at the top and 2 at the bottom. An entry earns a fixed row if it has a count that changes by itself, or if no key leads to it. New is the one exception, because everything starts there. The rest stay in the palette, where they cost no row.</p></section>''')

h('''<section id=pick><h2>5. My recommendation</h2><div class=pickbox><p><b>The sidebar with plain lines (1A), automations in a popup (2B) and settings as a list in the same popup (3A).</b></p>
<p>Plain lines cost 7 rows, and this day still fits. In return there is nothing new to learn: the same keys and the same filter work on every row. The popup has the room that a schedule, an outcome and a log need, it works in a narrow window and with the sidebar closed, and it is how the overview works already. Settings in the same popup means one kind of view for both, and each row teaches its command.</p></div>
<p>What it takes, in rough order:</p><ol>
<li><b>Fixed rows in the sidebar.</b> <code>list.rs</code> selects by pane today. It has to select a row that is either a pane or an entry. Then come the two zones that do not scroll, <code>C-j</code> and <code>C-k</code>, and the filter over the entries. The light that glides to the selected row works as it is, since it only gets a row number.</li>
<li><b>New, Projects and Keys.</b> They only press what exists: the quick prompt, the project picker and the palette on its keys.</li>
<li><b>The automations popup.</b> The box, the split, the scrolling, the filter and the end of a screen beside the list are those of the overview. New are the rows, the letters as keys, and the step into the runs. It needs <code>ph auto</code> merged first. The log opens in <code>ph view</code>.</li>
<li><b>The settings popup.</b> The same box without the split. The rows come from the two tables of settings that <code>ph look</code> and <code>ph notify</code> print, so a new setting appears by itself.</li>
<li><b>A schedule in the quick prompt.</b> 2 more lines in its box. Until then <code>n</code> can open an editor on a new file.</li>
<li><b>The icons.</b> 5 more pictures beside the logos, and a letter for each where there are none.</li></ol>
<p>The first two are useful alone. If the 7 rows bother you, Keys can share the row of Settings and the two thin lines can go, which leaves 4.</p>
<p class=dim>Three things to decide: whether you want 3 fixed entries at the top or fewer, whether letters may be keys in the automations view, and which key opens it. <code>C-a a</code> is free.</p></section>''')

page = f'''<!doctype html><html lang=en><meta charset=utf-8><title>phactory: a sidebar with three zones</title><style>{CSS}</style>{DEFS}
<header><b>phactory: a sidebar with three zones</b><a href="#side">1 sidebar</a><a href="#auto">2 automations</a><a href="#set">3 settings</a><a href="#else">4 what else</a><a class=pick href="#pick">5 recommendation</a></header>
<main>{"".join(o)}</main></html>'''
for bad in '\u2013\u2014\u2018\u2019\u201c\u201d': assert bad not in page, f'{bad!r} is in the text'
Path(__file__).with_name('mockups.html').write_text(page)
print(u, len(page) // 1024, 'KB')
