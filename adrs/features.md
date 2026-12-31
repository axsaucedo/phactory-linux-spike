# Features

What you can do with ph today, why it is there, how, and what proves it. The other files in `adrs/` say how it is built. A change that adds, removes or changes a feature updates this file in the same change.

**Keys.** `C-a s` means ctrl+a, then s. `C-` is ctrl, `M-` is alt. `C-a ?` lists every key in ph itself.

**Proof.** Names like `d02` are workflows in `tests/workflows/`. A workflow runs the real `ph`, with stand-ins for the terminal, the agents and the editor around it.

- "Real:" says what was also tried with real Ghostty, Claude Code, Codex, Copilot or Neovim.
- "Fakes only" means a real agent, editor or terminal matters here, and no try with one is recorded.
- "Owner:" is what the owner, the person ph was first built for, said after trying it in daily work, up to 25 December 2026. Where there is none, nothing was said.
- `make shader-check` runs the Ghostty shader off screen and measures the picture. How it looks is still judged by eye.

**On this page:** [start, leave and come back](#start-leave-and-come-back), [tabs and panes](#tabs-and-panes), [move around](#move-around), [popups and zoom](#popups-and-zoom), [type and paste](#type-and-paste), [scroll, select and copy](#scroll-select-and-copy), [see what your agents do](#see-what-your-agents-do), [notifications](#notifications), [the palette and past sessions](#the-palette-and-past-sessions), [quick prompts and temporary work](#quick-prompts-and-temporary-work), [automations](#automations), [the phantom](#the-phantom), [read files and see pictures](#read-files-and-see-pictures), [the look](#the-look), [set up ph](#set-up-ph), [commands, for you and for agents](#commands-for-you-and-for-agents), [plugins](#plugins), [speed](#speed), [not built](#not-built).

## Start, leave and come back

| What you can do, and why | How | Proof |
|---|---|---|
| Start working with one command, with nothing to set up first. | `ph` | `d10`, `d01`. Real: Ghostty. |
| Leave and come back with everything still running, so closing a window loses nothing. | `C-a d` or close the window, then `ph` | `d04`, `d10`, `d21`, `w06`. Real: Ghostty. Owner: works. |
| Get your tabs, splits, zoom and focus back after a crash or a reboot. | `ph` | `w07`, `r02`, `f2c`, `z01`, `r11`. Real: the daemon killed. |
| Quit Ghostty with ph open, and lose only the turns that ran: ph comes back by itself without a window, each agent in its own conversation, and those that were in a turn are told to go on. Not when the Mac shuts down or somebody ends ph. | automatic; `ph` opens a window again | `r30`. Fakes only: not tried with a real Ghostty. |
| Lose at most about a second of that when the Mac loses its power. | by itself | `r18`: that it is forced, and how often. `r34`: a layout that is empty or cut short. Nobody: a real power cut. |
| Get them all back also when something outside of ph ended your shells first and then ph, or when a stop was cut short. | automatic | `r12`, `r11`. Not tried for real. |
| Go back to the tabs from before you lost some. ph keeps the last five such layouts. | by hand, `docs/guide.md` | `r13` |
| Get each agent back in its own conversation, or begun again if nothing was said in it yet. | automatic | `r01`, `r02`, `r04`, `r06`, `r07`, `r53`, `w07`. Real: Claude Code and Copilot. Codex was resumed for real, but not again since a fix for its second restore. |
| Get a shell in its own folder again where anything else ran, also if that worked in another one. An editor or a build doesn't come back. | automatic | `r01`, `r02`, `r03`, `r40` |
| See in a pane that was started with a command which one ran there before the restart, and run it again with Enter as the first key of your keyboard, not of another session. The pane says the program and its first word and that arguments are left out, since they can be a password. ph doesn't do it by itself. With any other key first, ph forgets it. | automatic | `r52`. Not tried for real. |
| Get an agent back with the permissions, the model and the other options it was started with (Claude Code, Codex and Copilot), so also with what it was told never to do. | automatic | `r15`, `r16`, `r44`. Fakes only. |
| Resume agents through your own profile or function. | `~/.ph/resume.conf` | `r03`. Fakes only. |
| Attach from 2 windows at once. Both show the same tab. The layout has the size of the window in use: the one that came, changed, or got a key, a click or the focus last, and when it leaves the one used before it, at once. The other shows its part of it. | `ph` in each | `d04`, `d35`, `g25`, `l12`, `l30` |
| Show one pane alone with no chrome, for the terminal's own tabs. It ends when the pane closes. | `ph attach <pane>` | `d15`, `d20`, `f4b`, `f4c` |
| Get your terminal back as it was, however the client ends. | automatic | `d11`, `l03` |
| Start afresh on purpose. Your settings and automations stay, and a run that was going on ends for good. | `ph kill-server` | `d17`, `v02`, `u09` |
| Never lose live panes to a second daemon, or a saved layout or your settings to a build that can't read them or to a slip while editing. | automatic; the first window and `~/.ph/daemon.log` say where such a file is kept | `f7`, `f8`, `d33`, `r05`, `r09` |
| Know that the daemon died, and don't take that for having left it running. | the window says it, or within 2 s that it did not answer, and `ph` exits with 1 | `r08`, `r10` |
| Have no agent stand still when the daemon hangs: each command gives up after 10 s and says to count it as not recorded. | automatic | `r36`, with a stand-in for the daemon that hangs. |
| Put a new build in the place of the one that runs and stay in your window: tabs, splits and folders come back, agents are resumed. Other programs and the scrollback go. | `make upgrade`, or `ph restart` alone | `d30`, `d31`, `d32`. Real: Ghostty, from 2 builds, that of 24 December and a later one. |
| Be told when the running daemon is from another build, so that nothing behaves oddly. | automatic | No workflow. Owner: met it on 24 December, and the message was right. |
| Use iTerm2, or a terminal without the kitty keyboard protocol. | `ph` | `i02`, `k05` and `l02` cover parts, with a test terminal. No try in iTerm2 is recorded. Its keys answer no question for now, and ph says so at the first one (`at12`). |
| Read the chrome without UTF-8. A sign says each state there. | `PH_ASCII=1`, or a locale that isn't UTF-8 | `d06` |

## Tabs and panes

| What you can do, and why | How | Proof |
|---|---|---|
| Split to the right or below, in the folder you are in now. | `C-a s`, `C-a i` | `d02`, `d12`, `w02`, `k05`. Real: Ghostty. |
| Open a tab, in the folder you are in now. | `C-a c` | `d12` |
| Close a pane and give its space to its neighbour, even if the program won't quit. | `C-a x` | `w05`, `d12`, `f1c` |
| Be told when macOS can't end the program of a pane you closed, and to save your work and restart before you open more. New terminals may hang then, in any app. | automatic: red in the bottom row, and in `ph ls`, until it is gone | `f1g`, with a daemon that may not signal its programs, and `f1h`, that a program which ended by itself never sets it off. Real: it happened once, on 24 December, before this was there. |
| Leave a shell and have its pane go, whatever status the shell ends with. | `ctrl-d` or `exit` | `f1a`, `f1b`, `f1d` |
| See why a program you started by name failed. Its pane stays, marked with an error, and says how it ended. A clean exit closes it. | `ph new <program>` | `f1a`, `f1b`, `f1d` |
| Stop a program, and leave nothing running when you stop the server. | `ctrl-c`, `ph kill-server` | `f1e` |
| Resize a pane. | `C-a` and an arrow or `h/j/k/l`, which then repeats without `C-a`; drag the border; `ph resize` | `d12` (left only), `m02`, `j05`. Test terminal only. |
| Move a pane, with its program, to a tab of its own or into another tab. | `C-a !`, `ph move-pane <pane> [<tab>]` | `f2a`, `f2c`, `j05` |
| A pane changes places with the next pane of its tab, or the one before, going round at the ends, as in tmux. It keeps its program and the focus. With the keys it goes on past the edge: into the next tab as its first pane, or into the tab before as its last; one that is alone in its tab stays. A tab that it only goes through has its panes and their sizes as before, or as somebody arranged them meanwhile; its zoom is gone. | `C-a }`, `C-a {`, `ph swap-pane <pane> [--back]` | `f2d`, `f2h`, `f2i` |
| Put the tabs in another order, or close one with all its panes. | `ph move-tab`, `ph close-tab`; a tab by its number, its name or `last` | `f2b`, `j05`, `j29` |
| Have a whole window opened and arranged in one call, such as 15 sessions after a crash: what is missing is opened, what is elsewhere is moved, nothing is closed, and doing it twice does nothing. | `ph apply FILE`, with `--dry` to see it first; mostly for agents | `j27`, `j28`. Fakes only. |
| Hide a session: it leaves the tab row and runs on. Find it in the overview under `hidden`, by project and under the session that opened it, or in the palette; visit it, and it is hidden again once you leave; or give it a tab for good. | `C-a b`, `ph hide`, `ph new --hidden`; Enter on its row, `ph focus`; `C-a b` again, `ph show` | `hd01`, `hd02`, `hd05`, `hd06`. Fakes only; the tab of a visit looked at once off screen through the shader, not in Ghostty. Owner: to review. |
| Rely on a hidden session: it asks in the sidebar and the counts as any other, it is announced when it holds up work, broke off or finished, and it is hidden again after a restart or a kill. | automatic; `"hidden": true` in `ph apply` | `hd03`, `hd04`, `hd07`. Fakes only. |
| Know a tab by a name that stays: the folder it was opened in. | automatic | `t01`, `d16`, `d12`. Owner: names stay. |
| Name a tab yourself. Type over the old name, or press Tab to edit it. | `C-a ,`, `ph rename-tab <tab> <name>` | `t01`. Owner: works. |
| See which program is in front in each pane, on its border. | automatic | `d19` |
| Know which tab is in front from the window title, and hear a bell from any pane. | automatic | `d18` |
| Resize the window and have every pane and program follow, down to a tiny one. | resize it | `d05`, `w02`, `m03` |

## Move around

| What you can do, and why | How | Proof |
|---|---|---|
| Move between panes with the keys of a common tmux setup, round at the window's edge, and through the sidebar if it is open. | `C-h/j/k/l`, or click a pane | `d12`, `d16`, `w03`, `o02`, `d08` |
| Use the same keys across Neovim's splits and ph's panes. | the same keys, after `ph setup --neovim` | `e01`, `s02`. Real: Neovim. Owner: works. |
| Go back to the pane you were in, in the same tab. | `C-\` | `e01` |
| Go back to the pane you were in before, across tabs, and further back, and forward again, as `C-o` and `C-i` in Vim. | `C-a o`, `C-a O` | `w17`, `w18`. Fakes only. |
| Move a pane to another tab, or one of its own, by pointing at it. | `m` on its row in the overview, then `j` `k`, a number or the mouse, and Enter; for the pane you are in `C-a m`, `m` | `o24`. Fakes only. |
| Put the panes of a tab in order again: columns, rows, one large, tiled, and back to how you had them. | `C-a =`, `ph layout 2 tiled` | `f2e`. Fakes only. |
| Pick a tab. | `M-1`..`M-9`, `C-a 1`..`9`, ctrl+tab, ctrl+shift+tab (Ghostty gives them to ph after `ph setup --shader`), or click it | `d12`, `w12`; a click in `p03`, with a popup open. |
| Have one session, the phantom, always a key away: open it or go to it, and with the same key back to where you were. The φ is white once it is open, and has the colour of its state while it waits for you. Your tabs keep their numbers. | click the φ, `C-a g`, `M-0`, `ph phantom`, or `ph p` | `k08`, `k09`, `k10`, `k12`, `k38`. Fakes only. |
| Make that session Claude Code itself, which runs your others: it starts them with a brief, follows them, and says how things stand when its talk begins. It knows that after a restart, a kill and a compaction too, and then says nothing until you ask or something needs you, and it names a lost login. It keeps your rules, tasks and a log in Markdown, and writes nothing outside of its folder. | nothing to set up: ph does it when you open it the first time. `ph set phantom=claude` or `off` chooses, also in `C-a S`. Its folder is `~/.ph/phantom`; `ph setup --undo phantom` leaves the notes | `k20`, `k30`, `k31`, `k41`; the real Claude Code with a scripted model in `tools/lead-eval`. Real, seen by a worker that built neither, with stand-ins as sessions: Sonnet passed L2, L4, L5, L6, L7, L8 and L11 of the acceptance page. After its last change only L8 was run again, and passed. Not seen with Sonnet: L1 and L3 (Haiku passed both before the mend). With no real model: L9, L10, L12, L13, V1 and V2. A whole night: not yet. |
| Ask it what is running and hear what is true: it reads the screens and looks into the folders, so it finds what is stuck, dead, or called done with nothing to show. It says yes at once to what your mandate covers. | ask it | Real, Sonnet, made-up sessions: 12 of them in 4 projects, 16 of 16 on a checklist (15.5 read strictly), scored by the agent that built it. Not on your real sessions. |
| Read your talk with it, and not its alarms: it says something by itself only when a session needs you, failed or stands still, several at once in one answer. What has merely ended it knows when you ask. Or have it woken at a time. | automatic. A time: say when, or a line under `## Wake` in its `tasks.md` | `k35`, `k37`; the real Claude Code with a scripted model, also after Escape (`L20`). Real, Sonnet, one morning of 10 events: 2 turns of its own. A whole day: not yet. |
| Restart or upgrade ph, or have it crash, and what was cut goes on: ph tells each session that was in a turn to look at its last step and go on, four at a time. The phantom is woken once with those that ph could not tell. What has not gone on in 10 minutes is a row in your list. | automatic | `r17`, `k43`, `k44`, `k46`, `k47`. Fakes only. |
| Have a session that stops for a restart with work left go on by itself afterwards, with the line that it left itself. | `ph then "TEXT"` | `r39`. Fakes only. |
| Have the session that restarts ph go on by itself afterwards. | `ph restart --then "TEXT"`, `make upgrade THEN="TEXT"` | `k45`. Fakes only; `make upgrade` with a text was not run. |
| See what it works on beside your talk with it: its list of tasks, always the newest, with a page for each task that you go into and back out of. A note you leave on it reaches the phantom while the page stays open. | automatic on the right of its tab, from 124 columns on beside the sidebar; arrows, `Enter`, `Backspace`, `q` to the phantom; `ph set panel=off`, also in `C-a S` | `k49`, `k53`. Fakes and the real `md-editor` in a stand-in for Ghostty: the real Claude Code has not been woken by a note. Owner: it did not come in his window; mended on 27 December, not tried by the owner yet. |
| Know what the phantom is before it uses your plan: the first time a card says what it does and with which model, and nothing runs until you press a key. Then it says who it is, names up to five projects you worked in lately, and offers to look after one. | automatic, the first time only; `Enter` starts it, `n` goes on without it, `ph set phantom=claude` brings it back | `k62`, `k63`, `k64`. A stranger that knew only the README went through it with the real Claude Code, 28 December 2026. |
| Find the phantom there when ph starts, with its agent, without opening it. | automatic; `ph set phantom=off` | `k52`, and the real Claude Code with no login, in a terminal of a script. |
| Not lose the phantom or its page by a key: neither can be closed, what ends is there again in the same talk, and the page is hidden while the window is too narrow. | automatic; `ph close phantom` starts it anew; `ph set phantom=off`, `ph set panel=off` | `k55`. The real Claude Code, 27 December 2026: `/exit`, `Ctrl-C` twice, `Ctrl-D` twice, killed at rest and in a turn, `ph close`, `ph restart`. |
| Change between that page and a map of your sessions. | `Tab` on the page, once `ph set map=COMMAND` has said what shows the map | `k50`, with a stand-in for the map. The real one was not tried. |
| Have the Phactory Floor beside the phantom in place of its tasks: cards with what waits for your answer, your accepted work, and a permission that you give or refuse by a key. It comes with ph, and nothing else can take its name. | `ph set panel=floor`, also in `C-a S`; `panel=on` brings the tasks back | `k69`, with a stand-in for the Floor. The real Floor and the real Claude Code, 28 December 2026, in a ph of their own whose keys came from a script: a forced push to a made-up repository waited on the card, a yes ran it and a no did not. From a terminal that ph does not know, the yes was refused. Not tried by the owner yet. |
| Have a program of your own there: always there, and what you send on it reaches the phantom at once. | `ph set panel=COMMAND`, with the path of the program | `k56`, with a stand-in for the board. |
| See on the Phactory Floor what became of each answer: ph has it, the phantom has read it or works on something else with so many before yours, a session has it or why not. An answer that is sent again arrives once. | the Floor shows it, from `PH_ANSWERS` | `k59`, with a stand-in for the Floor. The real one was not tried with it yet. |
| Press yes on a card and know within a minute that something came of it: the question has left its screen, or the session goes on. If nothing did, the card is back and says why, and the phantom is told once. ph never presses it again for you. | the Floor shows it, from `PH_ANSWERS` and `PH_ASKS` | `at15`, `at16`, `at21`, with stand-ins for the Floor and the agent |
| Have it always on Opus 5.6, whatever your own default model is, also after a restart. | automatic; `ph set model=ID` for another, from its next start | `k42`. Fakes only. |
| Bring back a note that the phantom spoiled, as it was at the end of any turn before. A file with a line that looks like a secret stays out, and the phantom is told which line. | automatic; `git --git-dir ~/.ph/phantom.git log -p -- rules.md` shows each version, and `git --git-dir ~/.ph/phantom.git show main~1:rules.md` prints the one before the last | `k65`, `k66`. |
| Have those notes in a private repository of yours too, so that they outlive the Mac: at most every 10 minutes, and never held up by the network. A page shows what goes there, and only your key sends it. ph refuses an address that a stranger can read, or one with a password in it, asks again before each sending, and says when it cannot tell. That it became public, or a day without success, is a row in `ph waiting`. | `ph set backup=ADDRESS`, a repository that you made, and `backup=off`. Off at first | `k67`, `k68`, `k78`, with a stand-in for all servers. GitHub was asked for real whether a stranger can read a public and a private repository. **Never sent to a real server.** |
| Bring them back on a new Mac. Only into notes that nobody has used, and only files that ph would send; what the phantom may approve is given anew. | `ph phantom restore ADDRESS` | `k74` |
| Have a mandate that says what it may say yes to, without writing one: at first only research that costs nothing. You change it in your editor, and see each yes afterwards. | automatic: `ph setup minimal`, `standard` or `full`, or the first start of the phantom; `~/.ph/mandate.md`, `~/.ph/mandate-ledger.md` | `k34`, `j30` |
| Leave for the night and have a question found that a session asked only in words: some minutes after it ended its turn without `ph done` or `ph needs`, the phantom looks at its screen, once for all that did, and says nothing if they simply finished. | say that you are leaving, or `ph set check=5`, and `check=off`; also in `C-a S`. Off at first | `k40`. Fakes only: how well a model tells a question from an end is not seen yet. |
| Keep ideas and possible work in one file, which nothing leaves without your yes: say "later: ...". | say it; `ph view ~/.ph/phantom/backlog.md` | `k36` for the file. How well it keeps it: not seen yet. |
| Find what you told it, and all that it saw, ran, told, approved and said, also after a new start. | `ph phantom log [WORD...] [--since 7d] [--json]`; your words also in `~/.ph/phantom/log.md` | `k32`. The form of Claude Code's record may change with a version. |
| Scroll the tab row, when there are too many tabs for it. The marks at its ends say how many are further on, and whether one of them waits. | swipe sideways or turn the wheel over it; click a mark for a page | `o30`, `o31`, `l19`. Owner: tried in the staging copy, names of 8 letters are reasonable. |
| Go to the agent that waits for you, questions first, then what broke off, then what is to read, and in each the longest wait first; then to the next. | `ph focus --waiting` | `w15`, `w16`, `w01`, `w09`. Fakes only. |
| Look up any key by what it does, and press it from there. | `C-a ?` | `k02`, `k04`, `k06` |
| Have another key than `C-a` before ph's own. | `ph set prefix=C-b`, or `prefix` in `C-a S` and then the key | `k07` |
| Keep every key for your programs but the ones that move. | only `C-h/j/k/l`, `C-\`, `M-1..9`, `M-0`, `C-Tab` and `C-S-Tab` work without `C-a` | `k05`, `k06` |

## Popups and zoom

| What you can do, and why | How | Proof |
|---|---|---|
| Give one pane nearly the whole tab for a moment. It floats over the others, so you see where the rest is. | `C-a z`, `ph zoom` | `z01` to `z03`, `j05`. Owner: floating is the one to keep. |
| Give a pane or a page the whole window, over the sidebar too, and put it back. | `C-a Z`, `ph zoom --full` | `z04`, `g18` |
| Run something for a moment without a tab or a split, in a pane that floats and leaves everything under it as it was. | `ph popup [CMD]`; Escape, `C-a x` or a click outside closes it | `p01` to `p06`. Owner: fine as it is. |

An editor or fzf in a popup has its own use for Escape, so there Escape goes to the program.

## Type and paste

| What you can do, and why | How | Proof |
|---|---|---|
| Send shift-enter and pastes to an agent in a split as in a bare terminal, so that a new line doesn't submit. | type or paste | `d03`, `w03`, `w04`. Real: Claude Code in Ghostty. Owner: works. |
| Paste over a slow connection, or something very long, without half of it being typed as keys. | paste | `i01`, `i02`, `i03`. Real: Claude Code and Codex, up to 2.3 MB with pauses up to 3 s. After a pause of more than 5 s the rest is still typed as keys. |
| Keep typing while a program isn't reading, and lose nothing. | type | `i04` |
| Send ph's own keys to a program. | `C-a C-a` for `C-a` | `d12` |
| Have programs pick colours that match your terminal, and get one answer to each question they ask it. | automatic | `c01`, `w11`. Test terminal only. |
| See a program's colours as in a plain terminal, in empty space too. | automatic | `d23`. Real: Neovim, the same as in Ghostty and tmux cell for cell. |
| Never see an agent's screen half drawn, or something old left on it. | automatic | `d24`, `d28`, and `d29` with emoji. Fakes only. Owner: saw one stale line on 24 December. That is still open. |
| Print a lot in view, or have a client that is stuck, without anything else slowing down. | automatic | `w14`, `w10`, `w13`, `f4a` |

## Scroll, select and copy

| What you can do, and why | How | Proof |
|---|---|---|
| Read a pane's history while new output arrives, without losing your place. | wheel; Escape, the bottom, or just typing goes back to live | `h01`, `h02`, `c04`, `m04` |
| Scroll with a trackpad so that the text follows your fingers. | swipe | `h03`. Real: Ghostty, with scroll events sent by script. Owner: scrolling is better. |
| Scroll a full-screen program that has no mouse support. | wheel, one arrow key a row | `h03` |
| Keep a long history per pane without the daemon growing for ever. | automatic, 48 MiB a pane; `PH_SCROLLBACK_BYTES` | `f3b` |
| Copy by selecting, without catching the neighbour pane and without ending up in a mode. | drag; double click a word, triple click a line | `m01`. Real: a drag in Ghostty, sent by script. Owner: works. |
| Copy from the history and stay where you were reading. Drag past the edge to select more. | scroll up, then drag | `m04` (past the top only). Real: as above. |
| Select and copy with tmux's vi keys. | `C-a [` or `C-a PageUp`, then `v`, `V`, `y` | `c02` (against real tmux), `c03`, `f5a`, `f5b`, `f5c`, `h02`. Owner: works. |
| Search the history. | `/`, `?`, `n`, `N` in copy mode | `c02`, `c03` |
| Paste what you copied anywhere on your Mac. | automatic on copy | `c05`. Real: Ghostty and the macOS clipboard. |
| Have what an editor or an agent copies on your clipboard too. A program can't read your clipboard. | automatic | `c06`. Owner: a yank in Neovim arrives. |
| Use the mouse inside programs that ask for it. | click, drag, wheel | `d08`, `m01`, `h02`, `m05` by pixels, `m07` with no button down. Fakes only. |

## See what your agents do

ph takes an agent's state from the agent itself and never guesses it from the screen. There are 6: idle, working, blocked (it asks you something), done, error and unknown.

| What you can do, and why | How | Proof |
|---|---|---|
| See which agents run in a tab and how each one is. Each is the logo of its tool in the colour of its state: grey idle, blue working, amber blocked, green done, red error, violet unknown. | look at the tab, the pane's title or any list | `d06`, `w01`, `l28`. Real: Claude Code idle, working and done; the pictures in Ghostty. Blocked, error and every Codex state: fakes only. Owner: "logos look good." |
| See the ones that need you most when a tab has more than 6. The rest are a number. | automatic | `l29` |
| Read what a blocked agent asks without going there. | the pane's title, or `ph ls` | `d06`. Fakes only. |
| Tell states apart by more than colour. On the tabs the colour is all there is. | the title of a pane has a face and the word, the counts at the bottom right a shape and the word | `d06` |
| Not miss a finished agent. Done stays marked until you have really looked. | automatic | `d07`, `w01` |
| See that Claude Code has replied and waits for you, although its subagents or background commands still run. | `ph setup --notify`, which adds 4 hooks to Claude Code's settings, and the 12 rules by which it asks before the five acts | `a11`, `s10`. Fakes only. |
| See that a session needs you, and for what ("3 decisions wait for you"), until you have answered: looking at it does not end it. Also from one that goes on working. | automatic: the session runs `ph needs REASON`, which the skill tells it to | `a12`, `a13`. Fakes only. |
| See how a session's work ended, with what shows it: "41 tests pass, committed abc123". A trial, to be looked at again. | automatic: the session runs `ph done PROOF`, which the skill tells it to | `k33`. Fakes only. |
| Hear of something new to use only once a session that did not build it has tried it, with who, at which commit and what came of it. | automatic: `ph done PROOF --try COMMAND`, then `ph tried PANE WHAT` from another session | `k71`, `k75`. Fakes only. |
| Say that something finished is wrong, also after it was tried: it is no longer ready, and who started the builder is told. | `ph tried PANE --wrong WHAT` | `k80`. Fakes only. |
| Know what your yes and your no would change. | automatic: `ph needs REASON --yes TEXT --no TEXT`; for now in `ph ls --json` and in what the phantom is told, not yet on the row | `k33`. Fakes only. |
| Be told of a prompt that Claude Code's own report leaves out, as that of its sandbox about a host. | automatic after `ph setup --notify` (`ph setup --again` if you had it) | `a14`. Fakes only. |
| See how many subagents work behind a Claude Code session, and be told when one of them waits for a permission, and which. | `+3` on its row; the rest is automatic after `ph setup --notify` (`ph setup --again` if you had it) | `b01`, `b02`, `b03`. Fakes only, with the records of a real one. |
| See which subagents work behind a session and how each is, under its row. | Space on the row, or a click on its `+3`, in the overview; again to close | `b04`. Fakes only. |
| Let an agent see the subagents of another one: name, state, question, since when. | `children` in `ph ls --json`; `ph wait` ends when one asks | `b01`, `b02`. Fakes only. |
| Trust it: an agent that said nothing is unknown and never idle, a shell has no logo, and one that died isn't "working" any more. A program of your own that reports how it is counts as an agent does, also when an agent it started has left. | automatic | `d06`, `d16`, `w08`, `j03`, `j10`, `r14`. Fakes only. |
| Know how many agents are blocked, failed, or done and not looked at, across all tabs. | the right of the bottom row | `l13`, `d06` |
| See who waits, what each one asks and since when, beside the end of its screen, and go there. | `C-a w`, then Enter; `/` to search | `o01`, `o18`, `l23`. Fakes only. Owner: keep it. |
| Have the same list in view all the time. | `C-a m` opens it and closes it from inside; `C-h` and `C-l` go in and out | `o02`, `o03`, `k03`, `l23`. Fakes only. Owner: keep it. |
| Start something new, open your automations, a project, the settings or the list of keys from the sidebar, and see there how many automations are late or run now. | the fixed entries of the sidebar: `C-k`, `C-j` and Enter, a click | `o05`, `o06`, `o16` |
| Press `C-a` and see that ph waits and which key leads where, on the icons and the numbers of the tabs, which light up. | `C-a` | `o17`, and `make shader-check` |
| Close what an entry of the sidebar opened and be on that entry again. | Escape, or `q` in a view | `o12`. Fakes only. |
| Have your tabs in the sidebar, each session in a place that does not change, and the hidden ones after them. | Tab in the sidebar, or a click on its title; `ph set side=tabs` | `sv01`. Fakes only. |
| Scroll down in the list of what waits to all that you have seen, half a page at a time, and search in what is older. | `C-d` and `C-u` in the sidebar, the wheel; `C-a f` and `!` | `wl15`, `wl09`, `sv02`. Fakes only. |
| Shrink the list to a line for each project or tab, but your own, and expand it again. | `C-a e`, or `e` in the overview | `o23`. Fakes only. |
| See that a list goes on, and how far. | `↓ 4 more below` at its edge, in the sidebar and the overview; `j`, the wheel, or a click on it | `o22`, `o06`. Fakes only. |
| Search in the overview as soon as it opens, and move in it with `h j k l` after an arrow. | `C-a w` and type; `/`, a click on its first row, or typing while that is selected; `C-a /` from anywhere; Enter goes to the match, Escape ends it | `o13`, `o21`, `o36`, `k03`. Fakes only. |
| Find a pane by a few of its letters, as in fzf: `lntn` for `lantern-app`, or `kmp chk` for `checks` in the project `kompass`, the best first and the letters that hit lit. | `C-a w` and type | `o38`. Fakes only. |
| Find a tab past the ninth by its number. | a number in the overview or the sidebar, then Enter: `C-a w 1 2` | `o19`. Fakes only. |
| Set the sidebar's width. | drag its edge, `C-a` and an arrow in it, or `ph set width=34` | `o04` |
| See what each session is for and where it ends, in a line under it, and set that line. | `ph about [PANE] TEXT`, `ph new --about TEXT`; the overview, `ph ls`, `about` in `ph ls --json` | `o32`. Fakes only. |
| Find the phantom, and then what needs you, at the top of the overview: the one that waits longest first, with its project or tab, below what you pinned. | `C-a w` | `o33`, `o34`, `o07`. Fakes only. |
| See who opened what: a small mark, `← factory`, names the pane whose command opened this one. | the overview; `parent` in `ph ls --json` | `j04`. Fakes only. |
| Have the overview's panes by project, whichever tab they are in, or by tab as in the tab row. A worktree counts as its repository. | Tab in the overview; `ph set group=tabs` | `o07`, `o14`. Fakes only. |
| Close a project or a tab to its heading. It says how many panes it has and shows the mark of one that waits. | Enter or a click on the heading | `o09`. Fakes only. |
| Find a shell under the project it was opened in, wherever it has gone since, an agent under the one it was started in, and what belongs to none under `misc`. | the overview by project; `project` in `ph ls --json` | `o15`, `o20`, `o07`, `q04`. Fakes only. |
| Keep your projects at the top of the overview, also with nothing open in them, and open a shell there with Enter. | `p` or `*` in the overview, `ph set pin=DIR`, `unpin=DIR` | `o08`. Fakes only. |
| Have icons for the sidebar's entries and the numbers of the tabs. | there in Ghostty with the shader | `o10`, and `make shader-check` for how they look |
| See sparks fly from an icon you press. | a click, or Enter in the sidebar | `o11`, and `make shader-check` |
| Know an agent by the name you gave it with its own `/rename`, a second later. | automatic, in every list | `k01`, `k03`. Real: Claude Code, Codex and Copilot, renamed while they ran, and after a restart. |
| Have the official logos in place of ph's own marks. | your files in `~/.ph/logos/`; `ph setup` says which | `l28`, `s08` |

## Notifications

A macOS notification when an agent waits for you, failed or finished. ph starts with only writing down what it would send, and sends nothing until you switch it on.

| What you can do, and why | How | Proof |
|---|---|---|
| Be told wherever you are of every row that enters the list, and of nothing else, also of the tab in front of you, and not again after a restart: at once if it failed, after 2 s if it finished, after 6 s if it still waits for an answer. The notification says which tab and agent, how it is and what it wants. | `ph setup --notify --notifications`, or `ph set mode=on` later | `a17`, `a01`, `a02`, `a07`, `a08`, and the table of the rule at the end of `src/notify.rs`. Real: posted, replaced and taken away. Owner: "ok works". |
| Be told when the work has ended, and not at a first reply while subagents or commands still run. The turns an agent starts by itself after that are the same row, with no notification of their own. A question always alerts. | `ph setup --notify` | `a11`. Real: not yet. |
| Click a notification, or its button, and be at the pane, also after a restart and with a list open. The Ghostty window that has ph comes to the front. | click it; macOS asks once whether φactory may control Ghostty | `a04`, `a09`, `a10`, by running what the click runs. Real: on 23 December a click led to the right pane, and the wrong Ghostty window stayed in front. That was changed, and no click since is recorded. |
| Not be flooded. There is one per pane, the ones after 3 in a minute share one, and none is for old news after a restart. | automatic | `a03`, `a04` |
| Have a phantom hear at once that a session it waits for needs you, and for what. | automatic: `ph wait PANE` ends and says so | `j12` |
| Have in view all the time what waits for you: what holds up work, what broke off and what is to read, the newest first, with its age and its own words, also in 20 columns. | the sidebar, `C-a m` | `wl01`. Fakes only. |
| Rely on it that a row stays unread until you have dealt with it: no later state, second need, look at another pane, restart or kill takes it away. | automatic; answer in the session, open it, or mark it read | `wl02`. Fakes only. |
| Mark a row as read, a question too: it goes dim in its place and counts no more. Take that back, for the selected row or the one marked last, or mark all. The same question of the same session stays read until it is answered. | Backspace or `x`, `D`, `X`; Enter opens the session and marks it too | `wl05`, `wl07`, `wl14`. Fakes only. |
| Have only what is yours in the list while the phantom runs: dialogs, pages for you, the Mac and what the phantom needs. The rest goes to the phantom, and is a row after 10 minutes if it did not see to it, or when it has gone. | automatic; `ph set phantom=off` for all of it | `wl10`. Fakes only. |
| Have the phantom put a question into your list in its words, or something big that has finished to go and look at, and take it out when you have told it. What it kept from you is in the history with why. | `ph waiting --add`, `--look`, `--change`, `--drop`, from the phantom only; `ph waiting --history held back` | `wl11`. Fakes only: no real phantom has used it yet. |
| Have a worker's end told to the session that started it, and not to you. | automatic: `ph done` in the worker | `wl12`, `j42`. Fakes only. |
| Put a row off for an hour: it is dim with the time it comes back, and then unread again. It has a notification then. | `s` on it | `wl06`, `a18`. Fakes only. |
| Not be asked by sessions that are closed: their rows are read, whoever closed them. | automatic | `wl08`. Fakes only. |
| Go from a row to its session, which is resumed if its pane is gone. | Enter or a click on the row | `wl03`. Fakes only. |
| Find again what waited and is gone from the list: when, how it ended and after how long, by a word of it. | `ph waiting --history [TEXT]`; `C-a f` and `!`, where Enter goes to the session | `wl04`. Fakes only. |
| See what is still open as a list: who waits for you, since when and why, the newest first. | `ph waiting`; `ph focus --waiting` goes round the same panes | `a15` |
| See what was sent or would have been, and why the rest was not. | `ph notify log` | `a01` |
| Set it to your taste: how long an agent may wait first, and which ones make a sound. Those that need you do, if you say nothing. | `ph set wait=10`, `sound=none` | `a02`, `a07` |
| Get one notification and not two when a Claude Code hook of your own shows them too. | `ph setup --hook` | `s06`, with a throwaway `~/.claude` |
| Install the app that shows them, signed on your Mac. Without it notifications can't be switched on, and ph says so. | `ph setup --notify` | `a05`, `a06`, `s05`, with stand-ins for signing. Owner: built, signed and installed. |

## The palette and past sessions

One box finds everything. The first character you type says what it lists: nothing for panes and past sessions, `@` for agents, `/` for files, `>` for commands, `?` for keys.

| What you can do, and why | How | Proof |
|---|---|---|
| Get to any pane, agent, past session, file or command from one box, which leaves what is under it alone. | `C-a f` | `k01`, `k02`, `n05`. Fakes only. Owner: "Good". |
| Find a pane, a past session, a project or a key there by a few of its letters, as in `C-a w`: `lntn` for `lantern-app`, or `splt rgt` for the key that splits to the right, the best first. What you typed in a session is found by the words as they are. | `C-a f` or `C-a ?`, and type | `k83`, `k84`, `n12`. Fakes only. |
| Do something to the pane in front without knowing its key, and learn the key by it. | then `>` | `k02`, `k04` |
| Open a file near the pane you are in with your editor, or put its name into what you type to an agent. | then `/`; Enter, or `C-o` for the name | `k01` |
| Leave only the agents of one project or one tool, in any list. | `@project=shop`, `@harness=codex` | `k01`, `k03` |
| Find a past session of Claude Code or Codex by words you typed in it, its title or its project. | the palette, or `ph find <words>` | `n01`, `n05`. Real: the index was made and timed on the real sessions. Copilot's past sessions are not in it. |
| See what a session was about before you open it, where it was started from and what came out of it. | the preview, or `ph show <id>` | `n01`, `n05`, `q08` |
| Go on with a session, in its folder, in a new tab, beside or below your pane, or in its shell. | Enter, `C-s`, `C-i`, `C-o`; `ph open <id>` | `n04`, `n05`. Fakes only. |
| Go to a session that already runs in a pane, and be told when it is open outside ph, so that it never runs twice. | the same | `n03`. Fakes only. |
| Search only this project, or also what agents ran by themselves. | `C-r`, `C-e`; `--project`, `--all` | `n01`, `n05` |
| Go to a project, from a list that nobody keeps. The folder that holds them all is first. It comes up at once with what was known, and a new project appears in the same picker a moment later. | `C-a p` opens a shell there in a new tab, and so does `C-t` in the palette; `cdp`, after `ph setup --zshrc`, goes there in the shell you are in | `n01`, `n05`, `n06`, `n07`, `n08`, `s02`, `o16` |
| Have new sessions found at once. | automatic | `n02` |
| Keep what you typed private. Only you can read the index, and you can delete it. | `~/.ph/index/` | `n02` |

## Quick prompts and temporary work

| What you can do, and why | How | Proof |
|---|---|---|
| Ask something on the side at once and read the answer over what you are doing. | `C-a Space`, type, Enter | `q01`, `q03`. Fakes only. Owner: "Yes this works." |
| Take it out of the popup once it is worth a place. Nothing is restarted. | `C-a s`, `C-a i`, `C-a c`, `C-a !` | `q02`, `q11`. Fakes only. |
| Run a command on the side in your own shell, in the folder you came from. The shell stays open, and with nothing typed you get only the shell. | `C-a Space`, Tab, type, Enter | `q11`. Fakes only, but for a try with a plain zsh. Owner, on 24 December 2026, asking for it: "tab would swap between shell and normal command". |
| Close a quick shell and be done: nothing is held, unless you picked the temporary folder for it. | Escape, `C-a x`, a click outside the popup, or `exit`. Escape ends what still runs there, unless that has its own use for the key | `q11`. Owner: picked Escape on 25 December. |
| Choose the agent. The box always opens on Claude Code, whichever you took last. | `C-t` in the box | `q09`. Fakes only. Owner, on 24 December 2026: "default should be claude, agent. And then hitting ctrl something would alternate across the harnesses". |
| Run it in another folder: an agent in a real one in place of a temporary one, a shell in any other than the one you came from. | `C-o` in the box | `q10`, `q11` |
| Have your prompt reach the agent as you wrote it, whatever quotes, dollars and lines it has. Your own `claude` function picks the profile. | automatic | `q01`. Real: Claude Code and Codex, against a stand-in for their servers. Copilot: fakes only. |
| See which sessions are throwaways, also after a restart. | the pane's border, `ph ls`, `ph find --temporary` | `q04` |
| Throw one away by closing it. It is in no list any more, ours or the agent's. | `C-a x`, a click outside the popup, `ph close` | `q06`. Real: Claude Code and Codex, in folders of their own. |
| Close it while another pane works in its folder, and lose nothing: the folder stays, and the status line says who is in it. | automatic; `ph tmp clean` when that one has gone | `q12` |
| Undo that for 24 hours. | `ph tmp restore` | `q06`, `q07`. Real: as above, both resumed. |
| Keep a good one: it gets a name and a folder while it works, and you find it later. | `C-o` in the popup, `C-a K` in a pane, `ph keep` | `q05`. Real: the folder of a running Claude Code and of a running Codex moved, and both went on. |
| See what is temporary, left behind or still held, and clean up. | `ph tmp list`, `ph tmp clean` | `q07`, `q13` |

## Automations

An agent or a command that ph starts by itself, at set times. ph is the clock; what a run may do is up to the agent's own settings. All of it is fakes only: no real agent, no real night's sleep and no run of hours has been tried.

| What you can do, and why | How | Proof |
|---|---|---|
| Have an agent do something every Saturday at 9, and be told in words when that is, so that a wrong time is seen at once. | `ph auto add deps-check --when "weekly sat 09:00" -c DIR PROMPT`, or ask any agent for it | `u01` |
| Watch a run and type in it, or not notice it at all: it takes neither your keys nor your screen. | the tab `auto` | `u02`, `u08`. Fakes only. |
| See at a glance what ran, how it went, what is next and what is overdue. | `ph auto`, `ph auto log NAME` | `u02`, `u03`, `u04` |
| Look through them all in one place: run, pause and remove with a key, go to a run that goes on, read what one did, and go on where its agent stopped. | `C-a a`, or `>automations` in the palette | `y01`, `y02`. Fakes only. |
| Read what a run did, and find its report and its numbers. | `ph auto log NAME RUN`, `~/.ph/auto/runs/` | `u02`, `u03`, `u13` |
| Tell "nothing to do" from "failed", and wake no agent for nothing. | the job writes `$PH_RUN_DIR/outcome`; `--skip-if CMD` | `u03`, `u04` |
| Close the Mac when you like. What was due meanwhile runs once when it is awake, and you are told. | automatic | `u05`, with a clock that jumps. |
| Restart ph in the middle of a run. The agent goes on where it was. | automatic; `--resume no` | `u06`. Fakes only. |
| Never lose sight of a run that stopped short: one that needs your answer, failed, or was cut off twice stays with who waits for you until it is finished or dismissed, also without a pane and after a restart. | automatic: `ph waiting`, the count in the status line, `ph auto`; `ph auto dismiss NAME` | `u10`, `u12`. Fakes only. |
| Give it your answer, and it goes on where it stopped, as the same run. | `ph auto continue NAME [ANSWER]`, or type in its pane | `u11`. Fakes only. |
| See all that happened to a run: started, cut off, started again, blocked and why, continued, ended. | `ph auto log NAME` | `u11`, `u12` |
| Keep an automation in a repository, beside the skill it runs. A commit changes it. | `ph auto add PATH/NAME.conf` | `u07`, `u14` |
| Type a new one, or change one, and see what ph makes of the time while you type it. | `n` and `e` in `C-a a`; `ph auto add`, `ph auto edit NAME` | `y03` |
| Run it now, stop it for a while, change it, forget it. | `ph auto run`, `pause`, `resume`, `edit`, `rm` | `u01`, `u04`, `u07` |
| Let a long run finish: the Mac does not go to sleep by itself under it. | automatic | `u02` that it is asked for. Real: `caffeinate` came with a run and went with it. |

## Read files and see pictures

| What you can do, and why | How | Proof |
|---|---|---|
| See pictures that a program shows in its pane, and scroll them with the rest. Only from programs that place them by characters (the kitty protocol with `U=1`). | automatic, in Ghostty | `g01`, `g02`, `g03`. Real: Ghostty, with our own reader only. |
| Click a file that your agent names in its answer, and read it beside the pane, at the line it names. | a click on the link, in the pane you are in | `x04`. Real: Claude Code 2.1.358 in a stand-in for Ghostty, by script: a file, one with a line, a folder, a web address, a drag, and the click that comes back. Owner: not tried yet. |
| Click a folder, as in your agent's status line, and have Neovim open in it beside the pane. | a click on the link, if you have Neovim | `x04`, with a stand-in for Neovim. |
| Click the ID of a card that the phantom names, as `#q4d`, and that card is open on the Phactory Floor. A thin line under the ID shows that it can be clicked. Nothing is answered by it, and a comment that you are typing there stays. | a click on the ID, in the phantom's pane | `x05`, with a stand-in for the Floor. Real: the Floor of 0949197, by script, also with a comment that is half typed there. The real Claude Code was not tried with it yet. |
| Open any other link that a program prints: what `gh` shows, or a page of the web. Your terminal opens it, and ph only passes it on. | shift+cmd+click in Ghostty, which asks first for `vscode:` links | `x01`, `x02`, `x03`. The click itself: read in Ghostty's source, not tried. |
| Read a page without losing sight of the rest: it opens over the pane you are in and covers only that. You move to your other panes and back while it stays, and the pane under it runs on. | `ph view FILE`; `C-a s`, `i` or `c` make it a pane or a tab, `q` closes it | `g16`, `g19`, `g21`. Fakes and the real `md-editor` in a stand-in for Ghostty; the owner has not seen it yet. |
| Read the page on all beside the sidebar for a moment, and put it back. Over a pane that is too narrow to read in it has that as soon as you are in it. | `C-a z` on it, `ph zoom` | `g18`, `g20`. Fakes and the real `md-editor` in a stand-in for Ghostty. |
| Have an agent open a page for you without being interrupted: it waits over the agent's own pane, and the agent's row says so until you close it. | the agent runs `ph view FILE`; `ph focus --waiting` goes there | `g17`. Fakes only. |
| Read a Markdown file as a page: real type, tables, code in colour, pictures beside it. Search, select with the mouse, go half a page as in vim, go from link to link, into a page and back out, all by the keyboard. A path or a command that was broken to fit is copied in one piece. | `ph view FILE`; `--split`, `--tab`, `--full`, `--line N`; `j` `k`, `ctrl+d`, `ctrl+u`; `Tab`, `Shift+Tab`, `Enter`, `Backspace` | `g04`, `g08`, `g23`, with the real `md-editor` in a stand-in for Ghostty. How it looks is tested in md-editor. Not tried by the owner in ph yet. |
| Edit a Markdown file as the finished page, with Vim's keys: titles stay large and tables stay tables while you type. | `ph edit FILE`; `:w` saves, `:q` closes | `g26`, with the real `md-editor` in a stand-in for Ghostty. Not tried by the owner in ph yet. |
| Have a page follow its file: a list that an agent keeps is always the newest, and where you read and the comment you write stay. | automatic in `ph view FILE` | `g24`, with the real `md-editor` in a stand-in for Ghostty. |
| See the Mermaid diagrams of a page as pictures: flowcharts, sequences and states. Comment on one. One that is too wide moves with the arrow keys, and one that is not drawn is its source with the reason above it. | automatic in `ph view FILE`; left and right arrow | `g22`, with the real `md-editor` in a stand-in for Ghostty. How it looks is tested in md-editor. |
| Comment on any page you read, also one that an agent opened for you, on code and on a diff. When you close it, a file in `~/.ph/notes` has each comment with its line and the text it is about, or says `no notes`, and that is how the agent knows you are done. | `Enter` in the page, whoever opened it. `ph view FILE` prints where the file will be | `g05`, `g10`, `g11`, `g27`. Fakes only. |
| Lose no comment when ph cannot write: you and the session read where your words are, and it gets them once ph can write again. | automatic in `ph view FILE` | `g38`. Fakes and the real `md-editor`. |
| Open a page again and see what you said of it before, in green. Who opened it gets only what is new. | automatic in `ph view FILE` and `ph edit FILE` | `g30`. Fakes only. |
| Have pages of Markdown shown by a plugin that comes with ph, so that a newer editor is there at the next page, without a restart. | automatic in `ph view FILE`; your own plugin with `opens = md` goes before it | `g34` with stand-ins, and the workflows above with the real one. |
| Write a long comment, over several lines, and edit it as any text: by words, to the ends, with a paste. Escape by mistake does not lose it, nor does closing the page. | in a comment: `alt+Backspace`, `ctrl+w`, `alt+Left`, `Home`, `alt+Enter` for a new line, `Enter` keeps it | `g12`, `g13`. |
| Move the page you read out of the popup, beside the pane or into a tab of its own, or give it the whole window. It stays where you were, with your notes. | `C-a s`, `C-a i`, `C-a c`, `C-a !`; `C-a z` and again back | `g14`. Fakes only. |
| Read code or a diff the same way. HTML and pictures open outside of ph. | `ph view src/x.rs`, `ph view --diff HEAD` | `g06`, `g27`. Fakes only. |
| Print a page into the output, as `cat` would. It scrolls away and comes back, and what you copy from it is its text. | `ph view --print FILE`, or into it from a pipe | `g07`. Real: Ghostty. |

## The look

In Ghostty a shader draws lines, light and motion. In any other terminal plain cells show the same things in the same colours. `ph set` lists every setting and changes them while everything runs, in every window.

| What you can do, and why | How | Proof |
|---|---|---|
| See tabs, panes and states as light: a glowing line round the pane in front, colours that turn, light that travels to where you go. | `ph setup --ghostty` | `l01`, `l04`, `l10`, `make shader-check`. Owner: the borders are right. |
| See that an agent is at work: a light runs round its pane's line and over its logo. | automatic | `make shader-check`, `z03` |
| See everything you can set in one list, change it with a key and see what changes, and learn the command for it. | `C-a S`, or `>settings` in the palette | `y04`, `y05` |
| Find a setting, a plugin, an automation or one of its runs by a few letters, the best first and the letters that hit lit. | `/` in `C-a S` or `C-a a`, and type | `y10`. Fakes only. |
| Have a complete look where there is no shader. | automatic, or `ph set shader=off` | `l02`, `l08`, `l15`, `d06` |
| Keep ph cheap when you have several windows. Only the one you are in moves, and the others update at most 4 times a second. | automatic | `l30`, `l32`. Real: measured in large test windows. |
| Let every light rest when you are idle: a minute after your last key, on battery after 5 s. What waits for you stays lit, news still flashes, and the first key wakes it all. The mark at the bottom right says which power it is. | automatic; `ph set colours=always` never rests, `active` rests after 5 s, `off` stops the turning | `l05`, `l20`, `l24`, `l41`, `l42`. Owner: works, when it was the colours on battery alone. |
| Get the new shader after an upgrade in the windows you have, with no key to press. | `ph restart`, or `ph` in the window; Ghostty 1.2 or later | `l33`. Real: Ghostty 1.4.0, twice. |
| Know that a key arrived when it has nothing to do: no pane there, no such tab, nothing to zoom, no key of ph. | automatic, on the status line | `k60`. Fakes only. |
| Read it when what you set, or your tabs, cannot be saved: one sentence for each cause. | automatic, on the status line | `v05`. Fakes only. |
| Set the glow, and whether anything moves. Your settings outlive a restart and `ph kill-server`. | `ph set glow=high motion=off` | `l06`, `l08`, `l18`, `v02` |
| Have more room round the text, or every row for your programs, which is the default. | `ph set pad=0`, `1` or `2` | `l17` |
| See where the cursor went by a smear, and sparks as you type. | automatic | `l25`, `make shader-check`. Owner: picked. |
| Have waves at the top right, livelier while agents work and warmer while one waits. | automatic | `l19`, `make shader-check`. Owner: picked. |
| Have your zsh prompt in the same neon, bright in the pane you are in and dim in the others. Any program can use the 2 colours. | `ph setup --zshrc` | `l21`, `l22`, `l27`, `make shader-check`. Real: powerlevel10k in Ghostty. Owner: looks right. |
| See what you select on a neon band with a line round it, and a light that says it was copied. The same in a page of `ph view`, and in a program that selects on `#32224d`, as Claude Code with a theme that does so. | drag, or copy mode; in a program, its own way | `l09`, `l44`, `g09`, `m01`, `c03`, `make shader-check`. Real: panes and a page in Ghostty, with a fake for Claude Code. |
| Have your terminal's own colours back however ph ends. After `kill -9` the next `ph` in that window does it. | automatic | `l03`, `l14` |

## Set up ph

`ph setup` does everything ph needs outside itself. It says what it changes, and it can take all of it out again.

| What you can do, and why | How | Proof |
|---|---|---|
| Set up everything with one word, or by answering. | `ph setup`, or `ph setup minimal`, `standard` or `full` | `s02`, `s03`, `s05`, `l11`, with a throwaway home. Owner: installed with `full`. |
| See what each piece would change before you have set anything up, and have a copy of every file of yours before its first change. One that is there from before is kept, and that is said. | `ph setup`, `ph setup --check`; `FILE.before-ph` | `s11`, `s12`, with a throwaway home |
| Take ph out altogether. | `ph setup --undo`, `ph kill-server`, `make uninstall`, `rm -rf ~/.ph` | `s11`, with a throwaway home |
| Do the same again after an upgrade, without a question. | `ph setup --again` | `s05` |
| See what is set up, or take a piece out and have your file back as it was. | `ph setup --check`, `ph setup --undo [PIECE]` | `s02`, `s09`, `s10`, `s11` |
| Have what ph adds to your `.zshrc` at its end, under a comment that names it, and be told what to put round a line that starts tmux. | automatic | `s02`, `s07`, with a throwaway home |
| Have every session say what it works on, how it ended and when it needs you, and ask before what could end them all: standing rules in what Claude Code, Codex and Copilot read at every start. | `ph setup --agents` | `s09`. Real: 3 of 3 Sonnets with rules 1 to 4 ended as told and used `ph needs`, before rule 4 had its words of today. Codex and Copilot: not yet. |
| Give each agent that ph starts the text of its level: phantom, coordinator or worker, and a few lines of it at each of its prompts, so that a long talk does not forget them. Your settings stay as they are. Codex asks once whether you trust the hook. | `ph new --level coordinator\|worker`; by itself from who starts it | `j31`, `j49`. Real, with a scripted model: Claude Code, Codex and Copilot. |
| Give a session that is there already its level and the session it works under, and see both. They stay over a restart and when the session is opened again. | `ph level`; `ph ls`, `ph ls --json` | `j33`. Fakes only. Claude Code keeps a conversation's old text until it is compacted. |
| See all that runs in one call: sessions, subagents, last commits, ends of screens, automations. | `ph ls --screens` | `k39` |
| Be told what is missing: a window with the shader of an older ph, a prompt that nothing loads, notifications without their app. | a popup or the bottom row when you attach | `l16`, `l26`, `s04` |
| Try a new build beside the ph you work in, with its own shader, prompt and tabs, in a Ghostty of its own. | `make dev-reinstall`, then `ph --dev`; `ph --dev ls` stays where you are | `v01`, `v03`. Real: Ghostty. Owner: "it looks better". |

## Commands, for you and for agents

The same commands work for you and for an agent in a pane, on any pane. Everything a key or the mouse does has a command. A session types into, closes, hides and ranks only what it started, and a plugin may move you only after you typed in it ([plugins](#plugins)).

| What you or an agent can do, and why | How | Proof |
|---|---|---|
| See the session as tabs that hold panes, or as a flat list for an agent, which also says what each pane was opened with and how a program that failed ended. | `ph ls`, `ph ls --json` | `d22`, `d09`, `f1a` |
| Start something in a new tab, or right of or below any pane. From inside a pane it doesn't take your focus or your zoom, nor from a script anywhere else with `--no-focus`. | `ph new [--right [PANE] \| --below [PANE]] [--no-focus] [CMD]` | `d09`, `d17`, `d26`, `j01`, `s01` |
| Give a program variables that it has again after a restart. They are saved in plain text. | `ph new --env NAME=VALUE CMD`, `ph popup` too | `pl02` |
| Know that no session answers a question that another asks you, nor a program that types: only your own keyboard does, in a window of a terminal app. The one exception is the row below. | automatic | `at01` and `at38`, with fakes, and `at09` for Copilot, which was tried with the real one too. |
| Let the phantom say yes to the permission questions of Copilot, by a line of your mandate that names them. It presses the plain yes for this once, of a question that is shown whole and that it has read, and the ledger has what was asked. | A line in `~/.ph/mandate.md` with "Copilot" and "permission questions"; then the phantom runs `ph tell PANE --yes LINE TEXT` | `at28`, `at29`, with stand-ins for the agents and the Floor. |
| Answer a card of the Phactory Floor only with `C-a` first, so that letters typed by mistake answer nothing. At `C-a` its buttons glow with the tabs; after 5 seconds, or with any other key, it is over. | On an open card `C-a y`, `C-a n`, and `C-a Enter` to send | `k82`, with a stand-in for the Floor. The real one was not tried with it yet. |
| Say yes or no on a card of the Phactory Floor before a session makes something public, deletes a repository, releases or force-pushes: the very command, where it goes, what the session works on, and with a no your words. If you have just said yes to Claude Code's own question in that session, ph gives the Floor a sentence that says so, and whether this one is for the release alone or for a whole command. | `ph setup --notify` once; then open the card, `C-a y` or `C-a n`, and `C-a Enter` | `at02`, `at03`, `at04`, `at37`, `s10`, with a stand-in for the Floor and for Claude Code. |
| Have no Claude Code session stand at a permission menu that nobody sees: one that another session or an automation started is refused at once and goes on, and an act that waits for your card is refused after 5 minutes, with a line in the ledger. Those that you start keep their menus. | automatic, with Claude Code 2.1.319 or later; not for one with a `--settings` of its own, which `ph new` says | `at39`, `at40`, with a stand-in for Claude Code. |
| Answer any session that waits from its card on the Phactory Floor: your words go in as your own line, and a dialog there, also "Run anyway?" after a block, later too, and "trust this folder", gets the key it asks for. Claude Code, Codex and Copilot. A command that is shown only in part gets its yes in its tab. | Open the card, `C-a y` or `C-a n`, and `C-a Enter` | `at05` to `at08`, `at13`, `at14`, `at25` to `at27` and `at31`, with stand-ins for the Floor and the agents. Real: what `adrs/agents.md` says. |
| Answer what Claude Code asks at its start from a card of the Phactory Floor: how to resume an old conversation, from a summary or whole, for several sessions at once. What a project brings along, what allows everything or is about a login has a card that says in which tab it is answered. | Open the card, `C-a y` or `C-a n` | `at22`, `at23`, `at24`, `at35`, `at36`, with stand-ins for the Floor and for Claude Code. Real, on 29 December 2026: how to resume an old conversation, asked by two sessions after a restart, and with `make agents-real` a new MCP server and imports from outside. |
| Say yes on a card of the Phactory Floor, and have it count for everything the card asks, also publishing, pushing, deleting and spending. What a program sends there is marked as not yours. | `C-a y` and `C-a Enter` on the Floor; `~/.ph/mandate-ledger.md` has each | `k56`, `k57`, with a stand-in for the Floor. |
| Run a command that stands on a page, with one key, and see it run beside the page. | `r` on a block for a shell in `ph view` | `g33`, with the real `md-editor`. |
| Type into a pane, and press keys in it. | `ph send <pane> [TEXT] [--key KEY] [--enter]`; several: `ph send p3,p4 TEXT` | `d09`, `j06`, `j29`, `s01`. Real: the first send to Codex typed the text but didn't submit it. |
| Wait for an agent, or for a text on the screen, on several panes at once. | `ph wait <pane>... [--all]` | `d09`, `d27`, `j02`, `s01` |
| Learn at once that nothing more will come, because the pane was closed, the agent quit or the program failed. | `ph wait` exits with 1 and says which | `j03` |
| See that a session seems to hang, with the command it is stuck on, or that it only waits for a calm Mac. The row goes when it goes on. | automatic, in the list and `ph waiting` | `j38` to `j41`. Fakes only. |
| Lead many sessions and be woken when one stops, asks, needs you, fails, closes or stalls, or when an automation says that it asks or has failed, with nothing lost between two waits. The first wait says at once what stood before it, once. | `ph wait --any [--since NUMBER] [--stall SECS]` | `j11`, `j13`, `j16`, `j17`, `j19`, `j25`, `u15`. Fakes only. |
| Be woken at a time too: when a plan limit ends, or in the morning. | `ph wait --any --until 07:30`; when something else ends the wait first, its answer says the time again | `j24`. A Mac that really slept was not tried. |
| Send a message to agents that says who sent it, is submitted, and never answers an open question or lands in what you type, also when you stopped in the middle of a line: it is held until you send that, and arrives after it as a message of its own. After 30 minutes it is given up and the sender is told. A restart of ph loses what is held. The phantom that is Claude Code gets it without a word typed into your chat, and in spite of a line of yours, which stays as it is: a question, stuck or done at once, mere progress with its next turn, or after 15 minutes. It answers taken, queued, held or why not. A session that asked for you (`ph needs`) gets it too, and still waits for you. Several get it at the same time. | `ph tell <pane>... TEXT` | `j14`, `j17`, `j18`, `j26`, `j32`, `j34`, `j35`, `k58`, `r14`. Fakes only: the pause before Enter was not tried with a real agent. That a draft stays while the phantom is woken was. |
| Check that what a session calls done is there: the names in its folder, what is not committed, the last commits. | `ph files <pane> [FOLDER]` | `k33` |
| See afterwards what was allowed in your name: when, who asked and for what, the answer, and under which line of your mandate. One yes is one line; a second says only that it did not arrive. It is never held for later. Only the phantom can say it, if your mandate names it, and under a line that is there. A program in another pane that says it is the phantom is refused. | `ph tell <pane> --yes LINE TEXT`; `~/.ph/mandate-ledger.md` | `j15`, `j18`, `j36`. Fakes only. |
| Trust the name on a message: ph finds out itself which pane it is from, whatever the program says. One that was cut loose from its pane is "a program that says it is" that pane, and may only tell, read and wait, also after the pane has closed. This guards against mistakes and is no wall. | automatic | `j36`, `j50`. Fakes only. |
| Know that a session types into and closes only what it started, or what that started, and that no other says for it that it is done or needs you. The phantom may reach all, and no session can open a pane of that name. Attaching, ph's keys, `kill-server` and the settings of the phantom are yours alone. It is a guard against mistakes and misled agents, and no wall. | automatic; `ph level` puts a session under another | `j37`. Fakes only. |
| Not find a session under "waits for you" that has had its yes in your name. | automatic; the line of the yes in the ledger says what it was for | `j23`. Fakes only. |
| Ask an agent something and get that answer, and not the one from before. | `ph send`, then `ph wait` | `j09`. Fakes only. |
| Read a pane, with its history if you want it, or what was copied last. | `ph read <pane>... [--history]`, `ph copied` | `d09`, `j06`, `j29`. History: `f3a`, through the socket and not the command. |
| Bring a pane or a tab to the front, move, zoom, resize or close it. | `ph focus`, `move`, `zoom`, `resize`, `close` | `j05`, `e01`, `s01` |
| Press any key of ph's own. | `ph press C-a w` | `j05` |
| Run a command in your shell beside the work, and leave the shell open for whoever goes on in it. | `ph quick --shell "make test"` | `q11` |
| Start a throwaway agent for a side task, and keep or discard it. | `ph quick`, `ph keep`, `ph close` | `q04`, `q05`, `q06` |
| Find and reopen past sessions. | `ph find --json`, `ph show`, `ph open` | `n01`, `n03`, `n04` |
| Look a command up without running it: a line for each, or all of one. | `ph help`, `ph COMMAND --help` | `j07` |
| Have a mistake refused in one line, with nothing done: an empty pane name (a script's `P=$(ph new)` that failed), a word too many, a folder that isn't there, a list to pick from without a terminal. | automatic, exit 1 | `j20`, `j22`, `n09` |
| Name a pane so that every command can reach it and every list can show it: at most 100 characters on one line, and not a number alone. | `ph new -n NAME` | `d34` |
| Read only the beginning of what a command prints. | `ph ls \| head` | `j21` |
| Say which ph you have, for a bug report. | `ph --version` | `j22` |
| Teach an agent how to do a job in ph: start, brief, check and follow other sessions, take a project, a feature or research from the question to the proof, and put cards on the Phactory Floor. It reads the guide before the job, and `ph help` has every command. | `ph skill`, `ph skill sessions`, `ph skill rav`, `ph skill cards`; the files in `~/.ph/guides` | `s01`, `j07`, `j08`, `j49`, `k70`. How well a model does with these guides: not tried. |
| Start ph from anywhere, an agent's pane too, without that shell's variables ending up in every pane. | automatic | `d25` |
| Let a program know it is in ph, and in which pane. | `PH_PANE`, `PH_SOCK` | `d13` |
| After a restart, find out what is not back of the sessions, the Floor, the plugins and the window, 75 seconds after the start, or a minute later if a session or a plugin is slow to come back. | automatic: a line in `~/.ph/log.jsonl`, and for a moment on the status line | `r41`, `r42`, `r43`, `r45`, with stand-ins |
| Find out how long a command of a session ran, and why ph refused something. | `~/.ph/log.jsonl` | `d43` |
| Look back at what was asked and what changed, with nothing you typed in it. Each day before today is a packed file of its own. | `~/.ph/log.jsonl`, `gunzip -c ~/.ph/log-2026-12-28.jsonl.gz` | `d14`, `d42` |

## Plugins

A plugin is a folder in `~/.ph/plugins` with a `plugin.conf`. Two come with ph: the editor of `ph view`, and [the Phactory Floor](#the-phantom). `docs/plugins.md` says how to write one. ph's `plugins/` has five, for `wtt`, `phootprint`, `e3d`, the viewer of past sessions of `phossil`, and agent sessions without a pane.

| What you can do, and why | How | Proof |
|---|---|---|
| Give ph a command of your own, in any language, that runs where you are. | `run` in `plugin.conf`, then `ph NAME ARGS` | `pl01`. Real: `wtt`, `phootprint`, `e3d`. |
| Open a program with a key, about the folder you are in: in a popup, or beside the pane or in a tab, where it is there once. | `view`, `key` and `place`, then `C-a KEY` | `pl03`, `pl04`. Real: worktrees and disk, in each place. |
| Open a kind of file with a program of your choice, in place of ph's own way too. | `opens`, then `ph view FILE` | `pl06`. Real: models, whose picture reached a stand-in for Ghostty. |
| Keep a plugin's view open for good: after a restart of ph it runs again in its place. | automatic, with `place` other than `popup` | `pl04` |
| See what each plugin has, and what is wrong with one, in words that say what to do. | `ph plugins`, `--json` | `pl07`, `pl14`, `pl18` |
| Have a plugin show something all the time: a line in the sidebar, or words in the status line. | `feed`, then `entry` and `status` | `pl08`, `pl09`. Real: free space, and how many worktrees are finished. |
| Have a mascot of a plugin fly over the panes, with the text whole round it: drag it and drop it. It is gone while anything asks. | `float` in a feed | `fl01` to `fl05` |
| See agents that run without a pane among the others, be told when one asks, and open it to answer. | `row` in a feed; `ph focus` | `pl10` to `pl12`, `pl17`, `pl19` to `pl21`, `pl24` to `pl26`. Made-up sessions only. |
| Have a program hear what happens in ph, and who waits for you, in place of asking every second. | `ph feed` | `pl13`, `pl30`. Real: a map of ten panes was right after 96 changes. |
| Not look after a feed: ph starts and ends it, starts it once more when it fell over, and a broken one costs only itself. | `feed = COMMAND`, `ph plugins restart NAME` | `pl14`, `pl16`, `pl22`, `pl23`, `pl27`, `pl29` |
| Prove that a plugin still works, in a ph that you do not see. | `test = COMMAND`, `ph plugins test NAME` | `pl28`. Real: `detached` has one. |
| Add a plugin of somebody else after a page that says what it is, what it runs and when, and shows its files. Only your keyboard says yes; an agent can ask. | `ph plugins add ADDRESS [FOLDER]`, then `y` | `pl31` |
| Find plugins that somebody has read and the owner said yes to, and get exactly the version that was read. | `ph plugins find [WORDS]`, `ph plugins add NAME` | `pl35` |
| Have a plugin off as soon as a file of it is not what you said yes to, whoever starts it. | automatic, for one that was added | `pl32` |
| See what changed before you take a newer one. | `ph plugins update [NAME]` | `pl33` |
| See which plugins there are, what each does and which can be added, and install, turn off, turn on, update or remove one by a button. One that does not come says why in a sentence. | the settings, `C-a S`, then `p` and Enter | `y07`, `y09` |
| Take a plugin away, and keep what it saved. | `ph plugins remove NAME` | `pl34` |
| See an agent that ph does not know by the name it gives itself. | OSC 7501, `app` | `pl15` |
| Not be caught by a plugin that opens its popup again and again: it may move you once each time you typed in it. | automatic | `pl05` |

## The Mac under it

| What you can do, and why | How | Proof |
|---|---|---|
| Leave, and find the Mac awake and its screen unlocked, always or only while an agent works. The bottom right says `awake` while it is. | `ph awake on`, `working`, `off`; `ph awake` says which | `mac1`, `mac2`, with a fake in place of `caffeinate`. Not tried for a night. |
| Let many sessions build and test without the Mac going down. What has to wait for its turn says so, and until when somebody holds it back. | automatic: `ph heavy COMMAND`, which the skill tells agents to use for builds and tests, and not for a bench | `mac3`, `mac6`, `mac7`, `mac9`, `mac11`, with a load that is only a number. Not tried with a night of real builds. |
| Be told when the Mac is overloaded, and when macOS no longer knows your login: `ph lost your login: run ph restart in a new window`. The phantom hears it too. | automatic: the status line, the φ, `ph waiting`, a notification, `ph wait --any` | `mac4`, with a load and a login that are words in a file. **Never tried with a login that is really gone.** |

## Speed

| What you can do, and why | How | Proof |
|---|---|---|
| Trust that ph stays fast as it grows. Attaching, opening a pane, the echo of a key, switching, scrolling, printing, memory and idle CPU are measured against tmux in the same run. | `make bench` | It fails on the limits the owner approved (`verification.md`), such as the echo of a key at 2 times tmux and 0.5 ms, and when something gets worse. |
| See in seconds what a change to ph costs, on a busy Mac too. The instructions of the processor, the bytes drawn, memory and the requests of a command are counted against fixed limits. | `make bench-quick` | A slowdown under 30 percent and a very short wait pass; `make bench` stays for before we publish. |

## Not built

Decided or wanted, and not there.

- A look of the phantom's tab that tells you at a glance that you are with it. It is open and owed: every look that was built was refused and removed, so the tab looks like any other (`k39`), and only the φ says it.
- A key that moves a tab along the row. The command is there, `ph move-tab`.
- Upgrading ph without stopping your programs. It was built once on a branch and is not decided.
- Usage across all providers.
- HTML as a page inside ph, and every program's Markdown drawn by itself. Tried or thought about, not decided.
- An agent that helps when the palette finds nothing.
- Runs that follow another run or are tried again, deleting old runs, and starting ph when you log in.
- Reaching you away from the desk, on your phone for example.
- A record of what goes wrong in ph itself, kept on your Mac only.
- Other machines.
- An event stream for agents, and exporting a session as a workflow: not for now.
