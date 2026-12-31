# Spike 2: tmux with tpm and tpack, gh, git-NAME

**The hypothesis holds, but hangs belong on the list.** A plain program and a naming rule carry a command, a key, a live popup, a hook and a count in the status line, in 7 to 21 lines. Hidden errors, name clashes and blind updates hurt as expected. We did not expect that one bad tmux plugin can freeze the server or keep it from starting.

Run on 2026-12-25 with tmux 3.4 and 3.8a, tpm `e261deb1`, tpack 2.0.7, gh 2.86.0 and git 2.54.0 on macOS, in a sandbox home, headless. "GitHub" was a bare repository on disk. Read, not run, is marked.

**Telemetry.** None found in the strings of gh, tmux 3.8a and tpack. gh checks daily for new versions of itself and of extensions; two variables stop it. tpack as a single binary updates nothing by default. Cloned in tpm's place, it downloads its binary without a checksum and replaces itself daily, unless `@tpack-version` is set (read).

## 1. What the author writes

- **tmux** (`tmux-gh-git/tmux-todo/`): `todo.tmux`, 10 lines of `tmux bind-key`, `set-hook` and `set-option`, and `todo.sh`, 11 lines. No manifest.
- **gh and git** (`tmux-gh-git/gh-todo`): one file of 7 lines, named `gh-todo` or `git-todo`.

## 2. Install, update, pin, turn off, remove

| | tpm | tpack |
|---|---|---|
| Install | a line in `.tmux.conf`, then prefix I; no preview | the same |
| Update | `git pull`, shows changed files afterwards | the same |
| Pin | branch or tag; a commit says `download fail`, no reason | tag or commit |
| Same name, other owner | `Already installed`, never fetched | both, in folders with a hash |

- "Off" means commenting out the line.
- **Removing deletes only the folder.** Key, hook and status text stay in the running server. The key then does nothing and says nothing.
- tpm's `clean` compares by substring: it kept a leftover `tmux` because `tmux-todo` was listed.
- **gh** refuses `install`, `list` and `remove` without a login, even for a local folder. I put a clone where gh would (read in its source), and `gh todo` ran.
- gh's update notice needs an extension slower than the check. My quick one never showed it; with a `sleep 2` it came, as two full commit hashes.
- **git** has nothing here: a file on the PATH.

## 3. Drawing

tmux gives any program a popup or pane, and text in the status line through `#(command)`. The list was live, and the hook changed "3 todo" to "1 todo" when I changed pane. No sidebar. gh and git only have the terminal.

## 4. Talking to the host

A tmux plugin gets the `tmux` command and can ask and change everything; hooks are the events. gh and git pass on arguments, folder and exit code.

git does most by name alone: `git help -a` lists `todo`, `git tdo` suggests it, its bash completion offers it, and a function `_git_todo` completes options. `git todo --help` needs a man page. gh lists and completes "Extension todo".

## 5. Another version of the host

- The plugin ran unchanged on 3.4 and 3.8a, and with a 3.8a client on a 3.4 server.
- **A 3.4 client on a 3.8a server says `server exited unexpectedly`**, which is false.
- A plugin with a newer flag (`display-popup -k`, from 3.6) has no key on 3.4 and nothing on the screen. Only `tmux show-messages` says `command display-popup: unknown flag -k`, without the plugin's name.

## 6. A bad plugin (`tmux-gh-git/tmux-bad/`)

| What it does | What happened |
|---|---|
| Fails while loading | **Nothing on the screen at start**, with both. After a reload tpm says `'~/.tmux/plugins/tpm/tpm' returned 3`; tpack gives name, exit code and the plugin's output. |
| Hangs while loading | **A blank tmux**, with both. Under tpm ctrl+c did nothing, and after `kill-server` every new tmux said `server exited unexpectedly` until I killed the plugin's process. |
| Hangs in a key | That terminal ignores all typing until the command ends. |
| Prints a lot in a key | **The whole server freezes.** 100 KB of short lines: about 10 s (3.4). 1 MB: no answer within 45 s (3.4 and 3.8a). |
| Fails in a key | `'...' returned 3`, without its error text. In a popup: nothing. |
| Fails, hangs or floods in the status line | Harmless: empty, `<'sleep 993' not ready>`, or cut. |
| Popup that ignores ctrl+c | Locked in, as in herdr. `display-popup -C` from another terminal closes it; the program outlived the server. |
| Leaves a child | It stays, in tmux, gh and git. |
| Files change after install | Not noticed by tpack (`update success`) or gh. tpack fails only when upstream changes the same file. |

**Clashes.** My plugin first took prefix T, the key tpm's guide suggests. It silently replaced tpack's window, the place that lists load errors. A built-in always wins silently in git and gh. **`git-todo` silently wins over the user's alias**; gh refuses such an alias. With two `git-todo`, the first on the PATH runs.

## 7. What the author sees

- **Missing execute bit.** git misleads: `'todo' is not a git command`, and suggests "notes". gh and tpack say `permission denied` with the path. tpm says `returned 126`.
- **Bad interpreter in git:** `Maybe git-worse is broken?` Good.
- A popup taller than the terminal does nothing by key; from a shell it says `height too large`.

An agent can work from the errors of tpack, gh and mostly git. Not from tpm's.

## What ph should take

- `ph-NAME` on the PATH as the smallest plugin: listed, completed, suggested, exit code passed on.
- Folders named with a hash of the full repository, and pins to a commit.
- tpack's window: each plugin's state, and its own output one key away.
- Status texts that show "not ready" instead of waiting.

## What ph should avoid

- Plugin code before the first screen, or without a time limit.
- Plugins that change the host by commands. Declared keys and texts can be taken back, and a clash can be named.
- Reading a plugin's output on the main loop without a size limit.
- Silent winners, and any plugin taking the way to the error list.
- "Not a command" when the file is there but cannot run.

## Not run

gh's `install`, `upgrade`, `remove`, `list`, `exec` and pins (login needed), binary extensions, tpack's registry, automatic updates and clone setup, Linux. Under `insteadOf`, `git remote get-url` answers with the path on disk, so tpack took installed plugins for strangers until a small wrapper gave it the GitHub address.
