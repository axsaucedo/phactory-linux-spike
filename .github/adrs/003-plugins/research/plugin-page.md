# Write a plugin for ph

ph is a terminal multiplexer. A plugin adds a command, a key, a view, or something in ph's sidebar and status line. It is a folder with a file `plugin.conf` and programs in any language. There is nothing to import and nothing to register.

## The folder

`$PH_DIR/plugins/NAME/` (`PH_DIR` is `~/.ph` if it is not set). NAME is letters, digits, `-` and `_`, and is the command: `ph NAME`. A name that ph uses itself never reaches the plugin; `ph help` lists them.

```
# plugin.conf: lines of key = value
about = the open tasks of this folder
run = ./tasks
view = ./tasks --view
key = t
place = popup
size = 80x70
```

| Line | Means |
|---|---|
| `about` | One line for `ph help` |
| `run` | What `ph NAME ARGS` runs, with ARGS after it, in the caller's folder and terminal. Its exit code is the command's |
| `view` | What the key opens: a program that draws in a terminal, in the folder of the pane in front |
| `key` | One character, and may be left out. The person presses ph's prefix (`C-a`), then it. If ph or another plugin has it, `ph help` says so and the plugin gets none |
| `place` | Where the view opens: `popup` (the default), `right`, `below` or `tab` |
| `size` | Of a popup, in percent: width x height |

Words are split at spaces and no shell reads them, so quotes do not work. A word that begins with `./` is a file in the plugin's folder; make it executable. A script finds its interpreter by the `PATH` ph was started with, so `#!/usr/bin/env python3` works. Nothing is cached: change a file and use it again.

## What a program is given

`PH_BIN` (ph itself: call this, not `ph`), `PH_PLUGIN` (NAME), `PH_DIR`, `PH_SOCK`, and in a view also `PH_PANE` (its pane). Every ph command works from a plugin: `$PH_BIN help`, and `$PH_BIN help COMMAND` for one. Useful: `ls --json` (all panes with state, folder, program), `read PANE`, `new --no-focus COMMAND`, `focus PANE`, `view FILE`. A plugin may open a popup or move the focus only after the person has typed in its own pane.

A view ends when its program ends. Let `q` and Escape end it: ph closes a popup on Escape itself only when the program is on the normal screen, and then ends it with a hangup. Keys arrive as in any terminal. Read the size of the terminal again when it changes. Keep files of your own in `$PH_DIR/plugins-data/NAME/`, which you create, not in the plugin's folder.

## Show something in ph all the time: a feed

`$PH_BIN feed NAME` stays connected. Write one JSON object per line to its input; read one per line from its output. Its entry and status text go when it ends. Its rows stay, as `unknown` and "NAME is gone", until a feed of that name is back or the person closes them, so close them yourself before you end on purpose. A second feed of a name is refused with exit code 1. ph does not start it: give the plugin a command such as `ph NAME feed` that the person starts.

You write:

```
{"op":"entry","text":"3 open"}
{"op":"status","text":"build is red"}
{"op":"row","pane":"job-7","name":"nightly build","state":"blocked","kind":"question","text":"which branch?","cwd":"/path","argv":["/usr/bin/tail","-f","/path/log"]}
{"op":"row","pane":"job-7","state":"closed"}
```

- `entry`: a line in the sidebar with the plugin's name and this text, 12 characters at most. Enter on it opens the view, which gets no arguments: leave what it needs in your data folder.
- `status`: 60 characters at the left of the status line. Empty takes it away.
- `row`: something that runs elsewhere, listed as an agent's pane is. `pane` is its key (say it again to change the row, and say everything each time). `state` is `working`, `blocked`, `done`, `error`, `idle`, `unknown`, or `closed` to remove it. Send a row when it has changed, not all the time. `argv` is run in a new tab when the person opens the row, not before. From then on the row is that pane: `closed` does not end it (`$PH_BIN close KEY` does), and if the person closes it you hear `closed` and the row is gone until you say it again. Also `parent` (the key of the row that started it) and `env` (an object). At most 100.

You read, one for each thing that happens, and at the start one `opened` for each pane there is:

```
{"event":"opened","pane":"p4","state":"none","folder":"/path"}
{"event":"state","pane":"p4","state":"blocked","kind":"permission","message":"run make?"}
{"event":"focus","pane":"p4","folder":"/path"}
{"event":"closed","pane":"p4"}
{"event":"run","name":"nightly","run_id":"...","outcome":"ok"}
```

A row you make comes back as an event too. A line with `"ok":false` is about a wrong line of yours, and `err` says why. Always read the output, or ph closes the feed. When the output ends, ph has gone: end too.

## Check it

```
ph help | tail                # is it listed, has it got its key
ph NAME; echo $?
ph help NAME                  # prints its about line
ph press C-a KEY              # opens the view as the key would, in the window of the person: one must be open
ph ls --json                  # the view is a pane there; a popup has "tab_name": "popup"
ph read PANE                  # what the view shows
ph send PANE j                # type into it, or --key Escape
ph close PANE
ph look sidebar=on            # to see the entry and rows; no command prints the sidebar itself
```
