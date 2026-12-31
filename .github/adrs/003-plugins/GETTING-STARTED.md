# Getting started with plugins for ph

**What was checked:** no fresh reader has been through this version yet. The commands of parts 3 and 4 were run by fresh agents on 2026-12-26, with the version before. Whatever has not been run says so beside it.

"You" is the owner of ph, and "I" is the agent that built the plugins.

## 1. What it is

A plugin gives ph something that it did not have: a command, a key, a viewer for a kind of file, a line in the sidebar, or rows for work that has no pane. It is a folder with one small text file and ordinary programs, in any language. You or an agent can write one in minutes, and ph itself is not changed for it.

![ph with a map of agents in a tab, and lines and rows from plugins in the sidebar](pictures/map.png)

Everything at the right is one plugin. In the sidebar, `disk` and `worktrees` are lines of two others, and the two rows under `misc` come from a fourth. The agents and projects in the picture are made up.

## 2. The idea, and the big decisions

**Think of git.** When you type `git foo`, git looks for a program called `git-foo` and runs it. Git knows nothing about it, and the program may be written in anything. A plugin for ph is the same idea, taken further: it can also have a key, and it can show something on the screen all the time.

A plugin can have three kinds of program, and most have only one or two:

- **A command** runs in your pane when you type `ph NAME`, and ends.
- **A view** is a program that draws, such as a list you move through. A key opens it over your tab, beside your pane, or in a tab.
- **A feed** is a small program that stays on in the background. It sends ph short lines of text, such as "3 open", and ph shows them. Nothing else in a plugin runs while you do not use it.

![The parts of a plugin, and what flows between them and ph](pictures/parts.png)

```mermaid
flowchart LR
    conf["plugin.conf<br/>what this plugin offers"]
    command["Its command<br/>a program in your pane"]
    view["Its view<br/>a program in a pane of its own"]
    feed["Its feed<br/>a program that stays on"]
    ph["ph<br/>sidebar, status line, rows"]
    you["You"]
    conf -->|ph NAME| command
    conf -->|key, opens| view
    conf -->|feed| feed
    view -->|draws its pane| ph
    feed -->|words, as lines| ph
    ph -->|what happens in ph| feed
    ph -->|shows| you
    you -->|keys| ph
```

**What is ours and what is borrowed.** ph is written in Rust, and plugins are about 600 lines in it. We added no library for them. The way that programs draw in a pane is that of every terminal program, so tools that know nothing of ph work as views. The feed is ours.

These are the decisions that shape everything else.

1. **Separate programs, not code inside ph.** Neovim and Zellij load a plugin into themselves. That is faster for small things, but a faulty plugin can then freeze or crash the whole program, and it must be written in the language that the host takes. Here a plugin is another process. If it crashes or hangs, its pane or its line suffers, and your sessions go on.

2. **A file that says what there is, and nothing to register.** tmux plugins run commands at the start that change tmux, and what they changed stays behind when you remove them. We tried that and saw it. In ph the file `plugin.conf` names the command, the key and the feed. ph reads it when it needs it, so a new plugin is there at once, and when you delete the folder nothing of its command or key is left.

3. **ph draws its own frame, and a plugin only gives words.** A plugin owns its pane and can draw anything there. In the sidebar and the status line it can only say text, and ph gives it place, colour and motion. The option that lost was to let plugins draw there too. It would let each plugin look different, and one bad plugin could make the sidebar unreadable.

4. **One line that stays open, not a question every few seconds.** ph could have run a small command of each plugin again and again, as tmux does for its status line. Then the news is always late, and it costs work when nothing has changed. A feed says something when it has something to say. It also hears what happens in ph: which agent now waits, which pane has closed.

5. **Work without a pane is a row, and you answer it only in its own place.** An agent that runs in the background appears beside your other agents, and counts as waiting when it asks. When you go to it, ph opens a tab and starts the program that the plugin named for it. The option that lost was to answer from the sidebar. It is quicker, but you would approve things without having seen what they are about.

6. **ph starts the feeds, and starts one that has ended once more.** The option of starting them by hand lost, since then they never run. The option of starting them again and again lost too, since a broken one would loop all day. After the second end its line says `ended`, and one command starts it.

7. **Our own small file format, not that of Claude Code and Codex.** Those two share a format for plugins, and one folder does install in both. But neither would run ph's part of it or check it, so it would bring ph nothing. Such a plugin can still lie in the same folder.

8. **No installing from the internet yet.** A plugin is a folder that you or your own agent put there. Fetching plugins of strangers needs an approval step first.

This is how decisions 4, 5 and 6 work together when a job in the background asks you something:

![From a job that asks to your answer, in order](pictures/waiting.png)

```mermaid
sequenceDiagram
    participant jobs as The list of jobs
    participant feed as The feed
    participant ph
    participant you as You
    feed->>jobs: looks
    jobs-->>feed: a job asks something
    feed->>ph: a row, it waits
    ph->>you: sidebar, count, notice
    you->>ph: C-a N
    Note over ph: opens a tab, and only now starts the job's program
    ph->>you: the question
    you->>ph: your answer, typed there
```

## 3. The interface

**Is it an SDK?** No. There is no library to import and nothing of ours in your program. The interface is three things: a text file with nine possible words, a few variables that ph gives your program, and the commands of ph itself, which any program can call. All of it is explained on **one page** of about 130 lines, and that page is what an agent reads:

```sh
ph view docs/plugins.md
```

**The words of `plugin.conf`:**

| Word | What it says |
|---|---|
| `about` | one line for the help |
| `run` | the program behind `ph NAME` |
| `view` | the program that draws |
| `key` | the key that opens the view, pressed after `C-a` (hold Control, press `a`, let go) |
| `place` | where it opens: a popup if you say nothing, else `right`, `below` or `tab` |
| `size` | how large the popup is, in percent of the window |
| `opens` | kinds of file that `ph view` opens with this plugin, such as `gltf glb` |
| `feed` | the program that stays on |
| `test` | the program that shows that the plugin works |

**The commands for plugins:**

| Command | What it does | Who uses it |
|---|---|---|
| `ph NAME` | runs the plugin's command | you |
| `ph plugins` | lists each plugin: its key, whether its feed runs, what it shows now, and what is wrong with it | you, and an agent |
| `ph plugins --json` | the same for a program to read | an agent |
| `ph plugins restart NAME` | starts its feed, after a change or when it has ended | both |
| `ph plugins test NAME` | runs the plugin's own test, in a ph that you do not see | an agent, and you |
| `ph press "C-a t"` | presses a key as you would, or says why nothing opens | an agent |
| `ph feed NAME` | the open line to ph, called by the feed program | a plugin |

### The whole of the smallest real example

It lists the open tasks of a folder, as a command and in a popup. These are two files in `~/.ph-dev/plugins/todo/`. The folder `~/.ph-dev` belongs to the **staging copy**, a second ph beside your real one, for trying things.

`plugin.conf`:

```
about = the open tasks of this folder
run = ./tasks
view = ./tasks --view
key = t
size = 60x50
```

`tasks`:

```sh
#!/bin/sh
grep -rn --exclude-dir=.git TODO . | head -20
[ "$1" = --view ] && read -r _
exit 0
```

- **The name `todo`** is stated nowhere. It is the name of the folder, and that makes the command `ph todo`.
- **`run = ./tasks`** is what `ph todo` runs. `./` means the plugin's own folder, where the program lies. But it runs in the folder that you are in, so it lists your tasks and not its own.
- **`view = ./tasks --view`** is what the key opens. It is the same program with one word more, `--view`. That word is ours and means nothing to ph.
- **`key = t`** makes it `C-a t`. If ph has a use for that key itself, ph keeps it, and `ph plugins` says so.
- **`size = 60x50`** is 60 percent of the width and 50 of the height.
- **`#!/bin/sh`** says which language this is. It could be Python, or a finished program in any language.
- **`grep ...`** looks for the word TODO in all files here, except in git's own folder, and `head -20` stops after 20 lines.
- **`[ "$1" = --view ] && read -r _`** waits for Enter, but only in the popup. Without it the popup would be gone before you could read it.
- **`exit 0`** says that all went well, also when nothing was found.

![The popup with the open tasks](pictures/todo.png)

### Questions that come up

**What runs my program?** macOS does, as a process of its own, started by ph. A command gets your terminal. A view gets a new pane. A feed gets no terminal at all.

**What does ph give it?** Five variables. `PH_BIN` is the path of this ph, to call it with. `PH_PLUGIN` is the plugin's name. `PH_DIR` is ph's folder. `PH_SOCK` is the file through which one reaches this ph, which `PH_BIN` uses by itself. `PH_PANE` is the name of the pane, if it runs in one. The variables that you set in your shell reach a command, but not a view or a feed, since ph starts those and not your shell.

**Can it do everything that ph can?** Yes, every command of ph works from it: list the panes, read one, open one, type into one. There is one brake: it may not open a popup or take the focus while you work elsewhere. It gets that right once, each time you have typed in its own pane.

**Is the feed as easy as the command?** No, and this is the one uneven place. A command or a view needs no word of ours. A feed must keep a line open and write it in JSON, a common way to write data down. In Python that is about ten lines before anything of your own begins. A small library would hide them, but then it must exist for each language, and be taught and kept up to date. The three agents that wrote plugins for us did not need one.

## 4. What building looks like

Take `disk`, which is in the repository and works. It opens the disk explorer, and says in the sidebar how much space is free.

**Step 1: give a finished program a command and a key.** The disk explorer was built before there were plugins, and nothing in it was changed. This is all of the plugin so far:

```
about = what takes the space in a folder
run = disk-usage
view = disk-usage
key = D
```

Now `ph disk` and `C-a D` work. For many tools this is the end.

**Step 2: say something all the time.** One more line, `feed = ./feed`, and this program beside it:

```sh
#!/bin/sh
while :; do
    df -h "$HOME" | awk 'NR == 2 { printf "{\"op\":\"entry\",\"text\":\"%s free\"}\n", $4 }'
    sleep 60
done | "$PH_BIN" feed disk > /dev/null
```

- **`while :; do ... sleep 60 ... done`** does the same once a minute, for as long as ph runs.
- **`df -h "$HOME"`** is the Mac's own command for free space, and **`awk`** takes the fourth word of its second line. Out comes `{"op":"entry","text":"120Gi free"}`.
- **`"op":"entry"`** means: this is my line in the sidebar. There are two more, `status` for the status line and `row` for work without a pane.
- **`| "$PH_BIN" feed disk`** sends each line to ph. The line in the sidebar lives as long as this program does.
- **`> /dev/null`** throws away what ph tells back, since this plugin does not care what happens in ph.

**Step 3: show work that runs elsewhere.** A feed can say this, here for a made-up nightly build:

```
{"op":"row","pane":"job-7","name":"nightly build","state":"blocked","kind":"question","text":"which branch?","cwd":"/tmp","argv":["/bin/sh","-c","echo main or dev?; read -r a; echo $a it is; exec cat"]}
```

`pane` is a key by which you name the row again later. `state` is how it is, and `blocked` means that it waits for you. `text` is its question. `argv` is the program that ph starts when you go to the row, in the folder `cwd`. For a real agent that would be the command that opens its session.

**Step 4: try it.** In the staging copy, with the eight plugins that we use for trials:

```sh
sh .github/adrs/003-plugins/try-it.sh
make -C agentic-multiplexer dev-reinstall
ph --dev
```

The first puts the plugins in place, the second builds ph and restarts the staging copy, and the third opens its window. There, type `ph look sidebar=on > /dev/null; ph plugins`. Your real ph is not touched.

### How an agent does it

You say what you want and give it the page. In our trials one task was: "each job of this file is a row in the sidebar, a job that asks counts as waiting, and going to it shows the end of its log". The agent had that, the page and a running ph.

![The loop of an agent that writes a plugin](pictures/loop.png)

```mermaid
flowchart TD
    write["The agent writes<br/>plugin.conf and a program"]
    list["ph plugins"]
    open["ph press, ph NAME<br/>opens it as you would"]
    read["ph read, ph ls --json"]
    you["You look and feel"]
    write --> list
    list -->|text: each problem and what to do| write
    list -->|no problem listed| open
    open -->|text: why it did not open| write
    open -->|its pane is there| read
    read -->|text: what the pane shows, each state| write
    read -->|the text is as expected| you
```

**An agent gets text back, and no picture.** `ph plugins` tells it what is wrong and what to do. `ph read` gives it the letters on a pane. That is enough for lists and rows. For a view that draws pictures it has to use the tools of what draws them, such as those of the 2D engine.

Three agents did this, for a table viewer, a list of who waits, and the jobs. Each took 12 to 14 steps and two to three minutes. The programs have 171 to 225 lines, and all three worked when I used them.

## 5. How its work is verified

**It is strong for the plugin system, and for a plugin that you write it is as good as the test that its author gives it.**

![What checks the plugin system, and what checks a plugin](pictures/checks.png)

```mermaid
flowchart TD
    flows["30 workflows<br/>drive the real ph"]
    fresh["Fresh agents<br/>write a plugin from the page"]
    real["Real tools<br/>eight run as plugins"]
    system["The plugin system"]
    guard["ph itself<br/>refuses wrong rows and lines"]
    yours["A plugin of yours"]
    author["Its author<br/>gives it a test"]
    flows -->|it does as written| system
    fresh -->|it can be learned| system
    real -->|it is enough| system
    system -->|carries| yours
    guard -->|catches wrong form| yours
    author -->|only that catches wrong facts| yours
```

**What is strong.** 30 workflows run against the real ph, with nothing replaced inside it. A workflow is a list of steps: start something, press a key, and say what must be on the screen. These are four lines of a real one, where `F` is a feed named `branch`, `G` is another one named `other`, and row 29 of the screen is the status line:

```
type F "{\"op\":\"status\",\"text\":\"main\"}\r"
expect T.row.29~=" branch main"
kill G
expect T.row.29!~="other"
```

They cover the broken cases too: a feed that ends early, a wrong row, a plugin that wants the focus, a restart of ph in between. They run before every change of ph is merged. One other check compared the lists of ph after 840 random changes of rows, and they agreed.

**What is hardcoded or thin:**

- **The steps look for given words in a given row of the screen.** If we move the status line, those workflows fail though nothing is broken. That costs us work, and does not hide a fault.
- **They look at letters and not at the picture.** Colour, motion and flicker are not checked. I looked at pictures that a stand-in for the Ghostty window drew. **Nobody has checked it in a real window.**
- **A plugin that you write has no test until its author gives it one.** ph refuses what has the wrong form, such as a row without a state. It cannot know that "3 open" should have been 4. An agent can look at its own plugin with `ph read`, but nothing keeps that look and repeats it after the next change.
- **The trials were three agents and three tasks.** That shows that the page can be learned from. It does not show how often it fails.

**The better way:** a plugin carries its proof with it, and `ph plugins test NAME` runs that. You said yes, and it is built since 2026-12-26: a line `test` in `plugin.conf` names a program, and ph runs it in a ph that you do not see. Of our own plugins only `detached` has a test so far.

## 6. What the demos and trials taught

They were chosen to pull at different parts of the system. To see one, use step 4 above and press its key.

| Built or tried | What it was to test | What it taught, or which limit it found |
|---|---|---|
| `worktrees` and `disk` (`C-a W`, `C-a D`) | whether a finished tool needs anything at all | It does not. But counting many worktrees takes 14 seconds of a processor core, so a feed must be tried on real data. This one now counts at most every 15 minutes |
| `models`, the 3D viewer | opening a kind of file | One line is enough. A viewer that cannot start without a file should have no key |
| `detached`, made-up background agents | rows, and answering | They fit into all lists and the count with little code. The limit: ph cannot know that a question is over, so the source has to say so |
| Four views of the 2D engine: `home`, `timeline`, `blocks`, `build` | pictures, tabs, popups, a restart | All ran with nothing changed in ph. The limits: they draw on when nobody looks, and a view starts again after a restart of ph |
| `mascot`: a ghost over the window that says who waits for you. `ph mascot "words"`, `C-a G`. Needs macOS, Ghostty and Apple's command line tools. It lies with [its own project](research/the-ghost-as-a-plugin.md) and does not come with ph | something that has no place of its own | It works, but only since it brings a macOS window of its own. Plugins have no layer over the panes, no click outside of their own pane, and at the time no news of the whole list of who waits, which they have now |
| Three plugins by fresh agents | whether the page is enough | It is. Their questions were never how to write a line, but what happens at the edges, such as a file that is missing |

## 7. Limits of the product

- **What a plugin says may be wrong, and ph cannot tell.** You would see a wrong number or a row that still waits though you answered it. It matters for rows, since you act on them.
- **A feed that ends twice stays ended.** ph starts it once more after a minute. If it ends again you see `ended` in the sidebar, and its rows say `unknown`. You lose news from that plugin until you type `ph plugins restart NAME`. In our trials it happened only when we broke one on purpose.
- **A view does not know that you have looked away.** The moving views go on drawing in a hidden tab and cost battery. You said yes to a signal for this on 2026-12-26. It is being built in ph, and each view then has to listen to it.
- **A popup keeps nothing.** When it closes, its program ends, and what it had worked out is gone. For a scan of a large folder you wait again. A view in a tab does not have this limit.
- **A view in a tab or beside a pane starts again after a restart of ph.** For something that only shows, you notice nothing. A program that does something, such as a build, would do it twice. So that kind should be a command, as `build` is.
- **An upgrade of ph can take a plugin's key.** ph's own keys win. The key then does something else, and only `ph plugins` says why. Capital letters are the safer choice.
- **At most 100 rows wait unopened for all plugins together.** More are refused. Each costs a small idle program, so it is a guard against a faulty plugin and not something you should meet.
- **Take plugins only from people you trust.** A plugin can read, change and delete what you can.
- **Speed is not a limit that we have found.** With ten plugins and two feeds, typing and printing were as fast as without.

- **Nothing of a plugin can float over your panes.** It has its own pane, a popup, and words in ph's frame. The ghost gets round it with a macOS window, which works only over Ghostty, and there a click on the ghost cannot take you to the session that waits.
- **If you drag something in a pane and let go over another pane, the program does not hear that you let go.** The thing you dragged goes on sticking to the pointer. It concerns the 2D views, and it is a fault to mend.

## 8. What we learned

- **The simplest form was enough.** We tried herdr, tmux, `gh`, git, DuckDB, Claude Code and Codex first. In none of those that are nearest to ph did a plugin need a library.
- **Four wishes were one.** A line in the sidebar, a word in the status line, rows and news looked like four features. One open line carries all of them.
- **A row should be a pane that has not begun.** That gave us the lists, the key to the next that waits, and the notices almost for free.
- **The faults are at the edges.** All serious ones were about what is not there: a refused row, a feed that ended before its first word, a session that is gone.
- **A page for agents must say what happens when things go wrong.** They write the normal case right without help.

## 9. What could come next

**What you asked for, and where it stands:**

| You asked for | State |
|---|---|
| Anyone can write a plugin, for commands and for the screen | Built |
| Real uses built in, to prove it | Built, eight of them |
| Anyone can install a plugin | Not built. It is [phase 2](plan/proposed-phase-2.md), which waits for your yes |
| The link to each kind of agent could be a plugin too | Partly. An agent can report its own name and state from outside. Finding its old sessions and its logo are still part of ph |
| The ghost as a use case for plugins | Written as a plugin by its own session, with a macOS window of its own. Without that window it cannot be done today, see below |
| The Markdown reader as a plugin | Not done, with your yes. It comes with ph, and a plugin for Markdown files can take its place |

**Candidates, in the order I would take them:**

1. **The signal that nobody looks,** decided and in work.
2. **A test for a plugin,** as in part 5, and **one more start for a feed that has ended.** Both built.
3. **Real background agents** in place of the made-up ones. This waits for the meta-harness, your project that runs agents in the background.
4. **One thing that floats over the panes,** for the ghost. A plugin would give pictures and the words of the bubble, and hear when you press it. ph would do the drawing, the dragging and the rest, so that a faulty plugin cannot hide your screen or take your clicks. You said yes to it, and nothing of it is built.
5. **The list of who waits as news for a feed.** Today a plugin has to ask for it again and again. It is small, and useful without the ghost. Built.
6. **A new kind of agent as a plugin,** with its logo and its old sessions.
7. **Installing from git,** with an approval that is asked again when any file changes. This is the heart of [phase 2](plan/proposed-phase-2.md).

**What would test it hardest:** the real background agents, since there a wrong row costs you a decision. After that, a plugin that changes its rows many times a second, such as a run of hundreds of tests. We have not measured where that becomes slow.

## 10. Decisions

**Design choices,** made on purpose and not left undone:

- Plugins are separate programs, and never code inside ph.
- A plugin never draws in ph's own frame.
- A question is answered only where it is asked.
- ph checks form and not truth.
- The 2D and 3D engines stay programs of their own, which work without ph.

**Decided by you on 2026-12-26:** the plugins stay in the staging copy until you have reviewed them, and ph gets the signal that nobody looks.

**Answered by you on 2026-12-26,** in your words:

- **A plugin may carry its own test.** Yes. Built: `ph plugins test NAME`.
- **ph starts a feed that has ended once more.** Yes. Built: a minute after it ended.
- **A plugin may put one thing over your panes.** Yes. The session that builds ph does it, and when is open.
- **Other people will write plugins.** Yes, "that's the whole point". This is phase 2, and [the plan for it](plan/proposed-phase-2.md) waits for you.

**One question is left. Shall a plugin be able to teach ph a new kind of agent?**

An agent here is a program such as Claude Code. ph knows three of them today: **Claude Code, Codex and Copilot.** Of those it knows how to find their old sessions, how to open one again after a restart, and which logo to show. For Claude Code and Codex it also sees when they work and when they wait for you. Copilot does not tell.

**An example.** Tomorrow you want to try Gemini CLI, Google's agent. It runs in a pane of ph already, as any program does. But ph takes it for just some program: no logo, `ph find` does not find what you talked about with it, and after a restart of ph your talk is not opened again.

- **With yes,** somebody writes a small plugin named `gemini`. It tells ph where Gemini keeps its sessions, which command opens one again, and its logo. From then on it is treated as the other three, and ph itself was not changed.
- **With no,** the same knowledge is built into ph, by the session that builds ph, once for each new agent.

I recommend to wait until there is an agent that you really want to use and that ph does not know. Then we see what such a plugin has to say, and do not guess it. If other people are to use ph with agents of their own, the answer becomes yes.

**Small choices, and how to undo them:**

| Choice | Instead | To undo it |
|---|---|---|
| Worktrees are counted at most every 15 minutes | each minute, at a quarter of a processor core all day | change the number in the last line of its feed |
| After a restart of ph, a job that still waits notifies you again | silence, which could hide a new question | a small change in ph |
| The words of several plugins in the status line stand in the order of their names | the order in which they started, which changes | a small change in ph |
| Capital keys `W D B H T` for our plugins | any key that ph does not use | the `key` line of each plugin |

## 11. Where to read more

- [The page for authors](../../../docs/plugins.md): everything about the interface, for you and your agents.
- [Phase 2, plugins of other people](plan/proposed-phase-2.md): the proposed plan.
- [The decisions in full](adrs/ADR-001-plugins.md), and [what we tried first](research/round-1-findings.md) in seven other systems.
- [What surprised us while building](learnings/build-learnings.md), one line each.
- [The 2D views as plugins](research/plugins-of-the-2d-engine.md).
- [The ghost as a plugin](research/the-ghost-as-a-plugin.md): what it needs, and which of that is worth adding for all.
- [The plugins that come with ph](../../../plugins), each a small folder.
