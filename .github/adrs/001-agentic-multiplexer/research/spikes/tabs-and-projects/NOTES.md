# Tabs and projects: four structures

2026-12-25. The question is the owner's: "Maybe the answer is not to separate tabs and projects view. Let's explore." The drawings are in [structures.html](structures.html). `build.py` writes that page and this file from the same words, so change them there. `days.py` has the day and the structures, on the drawing code of `../sidebar-sections/`, and `shots.py` takes the pictures. Nothing here is built.

"You" is the owner. The numbers of rows are counted from the drawings at 32 cells. In a window of 45 rows the list has 33 rows.

## 1. One view by tab, the project as a label

The sidebar is the tab row, with more room to say things. The tab says its project if it has another name than the tab, and a pane says its own if that differs, in dim letters. A tab with 1 pane is 1 row, and if another pane opened it, it says that in place of the project.

- **The rule:** A pane belongs to the tab it is in. A project is only a word beside it.
- **A shell:** It is in its tab, like in tmux. One in `~` in a tab about a project says `~`, and that is all. If you type `cd` the word changes and the row stays where it is.
- **After a restart:** A new shell stands in the same tab and folder. Its program and its scrollback are gone. Nothing about projects has to be saved, because the word comes from the folder.
- **To keep in your head:** Where you put things: a tab and its panes. Nothing else.
- **What it takes to build:** **Small, and more code goes than comes.** Kept: the headings that close, the mark of who opened a pane, the finder, restore, the tab row, `ph new`, `ph ls`. Removed: the switch, the setting `group`, the pins with `*` and `ph look pin=`. New: the project of a tab, the word where a pane differs, one row for a tab with one pane, and a filter that also reads the project. The protocol loses the pins and the setting. The workflows o07 and o08 state the rule of today, so changing them is your decision, and 7 more set `group=tabs`.
- **Against tmux habits:** None. This is a tmux window list with names and states.
- **3 projects:** 17 rows. The tabs are the projects.
- **10 projects:** 59 rows for 10 tabs of 3 panes, and a window of 45 rows has 33. You close headings, scroll, or type a name.
- **One agent opens 11:** 11 tabs, each one row, so 25 rows with 3 other tabs. By tab as it is today it is 45. The tab row is the weak place: at 160 columns 1 of the 14 tabs does not fit.

## 2. One view by project, placement decides

The headings are projects, and the tab is a dim word on the row. inbox and travel are in `~`, and they stand with factory because their tab is about that project. 3 of the 9 tabs (sea, release and auto) are in 2 places in the list.

- **The rule:** A pane belongs to the project of its folder. Without one, it belongs to the project of the pane it was opened from, else to the main project of its tab, else to `other`.
- **A shell:** It is under the project it is in or was opened from. After `cd ~` it stays there. After `cd` into another repository it moves to that one.
- **After a restart:** A new shell in the same tab and folder. One in `~` stands under the same project only if ph saved where it was opened from. Today that is saved for panes that a command opened, not for those a key opened.
- **To keep in your head:** Tabs, projects, and the rule with 4 steps for what is in no repository. You need it whenever a pane is not where you look.
- **What it takes to build:** **Medium.** Kept: headings, pins, the tab row, the finder. Removed: the switch and the view by tab. New: ph has to save for each pane which project it was opened from, for keys too, since the pane it came from may be gone. `ph ls --json` should then say the project, or an agent sees something else than you.
- **Against tmux habits:** The list on the left is not in the order of the tabs. `M-3` is a tab, and its panes can be in 2 places on the left.
- **3 projects:** 17 rows. The same as by tab, when each tab is one project.
- **10 projects:** 59 rows, and pins and closed headings help. The order is that of the first pane of each.
- **One agent opens 11:** One heading with 12 panes, 23 rows in all. This is what the view is best at. The tab row has the same 14 tabs.

## 3. Projects own tabs

The tab row shows only the project in front, with its name before the tabs. The list has 3 levels. Tab numbers begin at 1 in each project.

- **The rule:** A pane belongs to the project whose tab it is in, whatever folder it is in.
- **A shell:** In the project whose tab it is in. What belongs nowhere is in the project `home`.
- **After a restart:** The same as today, and every tab comes back in its project. The project is saved with the tab.
- **To keep in your head:** Projects, tabs and panes, which project is in front, and that `M-3` means another tab in each project.
- **What it takes to build:** **Large.** Kept: panes, splits, headings. Changed: a tab gets a project and each project a tab in front; the tab row, `M-1..9`, `C-a n` and `p`; the saved layout, with a step for the old one; the numbers for the shader. Every command that takes a tab by its number (`focus --tab`, `close-tab`, `move-tab`, `rename-tab`, `move-pane`) needs to know of which project, and so does the protocol. `ph new` needs a rule for which project it opens in. Removed: the switch. 124 of the 223 workflows check tab numbers or counts.
- **Against tmux habits:** It is the model of tmux with several sessions. Whoever keeps everything in one session would find the tabs spread over several rows of tabs.
- **3 projects:** 20 rows, and 3 tab rows with 1 tab each.
- **10 projects:** 69 rows, and each tab row stays short. This is where it begins to pay.
- **One agent opens 11:** 25 rows. The 12 tabs are in the tab row of one project, where 1 of them does not fit either. Your other tabs are not pushed away.

## 4. Two views with a switch

What is merged today, by project, with `other` in place of a heading `~`. inbox and travel are in the tab factory but far from it in the list. 4 of the 9 tabs (sea, factory, release and auto) are in 2 places.

- **The rule:** A pane belongs to the project of its folder, or to its tab, as the switch says. In no repository it is under `other`.
- **A shell:** By project, one in a repository is under it, and one in `~` is under `other`. After `cd ~` it moves there. By tab it is in its tab.
- **After a restart:** A new shell in the same tab and folder, so under the same heading. The switch and the pins come back too. Which headings were closed does not.
- **To keep in your head:** Tabs, projects, 2 groups that are neither (`temporary` and `other`), and how the switch is set.
- **What it takes to build:** **Almost nothing,** it is merged. The group `other` is a few lines and a change in o07.
- **Against tmux habits:** As in 2 while it shows projects, none while it shows tabs. So the habit depends on the switch.
- **3 projects:** 17 rows.
- **10 projects:** 59 rows. Pins and closed headings help, but only by project.
- **One agent opens 11:** By project 23 rows, by tab 45, because there each tab with one pane takes 3.

## 5. No fifth

I drew no fifth. After drawing the four I looked at 3 more, and none is simpler than 1.

**Tabs only, who waits first.** The list would jump while you read it, and it would not have the order of the tab row. `C-n`, `C-a w` and the status line do this job already.

**Tabs under a heading for their project,** as tty7 does. No tab is ever torn in 2, and a shell stays in its tab. But it is 1 with one more level, the order is not that of the tab row, and a tab like sea has no right heading.

**Tabs only, with no word for the project.** It is 1 less a word. The word costs nothing to learn, and without it you cannot see that blog is about lantern.

## Side by side

|   | 1. By tab | 2. By project | 3. Projects own tabs | 4. Switch |
|---|---|---|---|---|
| Things to hold in your head | 2: tab, pane | 3: project, tab, pane, and a rule of 4 steps | 3: project, tab, pane, and which project is in front | 4: tab, pane, project and the switch, and 2 groups that are no project |
| Keys to a pane that needs you | 1, `C-n`. By hand 2: `M-7`, `C-l` | 1. By hand 2, with the tab number from the row | 1, and it changes the project. By hand 3: `C-a )`, `M-1`, `C-l` | 1. By hand 2, as in 1 or 2 |
| Can the tab row and the sidebar disagree | No | Yes. 3 of 9 tabs are in 2 places | Not in order, but the tab row has only 4 of the 9 tabs | By project yes, 4 of 9 tabs. By tab no |
| Where a shell lives | In its tab | Under the project it is in or was opened from | In the project whose tab it is in | Under its repository, or `other` |
| What a restart restores | Tabs, folders, agents. Shells are new | The same, if the origin of a pane is saved too | The same, and the project of each tab | The same, with the switch and pins |
| Build cost | Small: a word and one row for one pane, and the switch goes | Medium: a project saved for each pane | Large: tab numbers mean something else everywhere | Small: merged already, and `other` is a few lines |
| Rows, this day | 43 | 39 | 45 | 41 by project, 45 by tab |
| Rows, 3 and 10 projects | 17 and 59 | 17 and 59 | 20 and 69 | 17 and 59 |
| Rows, 11 opened by one | 25 | 23 | 25 | 23 by project, 45 by tab |

5 has no column, because there is none.

### What other tools do

| Tool | Its levels | Closest to | What it gave up |
|---|---|---|---|
| tmux | session, window, pane | 3, but a session is not tied to a folder | What waits in another session is out of sight. |
| Zellij | session, tab, pane | 3, with a server for each session | One view of everything. Its sessions have to ask each other who needs you. |
| herdr | session, workspace, tab, pane | 3, with workspaces in a sidebar | Simple words. A workspace is called a space on the screen, and its panes can be in any folder. |
| cmux | window, workspace, pane, surface | 1. A row of its sidebar is a place with splits, like our tab | Projects. It has no list of them, only groups you can make of workspaces. |
| tty7 | group, tab, pane | 2, but it groups whole tabs by repository | An order that is yours. A tab goes to another group when its folder changes. The rest is under Ungrouped. |
| tuios | space, session, workspace, pane | 3, with one level more | Few levels. A space is only a label on sessions. |
| Copilot app | project, session | 2, without tabs | Places. No splits, and no shell that stands somewhere. That works because it has only sessions, and each belongs to a project. |

From `kb/projects/` and `research/codebases/`, not read again for this. What is said of the Copilot app is from the brief for this spike and was not checked.

## Recommendation

Build 1 and remove the switch, although it was built today. Your tabs are already named after a piece of work, so by tab and by project show nearly the same list, and only by tab does it agree with the tab row. A shell has no identity but its place, and in 1 its place is all you need to know. The agent that opens 11 others, which began all this, is solved by the mark `← factory` and by 1 row for a tab with 1 pane. A project stays what it is good for: a word on the row, a name to type, and the finder over past sessions. You lose the pins and the default by project that you asked for, and with 10 projects open the list has to be scrolled or closed.

**The question that would change it:** When a project is spread over several tabs, do you want to see it together all the time, or is it enough to type its name? If all the time, it is 2.

## Where the facts come from

- The view by tab as merged has the folder where 1 has the project: `group_lines` in `src/core/list.rs`.
- Which pane opened another is known for commands only: `Pane::by` comes from the request's `from` or `parent` (`src/core/temp.rs`). A key sends no request.
- The workflows were counted by a search for `tab=`, `tabs=` or `active=` with a number. It says how many have to be read again, not how many would fail.
