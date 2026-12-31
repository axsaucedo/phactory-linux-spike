# Spike: the terminal's own tabs and splits (shape b)

Date: 2026-12-20. Machine: a Mac, iTerm2 3.7.9 and Ghostty 1.3.1. Code: `research/spikes/term-native/` (Go, built on a copy of `spikes/core-go`, `./build.sh` makes `bin/amux`).

**Summary for the design**

- **The hypothesis held on iTerm2 and mostly held on Ghostty.** Our daemon holds the panes; each native tab and split runs `amux attach <pane>` in pass-through; our tool arranges them through the terminal's AppleScript. 5 tabs and 9 panes (Claude Code, Neovim, shells) opened in a new iTerm2 window in about 2 s, 20 open and close cycles out of 20 were clean, and every pane survived every close. Ghostty opened the same layout in 2.0 to 2.6 s, 10 cycles out of 10 clean. **measured**
- **The scripting layer is small.** 95 lines for iTerm2, 83 for Ghostty, 145 shared, 31 for folder lookup. The daemon grew by about 110 lines (tab, split, name, live folder, native views, detach). **measured** (non-blank lines)
- **iTerm2 3.7.7 and later already draws agent status itself.** Because pass-through forwards Claude's own status sequence (OSC 7501), iTerm2 put a green dot and "done" under the tab title with no code of ours. Ghostty 1.3.1 has no such support. **measured** on iTerm2, **read** for Ghostty (no 7501 in its source).
- **"Jump to the agent that needs me" works natively:** `amux focus <pane>` selects the right window, tab and split in 0.35 to 0.38 s on iTerm2 and 0.25 to 0.31 s on Ghostty. **measured**
- **A native split made by the owner can become a daemon pane, in the right folder and the right tab.** In iTerm2 a split made with the `amux-spike` profile ran `amux here`, which created a pane in the folder the neighbouring pane had `cd`'d into and joined that pane's tab. In Ghostty the same worked for the folder (through OSC 7). The Ghostty tab lookup had a bug in this run (fixed, not re-run). **measured**
- **What it cannot do is mostly about drawing our own chrome:** no sidebar or inbox of ours unless it is a split running a TUI, no popup finder except a hotkey window, no zoom or pane moves from our side on Ghostty 1.3.1, no Linux scripting beyond "open a window", and no event stream from Ghostty. Over ssh it works only where the daemon runs. Most of these matter little for the stated needs; the inbox matters most.
- **Recommendation: make shape (b) the first client on the Mac, with the pass-through attach as the only drawing code, and keep shape (a)'s composer out of version one.** Details at the end.

## Hypothesis

Shape (b) can cover daily use on iTerm2 and Ghostty, and the parts it cannot cover are small.

## What each terminal lets an outside program do

Grades: **ran** = I ran it here; **read** = primary docs or source opened this session (a helper read the iTerm2 Python library and the Ghostty v1.3.1 source tree, cloned to `tmp/clones/ghostty`); **no** = does not exist.

| Capability | iTerm2 3.7.9 | Ghostty 1.3.1 |
|---|---|---|
| New window, tab or split running a given command | AppleScript `create window/tab with profile ... command`, `split vertically/horizontally with profile ... command`. **ran** | AppleScript `new window`, `new tab`, `split` with a surface configuration (command, folder, env). **ran** |
| Identify a split from outside | `tty` and `unique ID` of a session. **ran** (we match on tty) | `id` of a terminal (a UUID). No tty or pid until main. **ran** for id, **read** for main |
| Focus a tab or split | `select` window, tab, session, then `activate`. **ran**, 0.35-0.38 s | `focus terminal id`. **ran**, 0.25-0.31 s |
| Read which is focused | `current session of current tab`. **ran** | `focused terminal of selected tab`. **ran** |
| Close | `close` asks for confirmation (a global setting) and blocks the script. **ran**. We close by detaching our clients instead | `close`, `close tab`, `close window`. **read**; we also detach |
| Tab and pane title | OSC 0 sets both; OSC 1 sets the tab title. A user variable (OSC 1337 SetUserVar) works but `Custom Tab Title` did not show it in a test. **ran** | OSC 0 and 2; tab title follows the focused split. OSC 1 is ignored. **ran** and **read** |
| Badge, tab colour, attention | OSC 1337 SetBadgeFormat, OSC 6 tab colour, RequestAttention. Tab colour **ran**; badge and attention sent, not looked at | None of these. **read** (listed as unimplemented in its parser) |
| Desktop notification from a pane | OSC 9. **read**, sent but banner not checked | OSC 9 and 777. **read**, sent but banner not checked |
| Agent status sequence (OSC 7501) | Shown natively on the tab since 3.7.7. **ran** | No. **read** |
| Events when the user changes the layout | Python API: layout change, new session, session ended, focus. **read**, not run | None. Polling AppleScript only. **read** |
| Key binding that runs a command | Profile per split (our `here` command), coprocess action. **read** | No keybind action runs a command. **read** |
| New split starts in the current folder | Profile "reuse previous session's directory"; our client `chdir`s to the pane's folder and sends OSC 7. **ran** | Inherits the focused split's OSC 7 folder. **ran** |
| Status bar | Interpolated-string component can show user variables. **read** | None. **read** |
| Popup / overlay | Hotkey window (AppleScript `create hotkey window`), floating pane (new in 3.7.7). **read**, not run | Quick terminal (`toggle_quick_terminal` keybind). **read**, not run |
| Separate config without touching the user's | Dynamic profile file (`amux-spike`). **ran** | `--config-file`, `--config-default-files=false`. **read**, not run |
| Linux | No | GTK D-Bus `new-window` only. **read** |

## What I built

| File | Lines | What it does |
|---|---|---|
| `daemon.go` (changes) | about +110 | Each pane has a name, a tab, a split direction and an order, stored in the daemon. It also records the native views showing it (an iTerm2 tty or a Ghostty terminal id) and its live folder, read with `proc_pidinfo` once a second while attached. New ops: `layout`, `view`, `detach` |
| `attach.go` | 184 (was 93) | The pass-through client, plus decoration: OSC 0 title "glyph name" (◐ working, ● blocked, ✓ done, ○ idle, ✗ exited), re-asserted after the app sets its own title; OSC 7 and `chdir` to the pane's folder; on iTerm2 a tab colour, badge and attention request when blocked; OSC 9 or 777 notification on blocked and done. Exits when the pane exits |
| `native.go` | 145 | `amux open`, `focus`, `here`, `detach`, `tabs`; grouping panes into tabs |
| `iterm.go` | 95 | AppleScript for iTerm2: open, focus by tty, find the tab of a new split |
| `ghostty.go` | 83 | AppleScript for Ghostty: open (records terminal ids), focus by id, find the tab of a new split |
| `cwd_darwin.go` | 31 | Process folder and tty name through libc |
| `amux-spike.dynamic-profile.json` | | The separate iTerm2 profile: command `amux here`, reuse the previous folder, title shows the session name only |
| `cycle.sh` | | Open, check, detach, check, N times |

The grouping lives in the daemon, so `amux tabs` (or an agent) can read it:

```
agent: 1(claude done) 2(shell none)
edit: 3(nvim none) 4(build v none)
proj-b: 5(api none) 6(tests none)
logs: 7(logs none)
scratch: 8(scratch none) 9(top v none)
```

## Results

| Test | iTerm2 | Ghostty |
|---|---|---|
| Open 5 tabs, 9 panes | 1.8 to 2.4 s (20 runs). The very first run took 43 s; I did not find why | 2.0 to 2.6 s (10 runs); 4.2 s the first time |
| Repeated open and close | 20 of 20 clean: 9 views, 9 detached, 9 panes alive. `shots/cycle-iterm.txt` | 10 of 10 clean: 9 detached, 9 panes alive. `shots/cycle-ghostty.txt` |
| `amux focus` | 0.35 to 0.38 s | 0.25 to 0.31 s |
| Close the window, panes survive | Yes, every time (by detaching our clients; closing via AppleScript hit a confirm dialog) | Yes |
| Run `amux open` again restores tabs and splits | Yes, same tabs, splits and directions | Yes |
| Titles follow status | Tab showed "✓ clau..." plus iTerm2's own green dot and "done" | Tab showed "✓ claude" |
| A new split from the profile or `here` | Pane made in the neighbour's current folder (`/private/tmp` after `cd /tmp`) and put in the neighbour's tab | Folder came from OSC 7 of the focused split; tab lookup failed on an AppleScript reserved word (`me`), fixed, not re-run |
| A pane exits while shown | Client prints `[pane N exited]` and exits, so the split closes | same client |
| Claude Code in a native split | Prompt, tool call, done status all worked; `done` shown on the tab | Not driven |
| Neovim in a native split | Drew correctly, resized to the split | Drew in its tab (not inspected closely) |

Screenshots: `shots/iterm-agent-tab-done.png` (tab with status), `shots/iterm-edit-tab-nvim.png` (Neovim over a shell, after `amux focus 3`).

**Things that went wrong, worth knowing:**

- **iTerm2 shows a modal "session ended very soon after starting" warning** when a split's command exits within a few seconds. It blocks every later AppleScript call until dismissed. My first cycle run hung on it. Holding each window open 5 s avoided it. A real tool must never end a native split that quickly, or should use the Python API, which may not share this.
- **`close` on an iTerm2 window asks for confirmation** under some settings, and the script waits. Detaching our clients closes the window instead, with no dialog.
- **"Split with same profile" in iTerm2 copies the command override**, so it showed the same pane twice instead of a new pane. A split with the `amux-spike` profile ran `here` correctly. ⌘D uses the current profile, so this needs checking by hand: if ⌘D behaves like "same profile", every native split would mirror the pane rather than make a new one, and the key would need rebinding to "split with profile amux-spike".
- **The same pane shown twice takes the size of whichever client resized last** (39x11 here). The other view is then wrong until it resizes. Mirroring needs a rule (smallest wins, or the focused one wins).
- **Stale views.** Ghostty views are recorded by `open`, not by the client, so they are never removed. iTerm2 ttys get reused by macOS, so a stale tty could focus the wrong split. A real version should have the client register its own view and the daemon drop it on disconnect (done for iTerm2).
- **Shared GUI hazard.** Other workers scripting "the front window" put tabs into my windows and typed into my panes during this run. A tool that scripts the terminal must always target windows by id, never by "front window". This affects our `here` on Ghostty, which reads the front window.

## What this shape cannot do, tested or read

| Limitation | How I know | How much it matters |
|---|---|---|
| A sidebar or inbox of our own | Only as a narrow native split running a status TUI. **Not tried** for lack of time; nothing stops it (it is one more pane) | **High** for the headline. A status split per window, or a hotkey-window inbox, is the workaround. Native tab titles, iTerm2's own status dots and `amux focus` cover "which agent needs me" without it |
| A popup finder | iTerm2 hotkey window and Ghostty quick terminal exist and can run a command. **Not tried** | Medium. The finder can run in a hotkey window; it is a separate tool anyway |
| tmux prefix keys | Native shortcuts replace them (⌘D, ⌘T, ⌘1-9). Our own commands need terminal key bindings: iTerm2 can bind keys to a profile or coprocess; Ghostty 1.3.1 cannot bind a key to a command at all (**read**) | Medium. A habit change; Ghostty needs a workaround (send text to the pane, or a global hotkey tool) |
| Move a pane between tabs, zoom | Native in both by hand (iTerm2 drag, Ghostty `toggle_split_zoom`). Our tool cannot move a split; it can reopen the layout after changing the daemon's grouping | Low |
| Same pane in two places | Works, but size follows the last client (**ran**) | Low |
| Over ssh | `amux attach` runs anywhere the socket is; arranging tabs needs the terminal's local scripting. So a remote daemon can be shown, by running `ssh host amux attach N` as each split's command. **Not tried** | Medium, for future machines |
| Linux | iTerm2 does not exist; Ghostty on Linux can only open a window with a command over D-Bus (**read**). No splits from outside | Low today (he is on a Mac), real later |
| Tied to each terminal's scripting | Two separate 90-line layers, and Ghostty's dictionary is new (1.3) with known issues: `new tab` regression in 1.3.1 was reported (**read**), and creating windows activates the app (**read**) | Medium. The layers are small, but every terminal update can break them |
| No events from Ghostty | Polling only (**read**) | Low: the daemon owns the truth, the terminal is only a view |
| Terminal crash or quit | Panes live in our daemon, not the terminal: closing windows left all 9 panes alive in 21 of 21 tries (**ran**). Quitting the app sends the same hangup to the clients, so it should behave the same (**not run**: I could not quit iTerm2 or the shared Ghostty) | Covered |
| Daemon dies with windows open | The client ends on socket EOF and prints `[detached]` (code). The round 2 Go spike measured that a daemon SIGKILL kills every pane | Same as any shape: needs the per-pane host or `--resume` |

## Input, scrollback, images, queries

- **Input is the terminal's own.** Each split is one pane in pass-through, which round 2 measured correct (shift-enter, ctrl-enter, bracketed paste) with no input code. I sent a prompt and a tool run to Claude in an iTerm2 split and it behaved. I did not type shift-enter by hand in the native split.
- **Scrollback:** the terminal's native scrollback holds what was printed while attached, plus what the redraw replays on attach. Programs on the alternate screen (Neovim, Claude's full-screen parts) keep their own. Not studied further.
- **Images:** not tried.
- **Double-answered queries:** iTerm2 now answers OSC 7501 queries itself, and so does our daemon (the client keeps the daemon's 7501 answers on). Claude ran normally in iTerm2, so either the duplicate is harmless or Claude ignores the second answer; I did not capture the bytes. The daemon should stop answering 7501 while a client on iTerm2 3.7.7+ is attached.

## Permissions the owner must grant

- **Automation** for the app that runs `amux` (the terminal) to control iTerm2 and Ghostty. Here no prompt appeared, because the shell already had it or the terminal was scripting itself; on a fresh machine macOS will ask once per pair.
- **Nothing for the Python API** for what I built (AppleScript only). A script started outside iTerm2 would get an extra prompt.
- **Accessibility is not needed.** I used it once, to read and dismiss my own profile's warning dialog.
- The separate iTerm2 profile is one file I added: `~/Library/Application Support/iTerm2/DynamicProfiles/amux-spike.json`. Delete it to remove the profile.

## Compared with the other two shapes

| | (a) our client draws splits | (b) the terminal's tabs and splits (this) | (c) a native window of ours |
|---|---|---|---|
| Input correctness | Must decode and re-encode keys, paste and mouse per pane; round 2 found a paste bug | Free, measured in round 2 and here | Free per pane if each pane is its own view |
| Drawing quality | Ours: cell-by-cell output, lost styles, images, tearing | The terminal's: GPU, its fonts and theme, native selection and scroll | Ours or libghostty's, plus all the native bugs cmux carries |
| Works anywhere | Yes, any terminal, ssh, Linux | Mac only, per terminal, about 90 lines each | Mac only, a whole app |
| Our own chrome (sidebar, inbox, popups) | Easy, we draw everything | Only as extra panes, hotkey windows, titles and notifications | Easy |
| Code | Largest client | Smallest | Large |
| Survives the window closing | Yes | Yes (measured) | Only as a client of the daemon |

## What this means for the design

- Ship shape (b) as the Mac client: the daemon plus `amux attach`, `open`, `focus`, `here`, one thin AppleScript layer per terminal. It is the least code and the only shape where input and drawing are right without work. iTerm2 first, since it already shows agent status, accepts tab colours and badges, and has an event API. Ghostty second.
- Keep the layout in the daemon (done here). Terminals are views that can be thrown away and reopened; `amux open` is the restore story.
- Put the attention features in the daemon and the tab title: status glyphs, tab colour, notifications, and `amux focus` bound to a key or run from a notification click. Build the inbox as an ordinary pane running a small TUI, which works in every shape.
- Keep shape (a) as a fallback client for ssh and Linux, as a single full-screen pass-through with a tab switcher, not a composer of splits.
- Never script "the front window"; always use ids. Never let a native split end within seconds of starting on iTerm2.
- Make the client register its own view and the daemon drop it on disconnect; resolve mirrored sizes explicitly.

## Try it

A daemon of mine is left running at `~/.r3-term-native.sock` with 9 panes in 5 tabs: pane 1 an idle Claude Code (Haiku, throwaway project, no pending prompt), pane 2 a `zsh -f` shell, Neovim in pane 3, and more shells.

```sh
export AMUX_SOCK=~/.r3-term-native.sock AMUX_ITERM_PROFILE=amux-spike
A=.github/adrs/001-agentic-multiplexer/research/spikes/term-native/bin/amux
$A tabs                    # the grouping stored in the daemon
$A open -t iterm           # a NEW iTerm2 window with 5 tabs and 9 splits
$A focus 1                 # jump to the Claude split
$A open -t ghostty         # the same layout in a new Ghostty window
$A focus -t ghostty 3      # jump to Neovim in Ghostty
$A detach                  # close every native view; panes keep running
```

Ten minutes of things to notice:

1. Ask Claude in pane 1 to run a shell command. Watch the tab title glyph change (◐, then ✓) and, in iTerm2, its own status dot and the green tab colour.
2. Switch to another tab and give Claude something that needs your permission. The tab should turn orange with a "needs you" badge and a notification. Then run `$A focus 1` from anywhere.
3. In iTerm2, in pane 2, `cd /tmp`, then make a split with Shell > Split Vertically with "amux-spike" (or ⌘D, and note whether it mirrors pane 2 or makes a new pane). `$A tabs` should show a new pane in the same tab, started in /tmp.
4. Close the iTerm2 window with the red button. Run `$A tabs`: every pane is still there. Run `$A open -t iterm` again: the same layout comes back.
5. Scroll, select and copy in a split: it is all the terminal's own.
6. Compare how it looks in iTerm2 and in Ghostty.
7. Notice what is missing beside tmux: the prefix keys, a sidebar, zoom from a key.

Stop it:

```sh
$A detach; kill $(pgrep -f 'term-native/bin/amux daemon'); rm -f ~/.r3-term-native.sock
rm ~/Library/Application\ Support/iTerm2/DynamicProfiles/amux-spike.json   # removes the spike profile
```

## Not done / could not read

- Ghostty's 20-cycle run was cut to 10 for time (10 of 10 clean); its views column is meaningless because Ghostty views are never removed (see stale views), so read the "detached" and "panes alive" columns.
- The profile approach in a separate Ghostty instance with its own config file was not run: a second Ghostty instance cannot be told apart from the shared one by AppleScript, and the shared one would run the user's shell for a native split.
- The status TUI split, the hotkey window or quick terminal with the navigation mockup, images, ssh, quitting either app, and a daemon kill with real windows open were not run.
- Badges, attention requests and notification banners were sent but not looked at on screen.
- The bytes of the double-answered OSC 7501 query were not captured.
- Why the very first iTerm2 open took 43 s.
- iTerm2 Python API events were read about, not run.
