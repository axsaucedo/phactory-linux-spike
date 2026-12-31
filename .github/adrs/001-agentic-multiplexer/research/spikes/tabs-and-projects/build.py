#!/usr/bin/env python3
"""Writes structures.html, with nothing loaded from anywhere, and NOTES.md, from one set of words: python3 build.py"""
import re
from pathlib import Path
import days as D
from cells import DEFS
old = (Path(__file__).parent.parent / 'sidebar-sections' / 'build.py').read_text()
CSS = old.split("CSS = '''")[1].split("'''")[0] + '''
.rows{display:grid;grid-template-columns:210px auto;gap:7px 14px;align-items:center;margin:8px 0 18px;font-size:13.5px;color:var(--dim)}.rows b{color:var(--fg)}.rows .scr{border-radius:4px}
.cap2{border:1px solid var(--line);background:var(--panel);border-radius:10px;padding:6px 20px 10px;margin:14px 0 18px;max-width:1280px}.cap2 td{font-size:14px;padding:6px 18px 6px 0}.cap2 td:first-child{color:var(--dim);width:170px;white-space:nowrap}.cap2 tr:last-child td{border:0}
.cmp td,.cmp th{max-width:310px}.cmp td:first-child{color:var(--dim);width:170px}.cmp code{white-space:nowrap}.row>div{flex:none}
'''
H = 58
REC = '<span class=tag>recommended</span>'
md = lambda s: re.sub(r'<b>(.*?)</b>', r'**\1**', re.sub(r'<code>(.*?)</code>', r'`\1`', s)).replace('&lt;', '<').replace('&gt;', '>')

# kind, id, title, the rule, the caption rows
FACTS = ['The rule', 'A shell', 'After a restart', 'To keep in your head', 'What it takes to build', 'Against tmux habits', '3 projects', '10 projects', 'One agent opens 11']
R = {k: [len(D.LINES[k](d, 30)) for d in (D.the_day(), D.plain(3), D.plain(10), D.eleven())] for k in D.LINES}
ROOM = 45 - 4 - D.fixed_rows('1')
gone, gone3 = (D.tabrow(k, D.eleven()).gone for k in '13')
torn2, torn4 = D.torn(D.the_day(), D.placed(D.the_day())), D.torn(D.the_day(), D.merged_key)
S = {
'1': ('One view by tab, the project as a label', [
    'A pane belongs to the tab it is in. A project is only a word beside it.',
    'It is in its tab, like in tmux. One in <code>~</code> in a tab about a project says <code>~</code>, and that is all. If you type <code>cd</code> the word changes and the row stays where it is.',
    'A new shell stands in the same tab and folder. Its program and its scrollback are gone. Nothing about projects has to be saved, because the word comes from the folder.',
    'Where you put things: a tab and its panes. Nothing else.',
    '<b>Small, and more code goes than comes.</b> Kept: the headings that close, the mark of who opened a pane, the finder, restore, the tab row, <code>ph new</code>, <code>ph ls</code>. Removed: the switch, the setting <code>group</code>, the pins with <code>*</code> and <code>ph look pin=</code>. New: the project of a tab, the word where a pane differs, one row for a tab with one pane, and a filter that also reads the project. The protocol loses the pins and the setting. The workflows o07 and o08 state the rule of today, so changing them is your decision, and 7 more set <code>group=tabs</code>.',
    'None. This is a tmux window list with names and states.',
    f'{R["1"][1]} rows. The tabs are the projects.',
    f'{R["1"][2]} rows for 10 tabs of 3 panes, and a window of 45 rows has {ROOM}. You close headings, scroll, or type a name.',
    f'11 tabs, each one row, so {R["1"][3]} rows with 3 other tabs. By tab as it is today it is {R["4t"][3]}. The tab row is the weak place: at 160 columns {gone} of the 14 tabs does not fit.']),
'2': ('One view by project, placement decides', [
    'A pane belongs to the project of its folder. Without one, it belongs to the project of the pane it was opened from, else to the main project of its tab, else to <code>other</code>.',
    'It is under the project it is in or was opened from. After <code>cd ~</code> it stays there. After <code>cd</code> into another repository it moves to that one.',
    'A new shell in the same tab and folder. One in <code>~</code> stands under the same project only if ph saved where it was opened from. Today that is saved for panes that a command opened, not for those a key opened.',
    'Tabs, projects, and the rule with 4 steps for what is in no repository. You need it whenever a pane is not where you look.',
    '<b>Medium.</b> Kept: headings, pins, the tab row, the finder. Removed: the switch and the view by tab. New: ph has to save for each pane which project it was opened from, for keys too, since the pane it came from may be gone. <code>ph ls --json</code> should then say the project, or an agent sees something else than you.',
    'The list on the left is not in the order of the tabs. <code>M-3</code> is a tab, and its panes can be in 2 places on the left.',
    f'{R["2"][1]} rows. The same as by tab, when each tab is one project.',
    f'{R["2"][2]} rows, and pins and closed headings help. The order is that of the first pane of each.',
    f'One heading with 12 panes, {R["2"][3]} rows in all. This is what the view is best at. The tab row has the same 14 tabs.']),
'3': ('Projects own tabs', [
    'A pane belongs to the project whose tab it is in, whatever folder it is in.',
    'In the project whose tab it is in. What belongs nowhere is in the project <code>home</code>.',
    'The same as today, and every tab comes back in its project. The project is saved with the tab.',
    'Projects, tabs and panes, which project is in front, and that <code>M-3</code> means another tab in each project.',
    '<b>Large.</b> Kept: panes, splits, headings. Changed: a tab gets a project and each project a tab in front; the tab row, <code>M-1..9</code>, <code>C-a n</code> and <code>p</code>; the saved layout, with a step for the old one; the numbers for the shader. Every command that takes a tab by its number (<code>focus --tab</code>, <code>close-tab</code>, <code>move-tab</code>, <code>rename-tab</code>, <code>move-pane</code>) needs to know of which project, and so does the protocol. <code>ph new</code> needs a rule for which project it opens in. Removed: the switch. 124 of the 223 workflows check tab numbers or counts.',
    'It is the model of tmux with several sessions. Whoever keeps everything in one session would find the tabs spread over several rows of tabs.',
    f'{R["3"][1]} rows, and 3 tab rows with 1 tab each.',
    f'{R["3"][2]} rows, and each tab row stays short. This is where it begins to pay.',
    f'{R["3"][3]} rows. The 12 tabs are in the tab row of one project, where {gone3} of them does not fit either. Your other tabs are not pushed away.']),
'4': ('Two views with a switch', [
    'A pane belongs to the project of its folder, or to its tab, as the switch says. In no repository it is under <code>other</code>.',
    'By project, one in a repository is under it, and one in <code>~</code> is under <code>other</code>. After <code>cd ~</code> it moves there. By tab it is in its tab.',
    'A new shell in the same tab and folder, so under the same heading. The switch and the pins come back too. Which headings were closed does not.',
    'Tabs, projects, 2 groups that are neither (<code>temporary</code> and <code>other</code>), and how the switch is set.',
    '<b>Almost nothing,</b> it is merged. The group <code>other</code> is a few lines and a change in o07.',
    'As in 2 while it shows projects, none while it shows tabs. So the habit depends on the switch.',
    f'{R["4"][1]} rows.',
    f'{R["4"][2]} rows. Pins and closed headings help, but only by project.',
    f'By project {R["4"][3]} rows, by tab {R["4t"][3]}, because there each tab with one pane takes 3.'])}
A = {  # what he sees after each: for the strips
'1': ['A tab of its own, 10, called after the folder. If you type <code>cd ~</code> there it stays tab 10.',
      '<code>ph move-pane blog 2</code>. It goes to the tab, and as that tab is lantern the word is not needed any more.',
      'You close laps. The tab sea stays with ranking, and says now which project it is. sports-app is not in the list, and <b>Projects</b> opens it again.',
      'Same tabs, same rows. Agents are back as themselves and idle. garden and nvim are shells now. The run that was cut off goes on.',
      'fuzz asks something. It says so in its own place, tab 7.'],
'2': ['Under agentic-multiplexer, with tab 10. If you type <code>cd ~</code> it has to stay there, which needs the saved origin.',
      '<code>ph move-pane blog 2</code>. Its row stays and only says tab 2. A move between tabs is hardly seen here.',
      'You close laps, and the heading sports-app goes with it. The tab sea has one pane less.',
      'The same headings. garden is a shell in <code>~</code> under <code>other</code>. inbox and travel are still with factory, since their tab is.',
      'One heading with 12 panes. fuzz rises to the top of it.'],
'3': ['A tab of this project, 5. If you type <code>cd ~</code> it stays there.',
      '<code>ph move-pane blog lantern:1</code>. It leaves this project for the other one, and is gone from your tab row.',
      'You close laps in sea. No heading goes, because sports-app never had one. It was hidden in search-api.',
      'The same projects with the same tabs. garden is an empty shell in home.',
      '12 tabs of one project. The others are not pushed off the tab row, but you do not see them there at all.'],
'4': ['Under agentic-multiplexer, with tab 10. If you type <code>cd ~</code> it moves down to <code>other</code>, although you did not move it.',
      '<code>ph move-pane blog 2</code>. As in 2, the row stays and says tab 2.',
      'You close laps, and the heading sports-app goes, unless it is pinned.',
      'The same headings. garden is a shell in <code>~</code> under <code>other</code>, beside inbox and travel.',
      'One heading with 12 panes, as in 2.']}
INTRO = {
'1': 'The sidebar is the tab row, with more room to say things. The tab says its project if it has another name than the tab, and a pane says its own if that differs, in dim letters. A tab with 1 pane is 1 row, and if another pane opened it, it says that in place of the project.',
'2': f'The headings are projects, and the tab is a dim word on the row. inbox and travel are in <code>~</code>, and they stand with factory because their tab is about that project. {torn2} of the 9 tabs (sea, release and auto) are in 2 places in the list.',
'3': 'The tab row shows only the project in front, with its name before the tabs. The list has 3 levels. Tab numbers begin at 1 in each project.',
'4': f'What is merged today, by project, with <code>other</code> in place of a heading <code>~</code>. inbox and travel are in the tab factory but far from it in the list. {torn4} of the 9 tabs (sea, factory, release and auto) are in 2 places.'}
CASES = [('A shell', '<code>C-a c</code> from factory', D.opens_shell), ('A move', 'blog goes to the tab lantern', D.moves), ('The last agent', 'of sports-app is closed', D.closes), ('A restart', '<code>ph restart</code>', D.restarts)]

o = []
h = o.append
def strips(cells): h('<div class=row>' + ''.join(f'<div style="width:{s.w*8}px">{s.html()}<p>{t}</p></div>' for s, t in cells) + '</div>')
def tabrows(rows): h('<div class=rows>' + ''.join(f'<div>{t}</div>{s.html()}' for t, s in rows) + '</div>')

def section(k):
    title, facts = S[k]
    h(f'<section id=s{k}><h2>{k}. {title}{REC if k == "1" else ""}</h2><p class=cap>{INTRO[k]}</p>')
    h(D.window(k, H).html())
    days, marks = [], []
    for _, _, f in CASES:
        d = D.the_day(); marks.append(f(d)); days.append(d)
    h('<h4>The tab row after each</h4>')
    tabrows([(f'<b>{a}</b><br>{b}', D.tabrow(k, d)) for (a, b, _), d in zip(CASES, days)] + [('<b>11 others</b><br>another day, one agent opens 11', D.tabrow(k, D.eleven()))])
    h('<h4>The list after each. A dashed box is round what to look at, and is no part of ph</h4>')
    strips([(D.strip(k, d, m), f'<b>{c[0]}.</b> {t}') for d, m, c, t in zip(days, marks, CASES, A[k])] + [(D.strip(k, D.eleven(), {'fuzz'}), f'<b>11 others.</b> {A[k][4]}')])
    if k == '1':
        h('<h4>One project, wherever it is</h4>')
        strips([(D.strip('1', D.the_day(), sel='newsletter', typed='lantern'), 'Typing <b>lantern</b> in the list leaves its tab and blog, which is in the tab release. This takes the place of a second view.')])
    if k == '3':
        d = D.the_day()
        for t in d:
            for p in t.panes: p.front = p.name == 'checkout'
        h('<h4>From one project to another</h4>')
        tabrows([('<b>Before</b>', D.tabrow('3', D.the_day())), ('<b>After</b><br><code>C-a )</code>, as in tmux', D.tabrow('3', d))])
        e = D.the_day(); e.insert(2, D.Tab('voice', [D.Pane('voice', 'claude', 'working', D.ETH, '', 'Read notes.md', 'factory')], D.ETH))
        strips([(D.strip('3', D.the_day(), sel='# shop'), '<b>The sidebar.</b> <code>C-a g</code>, then <code>j</code> to the heading shop and Enter. The tab row changes with it.'),
                (D.palette(), '<b>The palette.</b> <code>C-p</code>, then the name. A project is a line of its own over its panes.'),
                (D.strip('3', e, {'voice'}), '<b>An agent opens one elsewhere.</b> factory runs <code>ph new -n voice -c ~/code/lantern claude</code>. The new tab goes to lantern, where its folder is. Nothing moves in your tab row, so only the list says it is there. With <code>--right</code> it stays in the tab, like blog.')])
        h('<p><b>What becomes of sea.</b> It has 2 projects in it. It has to live in one of them, here search-api, and then sports-app is not a heading although an agent works there. Or it is split into 2 tabs in 2 projects, and you do not see the 2 agents beside each other any more.</p>')
    if k == '4':
        h('<h4>The other side of the switch</h4>')
        strips([(D.strip('4t', D.the_day()), 'By tab, as it is merged. It is nearly 1 already: it has the folder where 1 has the project, and a tab with 1 pane takes 2 rows and a blank.')])
    h('<div class=cap2><table>' + ''.join(f'<tr><td>{a}</td><td>{b}</td></tr>' for a, b in zip(FACTS, facts)) + '</table></div></section>')
FIVE = ['I drew no fifth. After drawing the four I looked at 3 more, and none is simpler than 1.',
    '<b>Tabs only, who waits first.</b> The list would jump while you read it, and it would not have the order of the tab row. <code>C-n</code>, <code>C-a w</code> and the status line do this job already.',
    '<b>Tabs under a heading for their project,</b> as tty7 does. No tab is ever torn in 2, and a shell stays in its tab. But it is 1 with one more level, the order is not that of the tab row, and a tab like sea has no right heading.',
    '<b>Tabs only, with no word for the project.</b> It is 1 less a word. The word costs nothing to learn, and without it you cannot see that blog is about lantern.']
CMP_HEAD = ['', '1. By tab', '2. By project', '3. Projects own tabs', '4. Switch']
CMP = [
    ['Things to hold in your head', '2: tab, pane', '3: project, tab, pane, and a rule of 4 steps', '3: project, tab, pane, and which project is in front', '4: tab, pane, project and the switch, and 2 groups that are no project'],
    ['Keys to a pane that needs you', '1, <code>C-n</code>. By hand 2: <code>M-7</code>, <code>C-l</code>', '1. By hand 2, with the tab number from the row', '1, and it changes the project. By hand 3: <code>C-a )</code>, <code>M-1</code>, <code>C-l</code>', '1. By hand 2, as in 1 or 2'],
    ['Can the tab row and the sidebar disagree', 'No', f'Yes. {torn2} of 9 tabs are in 2 places', 'Not in order, but the tab row has only 4 of the 9 tabs', f'By project yes, {torn4} of 9 tabs. By tab no'],
    ['Where a shell lives', 'In its tab', 'Under the project it is in or was opened from', 'In the project whose tab it is in', 'Under its repository, or <code>other</code>'],
    ['What a restart restores', 'Tabs, folders, agents. Shells are new', 'The same, if the origin of a pane is saved too', 'The same, and the project of each tab', 'The same, with the switch and pins'],
    ['Build cost', 'Small: a word and one row for one pane, and the switch goes', 'Medium: a project saved for each pane', 'Large: tab numbers mean something else everywhere', 'Small: merged already, and <code>other</code> is a few lines'],
    ['Rows, this day', *[str(R[k][0]) for k in '123'], f'{R["4"][0]} by project, {R["4t"][0]} by tab'],
    ['Rows, 3 and 10 projects', *[f'{R[k][1]} and {R[k][2]}' for k in '123'], f'{R["4"][1]} and {R["4"][2]}'],
    ['Rows, 11 opened by one', *[str(R[k][3]) for k in '123'], f'{R["4"][3]} by project, {R["4t"][3]} by tab']]
TOOLS_HEAD = ['Tool', 'Its levels', 'Closest to', 'What it gave up']
TOOLS = [
    ['tmux', 'session, window, pane', '3, but a session is not tied to a folder', 'What waits in another session is out of sight.'],
    ['Zellij', 'session, tab, pane', '3, with a server for each session', 'One view of everything. Its sessions have to ask each other who needs you.'],
    ['herdr', 'session, workspace, tab, pane', '3, with workspaces in a sidebar', 'Simple words. A workspace is called a space on the screen, and its panes can be in any folder.'],
    ['cmux', 'window, workspace, pane, surface', '1. A row of its sidebar is a place with splits, like our tab', 'Projects. It has no list of them, only groups you can make of workspaces.'],
    ['tty7', 'group, tab, pane', '2, but it groups whole tabs by repository', 'An order that is yours. A tab goes to another group when its folder changes. The rest is under Ungrouped.'],
    ['tuios', 'space, session, workspace, pane', '3, with one level more', 'Few levels. A space is only a label on sessions.'],
    ['Copilot app', 'project, session', '2, without tabs', 'Places. No splits, and no shell that stands somewhere. That works because it has only sessions, and each belongs to a project.']]
REC_TEXT = 'Build 1 and remove the switch, although it was built today. Your tabs are already named after a piece of work, so by tab and by project show nearly the same list, and only by tab does it agree with the tab row. A shell has no identity but its place, and in 1 its place is all you need to know. The agent that opens 11 others, which began all this, is solved by the mark <code>← factory</code> and by 1 row for a tab with 1 pane. A project stays what it is good for: a word on the row, a name to type, and the finder over past sessions. You lose the pins and the default by project that you asked for, and with 10 projects open the list has to be scrolled or closed.'
assert REC_TEXT.count('. ') + 1 <= 6
QUESTION = 'When a project is spread over several tabs, do you want to see it together all the time, or is it enough to type its name? If all the time, it is 2.'

h('<section><p class=cap>You asked whether tabs and projects should be 2 views at all. Here is one busy day in 4 structures. An example: 9 tabs, 19 panes, 16 agents. One agent is blocked and one is done. factory opened 4 agents in the tabs icons and release, and one of them, blog, works in lantern. inbox, travel and garden are in <code>~</code>. auto has 2 runs, and regex is temporary.</p>')
h(f'<p class=dim>The window is 160 by {H} cells, so that every row of the day is in view. In a window of 45 rows the list has {ROOM} rows and scrolls. What is said of a restart is what ph does today: an agent comes back as itself, any other program as a new shell in the same place and folder.</p></section>')
for k in '1234': section(k)
h('<section id=s5><h2>5. No fifth</h2>' + ''.join(f'<p>{t}</p>' for t in FIVE) + '</section>')
table = lambda head, rows, c='': f'<table class="{c}"><tr>' + ''.join(f'<th>{x}</th>' for x in head) + '</tr>' + ''.join('<tr>' + ''.join(f'<td>{x}</td>' for x in r) + '</tr>' for r in rows) + '</table>'
h('<section id=s6><h2>6. Side by side</h2>' + table(CMP_HEAD, CMP, 'cmp') + '<p class=dim>5 has no column, because there is none. Rows are those of the list at 32 cells, with nothing closed.</p>' + '<h3>What other tools do</h3>' + table(TOOLS_HEAD, TOOLS) + '<p class=dim>From the pages and studies in this repository. What is said of the Copilot app is from the question I was given, and I did not check it.</p>')
h(f'<h3>My recommendation</h3><div class=pickbox><p><b>1, one view by tab with the project as a word.</b></p><p>{REC_TEXT}</p><p><b>The question that would change it:</b> {QUESTION}</p></div></section>')

page = f'''<!doctype html><html lang=en><meta charset=utf-8><title>phactory: tabs and projects</title><style>{CSS}</style>{DEFS}
<header><b>phactory: tabs and projects</b><a class=pick href="#s1">1 by tab</a><a href="#s2">2 by project</a><a href="#s3">3 projects own tabs</a><a href="#s4">4 switch</a><a href="#s5">5 no fifth</a><a href="#s6">6 side by side</a></header>
<main>{"".join(o)}</main></html>'''
mdt = lambda head, rows: '| ' + ' | '.join(x or ' ' for x in head) + ' |\n|' + '---|' * len(head) + '\n' + ''.join('| ' + ' | '.join(md(x) for x in r) + ' |\n' for r in rows)
notes = f'''# Tabs and projects: four structures

2026-12-25. The question is the owner's: "Maybe the answer is not to separate tabs and projects view. Let's explore." The drawings are in [structures.html](structures.html). `build.py` writes that page and this file from the same words, so change them there. `days.py` has the day and the structures, on the drawing code of `../sidebar-sections/`, and `shots.py` takes the pictures. Nothing here is built.

"You" is the owner. The numbers of rows are counted from the drawings at 32 cells. In a window of 45 rows the list has {ROOM} rows.

''' + '\n'.join(f'## {k}. {S[k][0]}\n\n{md(INTRO[k])}\n\n' + ''.join(f'- **{a}:** {md(b)}\n' for a, b in zip(FACTS, S[k][1])) for k in '1234') + '\n## 5. No fifth\n\n' + '\n\n'.join(map(md, FIVE)) + '\n\n## Side by side\n\n' + mdt(CMP_HEAD, CMP) + '\n5 has no column, because there is none.\n\n### What other tools do\n\n' + mdt(TOOLS_HEAD, TOOLS) + f'''
From `kb/projects/` and `research/codebases/`, not read again for this. What is said of the Copilot app is from the brief for this spike and was not checked.

## Recommendation

{md(REC_TEXT)}

**The question that would change it:** {QUESTION}

## Where the facts come from

- The view by tab as merged has the folder where 1 has the project: `group_lines` in `src/core/list.rs`.
- Which pane opened another is known for commands only: `Pane::by` comes from the request's `from` or `parent` (`src/core/temp.rs`). A key sends no request.
- The workflows were counted by a search for `tab=`, `tabs=` or `active=` with a number. It says how many have to be read again, not how many would fail.
'''
for bad in '\u2013\u2014\u2018\u2019\u201c\u201d':
    assert bad not in page and bad not in notes, f'{bad!r} is in the text'
here = Path(__file__).parent
(here / 'structures.html').write_text(page); (here / 'NOTES.md').write_text(notes)
print(R, 'gone', gone, 'torn', torn2, torn4, 'panes', sum(len(t.panes) for t in D.the_day()), 'agents', sum(bool(p.agent) for t in D.the_day() for p in t.panes), len(page) // 1024, 'KB')
