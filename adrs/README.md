# Architecture

These files are the architecture of phactory as it is now, one per area, and the single source of truth for it. Read this page first, then the file for the area you are changing. A change that alters a decision edits that decision in place in the same commit or pull request, and names the file and heading it changed; git history is the log. Where a file and the code disagree, the code wins and the file is fixed in the same change.

phactory is the Phantom Factory: a factory of agent sessions that runs in your terminal. The command is `ph`. It is a terminal multiplexer built around agent sessions instead of shells, meant to replace tmux for someone who runs many coding agents at once. It is macOS only, built for Ghostty and kept working in iTerm2.

| File | Covers |
|---|---|
| `engine.md` | The daemon: the core thread, panes and their programs, the binding to Ghostty's emulator library, the socket protocol, layout, saving and restore, the log. |
| `client.md` | What the owner sees and types: the thin client, composing frames, the shader, the logos, the settings, `ph setup`, the staging copy, the chrome, input and keys, scrollback, copy mode, the mouse, popups, the overview and the sidebar, zoom. |
| `agents.md` | Agents and control: where a pane's status comes from, what is shown, notifications, finding and resuming agent sessions, the index of past ones and the palette, quick prompts and temporary work, automations, the `ph` commands and the skill for agents. |
| [`features.md`](features.md) | What the tool does for the person using it, feature by feature: the intent, the key or command, and the workflow that proves it. Also what is decided and not built. |
| `verification.md` | How we know it works: workflows against the real binary, the runner and the fake programs, the battery, the speed bench, the hidden workflows, the two unit tests and two pictures. |

## These files and the design record

The design record is how the decisions were reached: research rounds, spikes, the language experiment, three numbered ADRs, the phase plan and the learnings of each phase. It stays as it is and is not edited to match the code. These `adrs/` files say what is true now and name a file of the record (`research/...`, `learnings/...`, an ADR by its number) where the reasoning or the measurements behind a choice are. Where a numbered ADR and these files differ, these files are right.

[`kb/`](../kb/index.md) holds what we know about other tools and the protocols around phactory: read the matching page before building something they already have.

## Names

- **phactory:** the whole, the Phantom Factory. The command is `ph`.
- **The phantom:** the one session that is always there, from which you run all the others. In the design record it is also "the global session", "the lead" or "the harness", and in the names of the code the lead. Today the phantom is Claude Code itself, set up for the job: the name is the codename for that session.
- **The ghost:** the mascot is a friendly ghost, the theme of everything built in the factory. The logo is in [`branding/`](../branding/README.md).

## Words used here

- **The owner,** or "he": the person ph is built for and whose decisions these are.
- **Pane, tab:** a pane is one program on its own terminal, a tab is a set of panes that share the window. There is one session, so nothing here is called a session but an agent's conversation.
- **The chrome:** all that ph draws round the panes: the tab bar, borders and titles, the status line.
- **In cells:** drawn with characters and colours, as any terminal can show it. **With the shader:** the same, with light and motion that Ghostty draws over it.
- **The staging copy:** a second ph beside the real one, `ph --dev`, for trying a build.

## What runs

| Process | What it is |
|---|---|
| `ph daemon SOCK STATE [LOG] [restore]` | One per user. Owns every pane's program, pty and screen. For real use it is started by `ph` with `~/.ph/ph.sock`, `~/.ph/layout.json`, `~/.ph/log.jsonl` and `restore`, in its own session with no terminal, and writes stderr to `~/.ph/daemon.log`. |
| `ph`, or `ph attach` with no pane | The client in the owner's terminal: starts the daemon if nothing answers on the socket, then attaches. |
| `ph ls`, `ph new`, `ph send`, ... | One request each, for the owner and for agents. There is one daemon and one session: `ph ls` lays it out for a person as tabs that hold panes, and `--json` is the stable flat list for agents. |
| `ph index` | Now and then, started by the daemon: brings the index of sessions up to date and ends. |
| `ph hook` | For a moment, started by Claude Code's hooks: tells the daemon that a turn began or ended, or that a prompt waits. With `--hold`, for a permission, it waits until that is answered, a day at most. |
| `ph phantom-run`, `ph phantom-panel`, `ph phantom-wait` | The phantom's pane, the page beside it, and the wait behind each of its turns, which wakes it. |
| `ph phantom-send` | For a moment, started by the hook at the end of a turn of the phantom: sends the history of its notes to the address that the owner gave. |
| `φactory.app` | For a moment, started by the daemon for each notification, and by macOS when one is clicked. |
| Pane programs | Each on its own pty as a session leader, started by the daemon. The palette and the pickers are `fzf` in a popup. |
| `ph-dev daemon` | Only for the staging copy: the same daemon from another build, with everything in `~/.ph-dev/`. |
| `target/tools/release/runner`, `target/tools/release/phfake` | Only in tests: the runner and the fake programs, with daemons on sockets in `~/.ph-run-<pid>/` and their files under `tmp/runner`. |

Everything ph keeps is in `~/.ph/` (mode 0700), and `PH_DIR` and `PH_SOCK` move it:

| In `~/.ph/` | What it is |
|---|---|
| `ph.sock`, `ph.sock.lock` | The socket, and the lock of the one daemon that owns it. |
| `mandate.md`, `mandate-ledger.md` | What the phantom may say yes to in his name, which only he writes, and a line for each yes, his own on a card too. |
| `phantom/`, `phantom.log` | The phantom's folder: its page, settings, notes and log, and the messages that wait for it. What the command that opens it printed. |
| `phantom.git/` | The history of the phantom's notes. |
| `plugins/`, `plugins-data/` | The plugins, with the fingerprints of those that were added in `plugins/.added/` and those that are switched off in `plugins/.off/`, and what they keep. |
| `notes/` | His comments on pages, a file for each opening, kept for 30 days. |
| `layout.json` | Tabs, splits, panes and their agents. `ph kill-server` forgets it. `layout.json.good` is the last one that is known to be on the disk whole. `layout.json.1` to `.5` are the ones from before panes were lost. |
| `settings.json` | What he set with `ph set`. `ph kill-server` leaves it. |
| `working.jsonl` | Which sessions are in a turn, for after a stop of any kind, and the line that the one that restarts ph left itself. |
| `waiting.jsonl` | What waits for him and what waited: a line for each time that a row comes, changes or leaves. |
| `log.jsonl`, `notify.jsonl`, `daemon.log` | Every request and change of state, every decision about a notification, and the daemon's stderr. |
| `sessions.json`, `tmp/`, `held/`, `kept/` | Temporary work: notes on sessions, their folders, what was discarded less than a day ago, and what was kept. |
| `auto/` | Automations: `<name>.conf` declares one, or is a link to the file that does; `state.json`, `runs.jsonl` and `runs/` are what ph remembers of them and of their runs. |
| `index/` | The index of past sessions. It can be deleted, and is made again. |
| `setup.conf`, `ghostty.conf`, `phactory-*.glsl`, `prompt.zsh`, `φactory.app` | What `ph setup` was told and what it wrote. |
| `resume.conf`, `logos/` | Optional, from him: how to resume an agent, and official logos. |

`docs/protocol.md` has every request, and more on the files the daemon writes.

## Modules: who uses whom

An arrow means "names something in". From the top: `main` starts either side, `server` hands requests to `core`, `core` holds everything and uses the pieces, and `vt` is the one door to Ghostty's library. The client and the daemon share `proto`, and from `fx` the shader's name and how to give the palette back. The files in `src/core/` are one node, because they are one struct: they call each other through `self`, which is not an arrow between modules (`engine.md` says what is in each).

The block is written by `make modgraph` from the paths in `src/`, and `make lint` fails when it is not what the code says. A new or missing arrow is a change to the architecture: regenerate it and say why in the commit.

<!-- modgraph: written by `make modgraph`, do not edit by hand -->
```mermaid
flowchart TD
  main --> added & apply & auto & client & find & heavy & input & lead & notify & plug & quick & rows & screen & server & setup & tell & told & view & waiting
  added --> client & index & plug & quick
  agents --> proc & told
  apply --> client & find
  auto --> agents & client & quick & rows
  client --> fx & permit & proto & server
  clock
  copy --> input & screen & vt
  core --> added & agents & auto & client & clock & copy & disk & draw & find & fx & index & input & layout & lead & look & marks & notes & notify & permit & pictures & plug & proc & proto & pty & rows & screen & server & state & stream & tape & temp & told & view & vt & waiting
  disk
  draw --> fx & layout & look & marks & pictures & pty & rows & screen & state & vt
  ended --> proc
  find --> agents & client & draw & index & look & plug & proc & rows & state & temp & told & waiting
  fx --> auto & clock & draw & layout & look & state
  heavy --> client & clock & proc
  index --> agents & client & temp
  input --> clock & vt
  layout
  lead --> added & auto & client & clock & index & notes & notify & plug & pty & quick & rows & temp & told & view
  look
  marks --> look & state
  notes
  notify --> client & clock & layout & state
  permit --> client & told
  pictures --> draw & marks & vt
  plug --> added & agents & client & layout & rows
  proc
  proto
  pty
  quick --> agents & auto & client & clock & draw & find & input & look & rows & state & temp & vt
  rows --> layout & state & told
  screen --> vt
  server --> client & core & ended & proc & proto & pty & told
  setup --> client & fx & lead & marks & notify & permit & proc & told
  state
  stream --> layout
  tape
  tell --> client & rows
  temp --> agents & client & told
  told --> agents & client & lead
  view --> agents & client & find & look & notes & plug & rows & temp
  vt
  waiting --> agents & auto & client & clock & disk & find & rows
```
<!-- /modgraph -->

- `main`: the `ph` commands and their output.
- `added`: plugins of somebody else: fetching one, the page that shows it, and the fingerprints of what he said yes to.
- `apply`: `ph apply`: a document of tabs and panes, planned on a copy and then sent.
- `client`: the pipe between the owner's terminal and the daemon, starting the daemon, and how every command sends a request.
- `server`: the socket, its connections and their limits, and the stop signals.
- `core`: every pane, tab and client, on one thread, and everything that changes them.
- `agents`: which agent session runs in a process, and the command that resumes it.
- `clock`: what time it is, which a test can move.
- `copy`: copy mode's cursor, selection, search and vi keys.
- `auto`: automations: the file that declares one, its schedule, the record of its runs, and `ph auto`. Starting a run is in `core`.
- `find`: `ph find`, `ph show`, `ph open`, and the palette and the pickers of projects and folders, which are fzf over them.
- `heavy`: `ph heavy`: a build or a test suite waits for its turn and runs at low priority.
- `permit`: the hook that holds a permission until it is answered on the Phactory Floor, and which acts those are.
- `plug`: what a plugin's `plugin.conf` says, `ph plugins`, and its test.
- `told`: the texts for agents (`src/texts/`): as files in ph's folder, and by flags to each agent that ph starts: the text of its level with who started it and its brief, and the reminder at its prompts (`ph remind`).
- `quick`: the box of the quick prompt and the quick shell, and `ph quick`.
- `tell`: `ph tell` for several panes, all at the same time. The typing is in `core`.
- `temp`: temporary work: its folders, the notes on sessions, keeping, discarding and bringing back.
- `rows`: what a list shows of a pane and how typing picks from it, for the overview, the sidebar and the palette, and the one list of ph's keys and the one of its commands.
- `index`: the index of past agent sessions, made from the agents' own files.
- `lead`: the phantom that is Claude Code itself: its folder, what it is told at each start, what wakes it, and keeping it in one conversation. The way in to it is in `core`.
- `draw`: the grid of cells a client sees, the chrome, and the bytes from one frame to the next.
- `look`: the settings of the look, and the colours that turn.
- `fx`: what the shader is told: the numbers it draws from, and the shader itself.
- `state`: the states of a session, in the order of how much each needs the owner, their words and their numbers in the shader.
- `marks`: the logos of the agents' tools: the official ones he has and ours, as pictures for the terminal, and the number that says what one shows.
- `pictures`: the pictures that programs in panes send, their numbers and what they say.
- `setup`: `ph setup`: everything ph needs outside itself, by flags or by asking, and back.
- `input`: bytes from the owner's terminal into keys, pastes and mouse events, and keys back into bytes for one pane.
- `notify`: when an agent is worth a notification, the log of that, and `ph notify`.
- `layout`: a tab's tree of splits and the arithmetic of its boxes.
- `stream`: the queue to one attached client, with its byte budget.
- `screen`: a terminal as text, as redraw bytes, or as a dump to compare.
- `proto`: the frames, requests and replies on the socket, and the protocol version.
- `pty`: a pane's program on its own pty: start, resize, signal, reap.
- `disk`: what ph keeps, forced to the disk by a thread of its own.
- `proc`: what a process is: name, folder, command line, environment, start time, group. Also what powers the machine.
- `view`: `ph view` and `ph edit`: which program shows a file, and where.
- `notes`: the file that his notes on a page come in, which is there once the page is closed.
- `waiting`: the file of what waits for him, and `ph waiting`. What puts a row there is in `core`.
- `vt`: our binding to Ghostty's emulator, with the raw declarations in `vt/ffi.rs`.

## How to run it

```sh
make setup          # fetch the pinned libghostty-vt into deps/ (checksum verified) and the crates
make build          # target/release/ph
make install        # copy ph to ~/.local/bin, and the app for notifications and md-editor to ~/.local/share/ph
make uninstall      # take those out again
make upgrade        # install, ph setup --again, ph restart: only he runs it
make dev-reinstall  # this build as the staging copy, which ph --dev opens: only he runs it
make test           # every workflow in tests/workflows, plus the 2 unit tests and the tests of micro-mermaid
make test-quick ONLY=q  # only the workflows whose names start with q
make editor         # md-editor, which shows the pages of ph view and ph edit, at the commit that the Makefile pins
make floor          # the Phactory Floor, for ph set panel=floor, at the commit that the Makefile pins, if its repository can be read
make helper         # φactory.app, which shows the notifications; ph setup --notify signs and installs it
make lint           # clippy with warnings as errors, the module graph above against src/, and the skill file against ph skill
make modgraph       # write that graph again after a change to who uses whom
make skill          # write skills/ph/SKILL.md again after a change of src/skill.md
make battery        # the robustness battery, in seconds
make bench-quick    # the work that ph does, counted and not timed: after each change and before a merge, in seconds
make bench          # before we publish: speed against tmux and of driving ph from a program: what the owner expects, and no regression (a minute and a half)
make shader-check   # the Ghostty shader off screen: it compiles and never hides a pane
make ffi            # regenerate src/vt/ffi.rs after moving to a new library release
make clean          # remove build output and test leftovers
```

`make` lists all targets. `make tests` is an alias of `make test`.

## Repo map

| Path | What is there |
|---|---|
| `src/` | The `ph` crate: daemon, client and commands in one binary. `main.rs` the commands, `server.rs` the socket, `core.rs` and `src/core/` the core thread, `vt.rs` and `src/vt/ffi.rs` the binding. |
| `README.md`, `docs/guide.md`, `docs/troubleshooting.md` | For whoever uses ph: the first 10 minutes, everything to look up, and what to do when something does not work. |
| `CONTRIBUTING.md` | How to build, test and send a change. |
| `docs/security.md` | For who reviews ph: who may do what, how it is known who asks, and what ph does not protect against. |
| `docs/agents-support.md` | What works with Claude Code, Codex and Copilot, and whether that was tried or only read. |
| `shipped/` | The plugins that come with ph: `editor`, which shows pages of Markdown, and `floor`, the Phactory Floor beside the phantom, whose programs `make floor` puts there. `make install` puts them beside md-editor. |
| `docs/plugins.md`, `plugins/` | How to write a plugin, and four to copy from. |
| `docs/protocol.md` | The daemon's contract: paths, framing, requests, the state snapshot, keys, layout. |
| `tests/workflows/` | The tests: plain-text `.wf` workflows. |
| `tools/runner/` | The test tools, a Rust crate of its own that shares no code with `ph`: the workflow runner, battery and speed bench (`src/bin/runner/`) and the fake programs (`src/bin/phfake/`). `bench-baseline.json` is what the bench compares with. |
| `helper/` | φactory.app, which shows the notifications: a Rust crate of its own, its icon and the script that makes the bundle (`make helper`). |
| `micro-mermaid/` | The engine that places the parts of a Mermaid diagram: a Rust crate with no dependencies. md-editor is built from its own repository of the same name. |
| `deps/` | Not in git: Ghostty's library, md-editor with the two engines that it is built from, and the Phactory Floor, as the top of the `Makefile` pins them. |
| `tools/gen-ffi.sh` | Regenerates `src/vt/ffi.rs` (run through `make ffi`). |
| `shader/phactory.glsl` | The Ghostty shader that draws light and motion over the chrome. The binary carries it; `ph setup --shader` writes it out as 2 files, and `--ghostty` has Ghostty load them. |
| `shell/prompt.zsh` | The look's colours for a powerlevel10k prompt, written out by `ph setup --prompt`. |
| `shell/nvim.lua` | The keys that leave Neovim at its edge, written out by `ph setup --neovim`. |
| `docs/look.md` | How the look is made and how to change it. |
| `tools/shadercheck.py` | Runs the shader off screen: checks, and pictures (`make shader-check`). |
| `tools/modgraph.py` | Writes and checks the module graph on this page (run through `make modgraph` and `make lint`). |
| `skills/ph/` | The skill that says how to do a job in ph, written by `make skill`. |
| `tools/lead-eval/` | What the phantom must pass (`acceptance.md` of the phantom), with the real Claude Code in a ph of its own and a scripted model, so it costs nothing: `python3 tools/lead-eval/accept.py`. |
| `tools/agents-real/` | The questions of the real Codex, Copilot and Claude Code on cards, in a ph of its own with a scripted model (`make agents-real`; no login, no cost). |
| `tools/skill-eval/` | Small tasks for a model that has only that skill, in a ph of its own (`make skill-eval`; it costs tokens). |
| `kb/` | What we know about other tools and the protocols around ph. |
| `.github/copilot-instructions.md` | The rules for agents that work here. `CLAUDE.md` and `AGENTS.md` are links to it. |
| `build.rs`, `Makefile` | Linking libghostty-vt, and the one place its version and checksum are pinned. |
