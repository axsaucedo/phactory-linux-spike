# Write a plugin for ph

ph is a terminal multiplexer for agents. A plugin gives it a command, a key that opens a program, a program that `ph view` opens a kind of file with, or a feed, which shows something in ph all the time. It is a folder with a file `plugin.conf`, and with programs of its own in any language if it needs them. There is nothing to import, to register or to reload.

## A first one

```sh
mkdir -p ~/.ph/plugins/todo
cat > ~/.ph/plugins/todo/plugin.conf <<'END'
# lines of key = value
about = the open tasks of this folder
run = ./tasks
view = ./tasks --view
key = t
size = 60x50
END
cat > ~/.ph/plugins/todo/tasks <<'END'
#!/bin/sh
grep -rn --exclude-dir=.git TODO . | head -20
[ "$1" = --view ] && read -r _
exit 0
END
chmod +x ~/.ph/plugins/todo/tasks
ph plugins
ph todo
```

`C-a t` now opens it over the tab, about the folder of the pane in front, and Enter ends it.

## plugin.conf

The folder is `~/.ph/plugins/NAME/`, or `$PH_DIR/plugins/NAME/` if that is set. NAME is letters, digits, `-` and `_`. `ph NAME` is ph's own if ph has a command of that name, so choose one that `ph help` does not list.

| Line | Means |
|---|---|
| `about` | One line for `ph help` and `C-a ?` |
| `run` | What `ph NAME ARGS` runs, with ARGS after it, in the folder and the terminal it is called from. Its exit code is the command's |
| `view` | A program that draws in a terminal. The key opens it in the folder of the pane in front |
| `key` | One character, pressed after ph's prefix (`C-a`), but not Space or Tab. A key that ph has is not taken, and of two plugins with a `view` the first by name has it. `ph keys --json` lists ph's; they grow, so a capital letter is the safe choice |
| `place` | Where the key opens the view: `popup` (when left out), `right`, `below` or `tab`. One in a popup is closed by the same key. Anywhere else it is there once, and the key goes to it |
| `size` | Of the popup that the key opens, width x height in percent of the window: `80x60`. `ph view` has a size of its own |
| `opens` | Kinds of file, by what follows the last dot of their names, in capitals too: `gltf glb`. `ph view FILE` opens these with `view` and the whole path of the file after it, in place of ph's own way. Of a file that is not there ph says so itself; an empty one reaches the plugin. `--print` and `--diff` stay ph's. When the plugin itself asks `$PH_BIN view FILE` for such a file, it gets ph's own way, so it can hand one back. The program is told of the page: see [the program of a page](#the-program-of-a-page) |
| `feed` | A program that ph starts when it starts, and that goes on: see below |
| `test` | A program that shows that the plugin works, for `ph plugins test NAME`: see "Give it a test" |

Words are split at spaces and no shell reads them, so quotes, `~` and `$HOME` do not work: put those in a script. A word that begins with `./` is a file in the plugin's folder, and must be executable. Any other program is looked for on the `PATH`, for the key and the feed on the one that ph was started with. Those two do not get the variables of the person's shell either: write `view = /usr/bin/env NAME=VALUE program` for one that needs one. The files are read each time, so a change counts at once. A line that ph does not know is ignored, of two lines with the same name the first counts, and `ph plugins` says so.

## What a program is given

`PH_BIN` (this ph: call it and not `ph`), `PH_PLUGIN` (NAME), `PH_DIR` and `PH_SOCK`, and in a pane `PH_PANE` (its name). A program that a command started outside of ph has no `PH_PANE`. Every command of ph works from a plugin: `$PH_BIN help` lists them, `$PH_BIN help COMMAND` tells of one. Often used: `ls --json` (every pane with its state, folder and program), `read PANE`, `new COMMAND`, `send PANE TEXT`, `view FILE`.

**It may not get in the person's way.** A popup, the focus, a tab, a zoom, a pressed key, a moved pane or tab, or another layout is refused with exit code 1, unless the person has typed in the plugin's own pane since the last of these, and that pane is in front. The key that opened a view counts as typing. What `new` opens leaves the focus where it is. This is against mistakes, not against a program that means harm: a plugin runs with all the rights of the person, so read one before you use it. Do not open a popup from a command that goes on in the background. One thing that the rule does not do:

- A pane that a plugin opens with `new` is an ordinary pane: its program has no `PH_BIN` or `PH_PLUGIN` and is not held back, so that an agent can be started there. Call `ph` in it.
A view beside a pane or in a tab runs again after a restart of ph, as `plugin.conf` says then, and one in a popup does not. So a view that does something, and does not only show it, does it a second time: a build monitor would start its build again. Put such a program in `run`, or let it ask before it begins. A view closes when its program ends. If it fails, it stays and shows what it printed, with its exit code. Let `q` and Escape end it: in a popup ph closes on Escape itself only when the program is on the normal screen. Read the size of the terminal again when it changes, and try it in 60 columns and 15 rows. Keep files of your own in `$PH_DIR/plugins-data/NAME/`, which you make, and not in the plugin's folder.

A pane can be given variables: `ph new --env NAME=VALUE COMMAND`, and `ph popup` too. Those of a pane in a tab come back after a restart of ph, so they are saved in plain text: no passwords.

### The program of a page

A program that `ph view` starts for a line `opens` has the file as its last argument, and these variables. It may ignore each of them:

| Variable | What it is |
|---|---|
| `VIEW_NOTES` | The file for the person's comments, which ph hands on when the page closes. Add lines `FILE:LINE: words`. What stands there when the page is closed is what the person said |
| `VIEW_SENT` | A file with what was said of this page before |
| `VIEW_LINE` | The line to begin at, 0 for none |
| `VIEW_THEME` | The three colours of the theme, `rrggbb` with commas |
| `VIEW_EDIT` | The command that edits the file, to tell somebody who tries to change it |
| `VIEW_RUN` | A command that takes a block for a shell on its input and runs it beside the page. ph refuses it unless the person has just pressed a key there |

`shipped/editor/` in ph's repository uses all of them: it comes with ph and shows Markdown, by a script of one line. Your own plugin with `opens = md` goes before it.

## Beside the phantom

The host user names what stands on the right of the phantom, and only two things can: a plugin that comes with ph, which today is the Phactory Floor (`ph set panel=floor`, in `shipped/floor/`), or a program by its path (`ph set panel=/path/to/program`). A plugin in `~/.ph/plugins` cannot be named there, also not one called `floor`: that pane gets the keys that answer a permission, and any session can put a folder there. `ph floor` is ph's own command, so `ph plugins` tells you to rename such a folder. What a program there is told, and how it hands on an answer, is in `docs/protocol.md`, "The page of its tasks".

The phantom puts a card up with the same program, by its whole path, which ph tells it at each start: `~/.local/share/ph/shipped/floor/bin/board add`.

## Show something all the time: a feed

`$PH_BIN feed NAME` stays connected: it reads one JSON object from each line of its input, and prints one for each thing that happens. This is a whole feed, with `feed = ./free` in `~/.ph/plugins/free/plugin.conf`. Put it beside that as `free`, `chmod +x` it, and `ph plugins restart free` starts it:

```sh
#!/bin/sh
while :; do
    df -h "$HOME" | awk 'NR == 2 { printf "{\"op\":\"entry\",\"text\":\"%s free\"}\n", $4 }'
    sleep 60
done | "$PH_BIN" feed "$PH_PLUGIN" > /dev/null
```

ph starts it in the plugin's folder, once, when ph starts, and ends it and all that it started when ph ends, but not a program that makes a session of its own (`setsid`, a daemon): that one outlives ph, one more at each start, so do not. What it prints to its error output is in `$PH_DIR/plugins-data/NAME/feed.log`. If it ends, the sidebar says `ended`, and a minute later ph starts it once more. If it ends again it stays ended, so that a broken one cannot loop. `ph plugins restart NAME` starts it at once, also one that was just written or changed, and gives it that one more start again. There is one feed of a name at a time. It ends when its input ends. A line has at most 16 MB: a longer one ends the connection.

You write:

```
{"op":"entry","text":"3 open"}
{"op":"status","text":"the build is red"}
{"op":"float","picture":"iVBORw0KGgo...","shape":["....#####.","...#######","..########",".########.","...##.##.."],"place":[80,3]}
{"op":"float"}
{"op":"row","pane":"job-7","name":"nightly build","state":"blocked","kind":"question","text":"which branch?","cwd":"/tmp","argv":["/bin/sh","-c","echo main or dev?; read -r a; echo $a it is; exec cat"]}
{"op":"row","pane":"job-7","state":"closed"}
```

- **`entry`** is a line in the sidebar with the plugin's name and at most 12 characters. A new ph has no sidebar: `ph set sidebar=on` shows it, and `ph plugins` says without it what an entry says. Enter on it opens the plugin's view, and says so if it has none.
- **`status`** is at most 60 characters in the status line, when ph has nothing to say there. Empty takes it away.
- **`float`** is a picture above the text of all panes, and there is one in all of ph: the first plugin that asks has it. `picture` is a PNG in base64 of at most 1 MB and 200000 pixels, as 1000 by 200, and what is clear in it shows the text under it. Leave it out to keep the one before. `shape` is a row of characters for each row of cells that it covers, at most 5 rows of 40: `#` takes the mouse, in at most 50 cells, and `.` leaves it to the pane. ph fits the picture into that box, so make it for cells that are twice as high as wide. `place` is its column and row in the window, and may be between two cells, so it can glide. ph keeps it off the tab row, the status line and the sidebar, and hides it by itself while a popup or a list is open, while a tab gets a name, while the person selects, where the cursor is, in the tab of the phantom and over a pane that asks. It never has a key. You hear `{"event":"float","is":"among","panes":[[1,2,58,36],[61,2,58,36]]}`: column, row, width and height of the inside of each pane in front, at the start and when that changes. Stop inside of one, since ph draws over the lines between them. A press on a `#` is `"is":"held"`, then come `"moved"` and `"dropped"`, each with `at`, the cell of the mouse. To let it follow, say its new place. Say all of it again when something changes; the second line above takes it away.
- **`row`** is something that runs without a pane, an agent elsewhere for example. ph lists and counts it as it does an agent's pane, and notifies when it asks. `pane` is its key, which no other pane may have, nor may it be a name that ph uses itself: `phantom`, `p` and a number, or one that begins with `-` or `+`. `state` is `working`, `blocked`, `done` (which shows as `idle` once the person has seen it), `idle`, `error`, `unknown`, or `closed` to take it away. `kind` says what a blocked one wants: `question`, `permission` or a word of yours, and `text` its words. Say all of it again when something of it changed, and only then. `argv` runs in a new tab when the person goes to the row, in `cwd` and with the variables in `env` (an object, saved in plain text). `cwd` is a whole path of a folder that is there, or ph refuses the row; `~` does not work. From then on the row is that pane: what you say of it still counts, `closed` does not end it but `ph close KEY` does, and after a restart of ph its tab is there again and runs `argv` again. `ph focus KEY` goes to a row, and `ph plugins --json` says which are `open`. Nobody can answer from a row, only in the pane. Also `parent` (the pane or row that started it, which may also come later; the sidebar names it after an arrow and still puts those first that wait) and `children` (`docs/protocol.md`, section 13). At most 100 that are not open.

Entry, status and float go when the feed ends. Its rows stay and say `unknown`, so that nobody takes an old state for a new one. When a feed of that name connects, the rows that are not open go away, so say all that there are at the start. They are new to ph then: one that still asks notifies again. One that the person has opened stays, and is yours again when you say its key.

ph refuses a wrong row and goes on with the next. The old one stays as it was, so say it again once it is right. The answer begins with its key, and `ph plugins` shows the last one.

You read:

```
{"event":"opened","pane":"p4","parent":"","state":"none","kind":"","message":"","tab":2,"program":"bash","folder":"/path","since":1798247540}
{"event":"state","pane":"p4","state":"blocked","kind":"permission","message":"run make?", ...}
{"event":"focus","pane":"p4", ...}
{"event":"closed","pane":"p4"}
{"event":"run","name":"nightly","pane":"p9","run_id":"...","outcome":"ok"}
{"event":"waiting","rows":[{"pane":"p4","who":"fix the cart","group":"holds","state":"blocked","kind":"permission","message":"run make?","needs":"","tab":2,"tab_name":"shop","waiting_since":1798247540}]}
```

`waiting` is who waits for the person now, the whole list with the newest first: at the start, also when it is empty, and whenever it changes. It is that of `ph waiting --json`, without what `ph ls` says of each pane. So do not ask for it again and again. What the Mac itself needs, such as less load, is a row with an empty `pane`.

All of these are about all panes, for a feed with a name too. A blocked pane that asks something else is another `state` event. `since` is when it came into that state, in seconds since 1970, and another question does not change it. At the start there is one `opened` for each pane, so a program that only listens has the whole picture without asking again and again. For that leave the name out: any number of programs may, and it goes on when its input ends. A row of yours comes back as an event too, also when the person closed it. A line with `"ok":false` is about a wrong line of yours, and `err` says why. Read the output or send it away: a feed that has 8 MB unread is dropped. When it ends, so has ph.

This keeps a map of all panes:

```python
import json, os, subprocess
panes = {}
feed = subprocess.Popen([os.environ["PH_BIN"], "feed"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
for line in feed.stdout:
    e = json.loads(line)
    if e["event"] in ("opened", "state", "focus"):
        panes[e["pane"]] = e
    elif e["event"] == "closed":
        panes.pop(e["pane"], None)
```

## Give it a test

`test = ./check` names a program of any kind, and `ph plugins test NAME` runs it. It ends with 0 if the plugin works. ph starts another ph for it, that nobody sees and that ends with the test: with a folder of its own, a copy of only this plugin in it, its feed started, and one tab with a shell. So a test may press keys, open and close what it likes, and nothing of it reaches the person's ph.

```sh
#!/bin/sh
# The entry says how many are open, and the key shows the list.
until "$PH_BIN" plugins | grep -q 'entry: 3 open'; do sleep 0.2; done
"$PH_BIN" press "C-a t" || exit 1
P=$("$PH_BIN" ls --json | jq -r '.[] | select(.tab_name == "popup") | .pane')
"$PH_BIN" wait "$P" --text 'write the docs' --timeout 5
```

It runs in the copy of the plugin's folder with `PH_BIN`, `PH_DIR` and `PH_SOCK` of that other ph, and no input. It stands for the person, so it has no `PH_PLUGIN` and may open what a plugin may not. After 120 seconds it has failed. The rest is as always: the person's home folder, their files and their network are the real ones, so give the plugin made-up data, best in `$PH_DIR/plugins-data/NAME/`, and let a test change nothing outside of `$PH_DIR`. If `ph plugins` has a problem with the plugin, its test does not begin. When a test fails, what the feed wrote to its errors is shown.

## See them, and turn one on or off

The settings, C-a S, begin with the plugins. `p` goes to them from any setting, and back. Each has a row with one button beside its name, which Enter presses, and then what it does. One without a button says how it stands there:

| Beside the name | It is |
|---|---|
| `[ Turn off ]` | on |
| `[ Turn on ]` | off, and nothing of it runs |
| `[ Install ]` | on ph's list, and not installed. The button fetches it and opens the page of `ph plugins add`, where `y` adds it |
| `[ Update ]` | off, since its files are not what the person said yes to. The button opens the page of `ph plugins update` |
| `broken` | a folder whose `plugin.conf` cannot be read; the row says why |
| `comes with ph` | part of ph, as the editor. One of the person's own that opens the same files goes before it, and the row says so |

For the row where one is, two more keys can stand in the last line: `x` removes a plugin that was added, after a `y`, and keeps what it saved; `u` updates one of which ph's list has another version. A plugin that the person wrote has no `x`: its folder may be the only copy.

If a plugin does not come, its row says why, and what one can do, until the next try. What git said of it is in `~/.ph/log.jsonl`.

One that is turned off keeps its folder, its data and its key. Its feed ends, its command and its key say that it is off, and its files open as if it was not there. A window of it that is open stays. It is on again by the same button, also after a restart of ph. Only a key of the person's own turns one on, in a window of a terminal app that ph knows, and there is no command for either. That it is off is an empty file `~/.ph/plugins/.off/NAME`.

To open the settings fetches nothing: the rows of the list are those that were built into ph.

## Plugins of other people

```sh
ph plugins find                                         # those on ph's list
ph plugins add disk                                     # one of them
ph plugins add https://github.com/someone/todo          # a repository that is a plugin
ph plugins add https://github.com/someone/tools todo    # a folder of one
ph plugins update                                       # which have a newer one
ph plugins update todo                                  # what changed, and y takes it
ph plugins remove todo
```

The address is anything that `git fetch` takes, a folder on this Mac too. The name of the plugin is that of the folder, or of the repository. ph fetches the newest commit, or for one on the list exactly the commit that was looked at, runs nothing of it, and shows a page in a popup: what the plugin is, where it is from, what it runs and when, how much there is to read, and what is wrong with it. `r` shows its files as they are, with every hidden character as `?`. For one that is not on the list it names the lines that reach the network or could do harm. `y` adds it, and it is there at once, its feed too. Only the person's own keyboard answers there, and only once the page has stood for a second and shows its keys. An agent that runs the command asks the person with it, and nothing is added.

**One that was added is what they said yes to, or it is off.** ph keeps a fingerprint of each of its files in `~/.ph/plugins/.added/NAME` and looks at them each time the plugin is used. If a file is another, is new or is gone, its command, its key, its files and its feed do not start and say so, until `ph plugins update NAME` has shown the change and got a `y`. A feed that runs at that moment goes on until it ends. So:

- Write what the plugin keeps to `$PH_DIR/plugins-data/NAME/`, and never into its own folder.
- A plugin in Python leaves no `__pycache__` there, since ph sets `PYTHONDONTWRITEBYTECODE` for it.
- Links and built programs: ph takes no plugin with a symbolic link in it, and the page says of a built program that nobody can read it. At most 20 MB.

`ph plugins remove` ends the feed and deletes the folder. What the plugin saved stays, and ph says where. If somebody had changed the files of one, `remove` and `update` keep them in `plugins-data/NAME/changed-...`.

A folder that you made or copied there yourself has no fingerprints. You change it as you like, and ph never deletes it. To make one that was added your own, delete its file in `.added`.

**The list** is the folder `plugin-list/` in ph's repository, with a file for each plugin that somebody has read, and is built into `ph`. Its README says how to propose one: `ph plugins check ADDRESS [FOLDER]` writes the file, a reader adds one sentence on what the programs really do, and the owner of ph says yes to each. If the files that come are not those, nothing is added. `update` takes the version of the list and nothing newer.

This is no cage: a plugin runs with all the person's rights. The check is against a plugin that changes after the yes.

## Check it

```sh
ph plugins              # its command, its key, its kinds of file, its feed, what that shows now and its last wrong line, and each problem with what to do
ph plugins --json       # the same for a program
ph plugins test todo    # its own test, if it has one
ph help todo            # its about line
ph todo; echo $?
ph press "C-a t"        # opens the view as the key does, or says why not; also with no window of ph open
ph ls --json            # the view is a pane there; one in a popup has "tab_name": "popup"
ph read PANE            # what it shows
ph send PANE --key Enter
```

Five are in `plugins/` of ph's repository: `models` and `phossil` are only a manifest, `disk` and `worktrees` have a view and an entry, and `detached` has rows, from a file of made-up sessions. `worktrees` counts at the start and then at most every 15 minutes, since a look at many worktrees is slow. Copy a folder to `~/.ph/plugins/` to use it; the first line of each says which program it needs.