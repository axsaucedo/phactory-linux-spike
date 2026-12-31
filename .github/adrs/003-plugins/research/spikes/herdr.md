# Spike 1: herdr

**The hypothesis is half wrong, in herdr's favour.** herdr 0.9.5 does everything we asked for with a manifest and plain programs, and a program can also add an agent herdr does not know, with state and resume. A plugin can put a short text in the sidebar too, but only if the user edits their settings, and never an entry, list or view of its own. What is not good enough is the behaviour around a bad plugin: nothing is ever stopped, one plugin can block all others, and approval is not checked again after install.

Run on 2026-12-25 with herdr 0.9.3 and 0.9.5 on macOS, in a sandbox home, in a headless tmux. "GitHub" was a bare repository on disk through git's `insteadOf`. Read, not run, is marked as such.

**Telemetry.** I found none in the binary's strings or the source files I read. It asks herdr.dev for new versions and for new agent detection rules in the background. I turned both off before the first start with `[update] version_check = false` and `manifest_check = false`.

## 1. What the author writes

`herdr/todo/`: a manifest of 37 lines and a shell script of 20. No SDK and no build. It has two actions, a popup, an event hook, a startup hook and a link handler. All of them worked. Commands are lists of arguments, started in the plugin's folder.

A key is not the plugin's to set. The user adds four lines to `config.toml` (`type = "plugin_action"`, `command = "spike.todo.show"`). There is also no `herdr todo`: the command is `herdr plugin action invoke spike.todo.count`, and it answers with JSON that says "running". The count itself lands in `herdr plugin log list`, not in the terminal.

## 2. Install, update, pin, turn off, remove

- `plugin link <folder>` registers a folder at once, with no question. `plugin install owner/repo[/folder] [--ref X] [--yes]` takes only the GitHub short form, shows a preview and asks. Without a terminal it stops: `remote plugin install requires --yes when stdin is not interactive`.
- The preview lists the commit and every command: build, startup, action, event, pane. It gives link handlers as a number only, without the pattern, and it does not show the scripts behind `sh todo.sh`.
- `update` asks again for every new commit, also when only a script changed. **But the preview never says what is different.** I changed the script only, the preview showed the same commands as before, I said yes, and the new line ran. A changed command (`count --new`) is not marked either.
- A tag is a loose pin. `--ref v0.1.0` stayed when `main` moved, and offered an update when I moved the tag. An install without `--ref` follows the default branch.
- `disable` keeps the plugin and its key says `plugin spike.todo is disabled`. After `uninstall` the key says `plugin action not found`.
- Left behind: the settings and state folders (meant to stay), the key in `config.toml`, the sidebar text "3 todo" until the server restarts, and every old copy of the plugin (five after my updates). The next start of the server removed those copies.
- Names clash. Another repository with the same `id` takes the place of the first, with one line in the preview: `replaces: spike.todo from github:spike/herdr-todo@main`. `plugin link` over an installed plugin replaces it without a word. The other way round is refused.

## 3. Drawing

A plugin draws by running a terminal program in a popup, overlay, split, tab or zoomed pane. The live list worked as a popup and as a split. Pictures go through the kitty protocol in the pane (read). It cannot draw in the sidebar, the status line or a menu: `unknown variant \`sidebar\`, expected one of ...`.

**The sidebar count** works through named texts: `herdr workspace report-metadata w1 --source spike.todo --token "todo=3 todo"`. The user must place it with `rows = [["state_icon", "workspace"], ["$todo"]]`. With default settings nothing showed. The community plugin herdr-plugin-gh-pr does the same per pane (`pane report-metadata --token pr=...`, read in its source), started by `pane.focused`, because there is no timer. A text has at most 80 characters and can expire by itself (read).

## 4. Talking to the host

- **Given:** variables with the socket, the binary, the plugin's settings and state folders, and one JSON text with the pane, folder, workspace, clicked link and so on.
- **Can ask:** everything the command line can. There are no permissions.
- **Events:** 22 kinds start a command (read). Pane output, layout and metadata are left out on purpose. A program that stays can use `events.subscribe` on the socket (read).
- **A trap I fell into:** as a split, my own pane took the focus, fired `pane.focused`, and the sidebar jumped to "7 todo", the count of the plugin's own folder.

**A new agent.** A 5-line script called `parrot` ran `pane report-agent ... --agent parrot --state working -- parrot --resume abc`. It appeared in the agents list, changed to blocked, and after a restart of the server herdr typed `parrot --resume abc` in the same pane. What stays closed: recognising a program by its process and reading its state from the screen work only for agents compiled in. `integration install parrot` answers `unknown integration target`. Built-in integrations are files inside the binary that are written into the agent's own settings folder. A user can replace the screen rules of a known agent with a file, not add one (read).

## 5. Another version of the host

- 0.9.3 to 0.9.5: the installed plugin kept working, also with a 0.9.5 command line against a 0.9.3 server. `plugin update` exists only from 0.9.5 on; 0.9.3 prints its help.
- Back to 0.9.3 with a plugin that asks for 0.9.5: the server starts, the plugin is off, and `plugin list` says why: `manifest unavailable: plugin requires Herdr 0.9.5 or newer; current Herdr is 0.9.3`. The key only says `plugin action not found`. Back on 0.9.5 it worked again.

## 6. A bad plugin (`herdr/bad/`)

| What it does | What happened |
|---|---|
| Exits with 3 | By key: **nothing on the screen**, also with toasts on. The log has the exit code and the error text. |
| Hangs | No time limit and no command to stop it. **After 32 running commands every action of every plugin is refused**: `maximum concurrent plugin commands reached (32)`. Unlinking the plugin did not help. |
| Floods, 200 MB | Kept 64 KB, marked as cut. An endless flood ran on at about half a core each for the program and the server; herdr answered in under 0.1 s. |
| Leaves a child | If the child holds the output open, the command counts as running and keeps its slot. After `server stop` 32 of my processes were still alive. |
| Popup that ignores ctrl+c | **The user is locked in.** ctrl+c, escape, the prefix key and a click outside all failed. Only `popup.close` on the socket, from another terminal, closed it. |
| Pane that dies | Opens and is gone. No message and no entry in the log. |
| Changes after approval | **Not noticed.** I edited the script and the manifest of the installed copy. Both took effect at the next call, while `list` showed the approved commit and `update` said `already up to date`. |

The server never crashed.

## 7. What the author sees

Mistakes herdr catches are clear enough for an agent: file position, the wrong value and the allowed ones, for example `invalid type: string "true", expected a sequence`. A build that fails shows the command, folder, status and output. Mistakes it does not catch are the problem. An unknown field (`colour`, `key` in an action, a whole `[[sidebar]]` table) is accepted in silence. A wrong event name is only a warning inside the JSON answer. A program that does not exist fails at the first call, with no name: `No such file or directory (os error 2)`. A split opened with `--cwd` could not find `todo.sh`, answered "opened" and vanished.

## Documentation against the program

There is no `docs/versions/0.9.5`. The page for the next version is the same file at tag v0.9.5 and on master, so what we read is what was released. One difference: `plugin pane open --help` does not list `popup`, `--width` or `--height`, yet all three work.

## Five complaints that matter to us

1. [#4312](https://github.com/herdrdev/herdr/issues/4312) and [#6186](https://github.com/herdrdev/herdr/pull/6186): people want a place in the sidebar that stays, with rows and clicks. Both closed.
2. [#3426](https://github.com/herdrdev/herdr/issues/3426), a duplicate of #3024, and [#5933](https://github.com/herdrdev/herdr/issues/5933): which folder a relative path starts from. My actions did not show #5933; my split with `--cwd` hit a relative of #3426.
3. [#6054](https://github.com/herdrdev/herdr/issues/6054): two published plugins with the same id replace each other. Closed as intended.
4. [#5444](https://github.com/herdrdev/herdr/issues/5444): a plugin cannot offer a shell command. Closed as a feature request.
5. [#3380](https://github.com/herdrdev/herdr/issues/3380): pressing the prefix key clears the selection, so an action started by key never gets the selected text. Open.

## What ph should take

- A manifest plus programs, the command line as the interface, and the folder and pane handed over as one JSON text.
- State and a resume command reported by the agent itself. It makes a new agent need no plugin at all.
- Named short texts with a source and an expiry for the sidebar, **but with a default place**, so that a plugin shows without edited settings.
- A new folder per installed version, and a plugin that is too new being off with its reason in the list.

## What ph should avoid

- One shared limit without a time limit or a way to stop a command. Limit per plugin, and stop the whole process group on timeout, disable and exit.
- A popup without a key that always closes it.
- Failures only in a log. Show the first error line where the key was pressed.
- Approval of a list of commands. Approve the content by hash, show the difference on update, and refuse when it no longer matches.
- Silence about unknown fields.
- Events caused by a plugin's own pane coming back to it unmarked.

## Not run

Windows, SSH machines, live handoff, the marketplace, kitty pictures, `events.subscribe`, a real agent with its integration, and herdr's own `herdr update`. The example plugins were read, not run.
