# φactory

![φactory, the Phantom Factory: a friendly ghost that glides to the right](branding/wordmark/phactory-banner.png)

phactory is the Phantom Factory: a factory of agent sessions that runs in your terminal. The command is `ph`. The phantom is the one session that is always there, and from it you run all the others. It is behind the φ. The mascot is a friendly ghost, the theme of everything built in the factory.

![Three stand-in agents work in panes of ph; one needs a permission, the list says so, a key goes there and it is answered; another agent is started beside a shell, one is done, and after leaving ph and coming back all is still there.](docs/film.svg)

ph is a terminal multiplexer for people who run many coding agents at once: tabs and splits that show what each agent is doing, and commands that let agents use it too.

<!-- The picture goes here when it is recorded: docs/screenshots/hero.png, "ph in a Ghostty window, with several agents at work". -->

- **You see your agents.** Its tab, its pane and one list of all panes show whether it is working, blocked, done, idle or failed. ph has that from the agent itself (Claude Code, Codex and Copilot CLI) and does not guess it from the screen.
- **Nothing is lost when you close the window.** A daemon in the background owns the panes. After a crash or a reboot the tabs, splits and folders come back, and the agents are resumed in their own conversations. Other programs and the scrollback are not.
- **Agents use it as you do.** One can open a pane, start another agent in it, wait until that is done and read what it says.

ph is new: this is version 0.1.0. It is not a tmux plugin and needs no tmux.

## What is supported

| | |
|---|---|
| macOS on Apple silicon, [Ghostty](https://ghostty.org) 1.4 or newer | Supported. This is where ph is made and used. |
| Another terminal on that Mac | ph works in plain characters and colours, without the light and motion of its Ghostty shader. |
| Mac with an Intel processor | Not tried. |
| Linux | Not tried. |

## Install

It is built from source. You need:

- Apple's command line tools (`xcode-select --install`), which have `git`, `make` and the linker.
- Rust, with [rustup](https://rustup.rs). ph is built with the current stable; if yours is old, run `rustup update stable`.
- `fzf` (`brew install fzf`), for `C-a f`, `C-a ?` and the lists of projects and folders. ph was built with 0.57. The rest works without it.
- [Claude Code](https://code.claude.com/docs), as `claude` on your `PATH` and logged in, for the phantom. The rest works without it. The phantom then stands in your list as an error, and its pane says that Claude Code is not installed. `ph set phantom=off` switches it off.
- The folder `~/.local/bin`, on your `PATH`. `make install` stops if it is not.

```sh
git clone https://github.com/axsaucedo/phactory.git
cd phactory
mkdir -p ~/.local/bin
make install
```

The first `make install` runs `make setup`, which downloads what ph is built from: libghostty-vt 1.1.0, the library of Ghostty that ph reads terminal output with, from `release.files.ghostty.org`, with its checksum verified; the source of `md-editor`, of two engines that it is built from and of the Phactory Floor, a plugin that comes with ph, from GitHub, each at the commit that the `Makefile` names; and the Rust crates that the lock files name, from crates.io. Then it builds, and puts this on your Mac and nothing else:

| Where | What |
|---|---|
| `~/.local/bin/ph` | The program. |
| `~/.local/share/ph/` | `md-editor`, which shows and edits pages, and φactory.app, which shows notifications if you switch them on. In `shipped/` are the plugins that come with ph: the one that shows pages, and the Phactory Floor. |

## Your first session

1. In a Ghostty window, not inside tmux, go to a project and type `ph`. You see a card of the phantom, the session that looks after all your others. No model runs yet.
2. Press Enter to start it. It is Claude Code on your own plan, on Opus, and it asks once whether you trust `~/.ph/phantom`, where it keeps its notes. "No" is marked there: go down to "Yes, I trust this folder", since without it the phantom may do nothing. Then it says who it is, names projects that you worked in lately, and offers to look after one. Press `n` instead to use ph without it: `ph set phantom=claude` brings it back.
3. Tell it what you want done, in your own words. It starts a session in that project, in a tab of its own, where Claude Code asks once more about that folder, and tells you what needs you. "From now on, small commits" becomes a rule in its notes.
4. Press `C-a 1` (ctrl+a, then 1). That is the tab with your shell, named after the folder. `C-a g` goes to the phantom, and from it back to where you were.
5. Press `C-a s` there. There is a second pane at the right, in the same folder. Start an agent in it as you always do, for example `claude`. The title of the pane and the tab say how it is.
6. Press `C-h` for the left pane and `C-l` for the right one, and `C-a c` for a new tab.
7. Press `C-a w`. That is the list of all your panes, those that wait for you first. Enter goes to one, Escape closes the list.
8. Press `C-a d` to leave. Everything keeps running. Type `ph`, in this window or another, and you are back.

The keys to begin with:

| Key | What it does |
|---|---|
| `C-a s`, `C-a i` | split to the right, split below |
| `C-h`, `C-j`, `C-k`, `C-l` | go to the pane at the left, below, above, at the right |
| `C-a c`, `C-a 1` to `C-a 9` | a new tab, go to a tab |
| `C-a g` | the phantom, and back |
| `C-a w` | who is doing what, and who waits for you |
| `C-a f` | find a pane, a past session, a file or a command |
| `C-a Space` | ask an agent something in a popup |
| `C-a x` | close the pane |
| `C-a d` | leave; everything keeps running |
| `C-a ?` | every key, to search |

`ph set panel=floor` puts the Phactory Floor beside the phantom, in place of the page of its tasks: cards with what waits for your answer. `ph set panel=on` brings the page back.

If you need `C-a` for something else, `ph set prefix=C-b` makes it another key. To send a `C-a` to a program, press it twice. These work without `C-a`, and so never reach the program in the pane: `C-h`, `C-j`, `C-k`, `C-l` and `C-\` (but Vim and Neovim get them), alt with a number, and ctrl+tab.

All else is in [the guide](docs/guide.md), and what to do when something does not work in [troubleshooting](docs/troubleshooting.md). What works with Claude Code, Codex and Copilot CLI is in [this table](docs/agents-support.md). To give ph a command, a key or a viewer of files of your own, [write a plugin](docs/plugins.md).

## What agents get

An agent in a pane has the same commands as you. `ph help` lists them all, and `ph skill` names the guides for whole jobs, such as `ph skill sessions`.

```sh
ph ls --json                                    # every pane: program, folder, state, what it asks
ph new --right claude                           # a pane beside this one, running claude; prints its name, such as p7
ph tell p7 "run the tests and fix what fails"   # a message to the agent, typed and submitted
ph wait p7 --timeout 600                        # until it is done, blocked or failed
ph read p7                                      # what is on its screen
```

`ph setup --agents` adds a few standing rules to what Claude Code, Codex and Copilot CLI read when they start: in ph they say what they work on, how it ended and when they need you, and read a guide when a job needs it.

**ph sees which pane asks.** An agent can read every pane and send a message to every agent. It can type into and close only what it started, and only the phantom can say yes for you. What you answer yourself beside the phantom is marked as typed by you, and what a program sends there is not. This guards against mistakes and misled agents. It is no wall: every program in a pane runs as you, and one that sets out to get round this can. What an agent may do on your Mac is up to its own settings, as in any terminal. [docs/security.md](docs/security.md) says who may do what, and what ph does not protect against.

## Set up the rest, if you want it

ph works without this. `ph setup` adds the look, notifications and more. It changes nothing by itself: it asks for each piece, shows the file and the lines first, and Enter alone says yes only to files in ph's own folder. `ph setup --check` shows all of it and asks nothing.

| Piece | What it changes |
|---|---|
| `--shader`, `--prompt` | files in `~/.ph` only |
| `--ghostty`: the look, with light and motion | 1 line in your Ghostty config. It also gives ctrl+tab and ctrl+shift+tab to ph, in every window of that Ghostty |
| `--zshrc`: a prompt in ph's colours (powerlevel10k only), `cdp` to go to a project | 2 lines at the end of your `.zshrc`. If a line there starts tmux, it says what to put round it, so that a pane does not |
| `--neovim`: `C-h/j/k/l` leave Neovim at its edge | 1 file of its own, `after/plugin/ph.lua` in your Neovim config |
| `--agents`: tell your agents about ph | the standing rules, between two marks, in `~/.claude/CLAUDE.md`, `~/.codex/AGENTS.md` and `~/.copilot/copilot-instructions.md`, for the agents you have |
| `--notify`: a macOS notification when an agent needs you | `φactory.app` in `~/.ph`, and in `~/.claude/settings.json` 4 hooks, and 12 rules by which Claude Code asks before it publishes, deletes a repository, releases or force-pushes. macOS asks you whether to allow it |
| `--hook`: only if a Claude Code hook of yours shows notifications too | a setting of ph, `ph set hook=skip`: your hook tells you, and ph does not as well |
| `--trust`: no question about trust at each quick prompt | what Claude Code notes itself, once you have said yes to it |

Before the first change of a file of yours, a copy of it is put beside it, `~/.zshrc.before-ph` for example. `ph setup --undo` takes everything out again and gives you your files back as they were; `ph setup --undo zshrc` does it for one piece.

For the look alone:

```sh
ph setup --ghostty
```

Then reload Ghostty's config (cmd+shift+,), open a new window and type `ph`.

For notifications without your keychain being asked for a signature:

```sh
ph setup --notify --ad-hoc --notifications
```

## What the phantom knows is yours

It keeps plain Markdown in `~/.ph/phantom`: your rules, its tasks, the backlog and what it learned. They start empty, and an upgrade of ph never writes over them. ph keeps a history of them on this Mac. To have a backup, make an empty **private** repository and give ph its address:

```sh
ph set backup=git@github.com:YOU/phantom-notes.git    # now, and from then on
ph phantom restore git@github.com:YOU/phantom-notes.git   # on a new Mac, before you use the phantom there
```

It opens a page that says what goes there, and only your key there sends it. **The notes quote you and name your projects,** and all that ever stood in them goes along, also what was deleted. Only the whole of what you typed to the phantom (`log.md`), the briefs and the talk stay here. The same command again sends what is new at once: do that before you leave a Mac, and once more on the new one after the restore. ph sends nothing to a repository that a stranger can read, and says so when it cannot tell. It holds back a file with a line that looks like a secret. **No such check finds every secret,** also not each one with a word like password beside it, so keep them out of the notes. [The guide](docs/guide.md#the-notes-of-the-phantom) says how to bring back one note, and what to do if a secret did get out.

## What stays on your Mac

ph itself sends nothing over the network but the notes of the phantom, and those only to the address that you gave with `ph set backup=ADDRESS`. It fetches something only when you say `ph plugins add`, `update` or `check`, press Enter on a plugin to add in the settings (`C-a S`), or say `ph phantom restore`, and then with `git` from the address of that plugin or of those notes. In `~/.ph`, which only you can read, it keeps its layout, settings and logs, and an index of your past Claude Code and Codex sessions, made from the files those agents keep. The index has the prompts you typed. You can delete `~/.ph/index` at any time, and ph makes it again.

## Leave it, or remove it

To leave for now, press `C-a d` or close the window. `ph kill-server --force` ends every pane and the daemon, and forgets the layout. Without `--force` it ends nothing while an agent is open, and the phantom is one.

To remove it, in this order, since the first two need `ph`:

```sh
ph setup --undo     # your own files as they were, and the copies gone
ph kill-server --force   # ends every pane, with all agents and the phantom
make uninstall      # in this folder: takes out what make install put in ~/.local
rm -rf ~/.ph        # settings, logs, index, and temporary work: look in ~/.ph/kept and ~/.ph/tmp first
```

3 things are not ph's to take away. If you changed a file yourself after `ph setup`, its copy stays, and ph says where. If you ran `ph setup --trust`, Claude Code still has its note about `~/.ph`. And cargo keeps the crates it downloaded in `~/.cargo`.

## How it is made

The architecture as it is now, with a map of the repository, starts in [`adrs/README.md`](adrs/README.md). Every feature, with the test that proves it, is in [`adrs/features.md`](adrs/features.md). [CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and send a change. [CHANGELOG.md](CHANGELOG.md) has what is new.

## Licence

Apache-2.0, see [LICENSE](LICENSE). [NOTICE](NOTICE) lists the software of others that a build of ph contains; the largest part is libghostty-vt, from Ghostty, under the MIT licence.

Claude, Codex, Copilot, Ghostty and tmux are names of their owners, and ph is not made or endorsed by them. The marks that ph draws for the agents are its own and not their logos.
