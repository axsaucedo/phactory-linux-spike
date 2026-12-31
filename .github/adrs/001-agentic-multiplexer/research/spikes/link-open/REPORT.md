# Could ph open a link itself?

Spike of 2026-12-25, on branch `spike/link-open`, not merged. The owner: "Could we make it also that clicking actually opens the folder in a nvim for opening the folder in an editor or such?"

**Yes, and it is small: about 120 lines.** alt+click on a link, or on a path that is no link, opens a folder in Neovim in a popup and a file in `ph view`. It works in the test terminal (`x04-link-open`). It was not tried with a real mouse, nor with his Neovim.

## 1. Who gets the click

**Read in the source of Ghostty 1.4.0, the version installed, and not seen.** A real click in a test window needs either his hand or the macOS Accessibility permission, so nobody clicked. The defaults (`ghostty +show-config`): `link-url = true`, `link-osc8 = true`, `mouse-shift-capture = false`, `mouse-reporting = true`. ph always asks for the mouse (modes 1000, 1002, 1006), and tmux does with `mouse on`, so both are the same to Ghostty.

| On a link, with ph running | What Ghostty does | What ph gets |
|---|---|---|
| Hover | Nothing. | nothing |
| Hover with shift+cmd | The pointer changes, and the address shows at the bottom of the window. | nothing |
| Click | Passes it on. | a click |
| cmd+click | Passes it on, and opens nothing. | a click, the same as a plain one |
| shift+click | Selects text. | nothing |
| **shift+cmd+click** | **Opens the link.** | nothing |
| alt+click | Passes it on. | a click with alt (button code 8) |
| ctrl+click | Passes it on, and shows no menu. | a click with ctrl (16) |

Where that is in `src/Surface.zig`:

- `cursorPosCallback` and the key callback look for a link only if no program has the mouse, or if shift is held and is not for the program.
- `linkAtPos` then wants exactly cmd, and `mouseModsWithCapture` takes the shift away first. So it is both keys together.
- `mouse_encode.zig` adds 4 for shift, 8 for alt and 16 for ctrl. There is nothing for cmd, since the protocol has no bit for it.

**Then Ghostty decides by the address** (`macos/Sources/Helpers/UntrustedURL.swift`). `http`, `https` and `mailto` open. `file:` with a folder opens it in Finder, and what could run is refused. **`vscode:` asks "Open Link from Terminal Output?" every time, with Cancel as the default,** and no setting ends that.

**So part A alone gives back what tmux passed on:** shift+cmd+click, and one more click on "Open Link" for VS Code. If he remembers a plain click, or no question, that was an older Ghostty or another setting; we don't know which.

His own check, two minutes, once a build with part A runs:

1. In a pane of ph:
   ```sh
   printf '\e]8;;file:///tmp\e\\a folder\e]8;;\e\\  \e]8;;vscode://file/tmp\e\\for VS Code\e]8;;\e\\\n'
   ```
2. Hold shift and cmd and move over `a folder`. The pointer should be a hand, with `/tmp` at the bottom of the window.
3. Click with both held. Finder should open `/tmp`.
4. The same on `for VS Code`. Ghostty should ask first, and then VS Code opens.
5. Click with cmd only. Nothing should open.

## 2. The smallest design

- **alt+click.** It is the one with a modifier that Ghostty passes on and that nothing in ph uses. ctrl+click is free too, but means "right click" on a Mac. A plain click would also catch cmd+click, but it opens things when he only wants to go to a pane.
- **On a link, or on a word with a `/` in it.** Plain paths are cheap: 6 lines, since the row is in memory already for drawing. Nothing is looked for before the click.
- **At the release and on the same cell,** so moving away calls it off. On anything else the click goes to the program as before.
- **The daemon only starts `ph link LINK`** in the folder of the pane, on a thread, and says on the status line what went wrong. All rules are in that command (`src/link.rs`):

| What it is | What happens |
|---|---|
| `file://`, `vscode://file` or a path, and a folder | `nvim DIR` in a popup |
| the same, and a file, also `x.rs:10` and `x.rs#L10` | `ph view --line 10 FILE` |
| `http`, `https`, `mailto` | `open` |
| anything else | an error on the status line |

- **One setting:** a program at `~/.ph/link` gets the link instead of all this. No settings table.

| Where | Lines |
|---|---|
| `src/link.rs` | 66 |
| `src/core/keys.rs`: the click, the word under it, starting the command | 46 |
| `src/core.rs`, `src/main.rs`, `src/rows.rs` | 6 |

To finish it: a row in the help, a row in `adrs/features.md` and a decision in `adrs/client.md`, the module graph, and a try with his Neovim and a real mouse. An hour or two of an agent's time is a guess, not a measure.

## 3. What it would not do

- Tell him that something can be clicked. Ghostty shows no hand for ph's own click, and ph would need reports of every mouse move.
- Follow a path that is broken over two rows, or one with a blank in it, if it is no link.
- Go to a line in a Neovim that is open already, or open VS Code. `~/.ph/link` can do either.
- Open anything over another popup, such as from a quick prompt's agent: there is one popup at a time, so it says so on the status line.

## 4. Traps

- **Security.** Ghostty asks or refuses because a program can print any link. `open` in ph would go round that, and a link to a `.command` file would run it. So ph opens only web addresses that way, and files only to be read. `ph view` still hands HTML, PDF and pictures to `open`, as it does today.
- **Neovim runs in a folder that a program chose.** Plugins that read a project's own config are his to judge. Neovim's own `exrc` is off by default.
- **His `$EDITOR` is not known to the daemon,** which starts with a small environment on purpose. The spike says `nvim`, found in the `PATH` that the daemon was started with.
- **Another machine.** `file://host/` with another name is refused. Over ssh a plain path, and `vscode://file/`, which has no host, look like paths here: mostly "not on this machine", but one that is here too, such as `/etc/hosts`, opens the wrong file.
- **Paths are relative to the folder of the program in front,** which need not be the one that printed the line.
- **Addresses are encoded** (`%20`), and plain paths must not be decoded. A file can be called `x:10`, so the whole name is tried first.
- **The status of the command can't be asked for:** the daemon's core collects every child that ends. What it says on stderr is used.

## 5. Recommendation

**Backlog it.** Part A gives the link back as he had it in tmux, and whether shift+cmd+click and Ghostty's question are enough is only known after a few days with it. If the question bothers him, or if he wants the folder in Neovim after all, this is small and can be taken from the branch.

## For TODO.md

- [ ] **alt+click opens a folder in Neovim and a file in `ph view` (owner, 2026-12-25; spike done).** ph passes links on, and Ghostty opens them on shift+cmd+click, asking each time for `vscode:` links. The spike has ph open them itself: alt+click on a link or a plain path, a folder in `nvim` in a popup, a file in `ph view` at its line, web addresses outside, and `~/.ph/link` instead of all that if he has one. About 120 lines on branch `spike/link-open` with a workflow, not merged and not tried with a real mouse. Take it up if Ghostty's question gets in his way. `research/spikes/link-open/REPORT.md` on that branch has the traps (ssh, `$EDITOR`, what must never go to `open`).
