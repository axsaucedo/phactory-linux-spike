# Spike: our own client, drawing tabs and splits inside the owner's terminal (shape a)

Date: 2026-12-20. Machine: a Mac (Apple silicon, macOS 27.2), Go 1.26, libghostty-vt 1.1.0 prebuilt, go-libghostty at cb560b3, tmux 3.4. Code: `research/spikes/tui-client/` (a copy of `spikes/core-go/`, extended; `./build.sh` builds `bin/amux`).

**Summary for the design**

- **Split input can be made correct, and it was not hard.** A decoder for what the outer terminal sends plus libghostty-vt's own encoders, set from each pane's mirror terminal, delivered exactly what Ghostty itself delivers on every key the client does not bind: 28 of 32 keys in a kitty-mode pane and 28 of 32 in a legacy pane, side by side in one split, with zero bytes leaking into the other pane. tmux 3.4 in the same split dropped shift-enter and ctrl-enter in both panes and downgraded 9 kitty keys to legacy. **measured** (`keys_split.py`)
- **Real Claude Code in both panes of a split passed every check:** shift-enter inserts a newline, a three-line paste stays in the prompt (status stayed idle), a click focuses a pane, nothing typed or pasted shows up in the other pane. **measured** (`claude_split.py`)
- **The re-encoder is about 520 lines** (decoder 360, routing in the client about 160). The whole spike adds about 1,660 lines over core-go and removes the 250-line crude composer. **measured** (`git diff --stat`)
- **Composing costs latency, not correctness.** Echo through the client in a split: p50 2.0 ms against 0.7 ms for tmux and for our pass-through attach, p99 16 ms. Fine for typing; the tail is our frame drawing and could be cut. Scrolling two panes cost the same CPU as tmux. Redraw matched the daemon cell for cell (0 differing cells in 7 compares with Neovim and Claude). **measured**
- **I recommend composing every tab, even a single pane,** not "pass-through when alone". The tab bar with status glyphs is the product, and mixing the two modes means swapping all of the outer terminal's modes on every tab switch. What composing loses (images, hyperlinks, fancy underlines) is listed below and is the real cost of this shape.
- **Layout now lives in the daemon** (tabs, split trees, rectangles), so detach and reattach restore everything and `amux list -json` gives the harness and agents the same picture the client draws.
- **A daemon with this client is running for the owner to try** (section "Try it").

## The two hypotheses

**H1, split input.** In a split that we draw, the outer terminal never sees each pane's keyboard, paste and mouse requests. Input can still be made correct by putting the outer terminal in its richest input mode, decoding what arrives, and re-encoding each event for the focused pane with libghostty-vt's encoders and that pane's modes. **Held.**

**H2, a client the owner can try.** Grow the crude composer into something a person can sit in for ten minutes next to tmux: tabs with status, splits with borders, the usual keys, resize, detach. **Held, with gaps listed below.**

## What I built

| File | Lines | What it does |
|---|---|---|
| `input.go` | 360 | The re-encoder. Decodes kitty `CSI u`, modifyOtherKeys `CSI 27;m;c~`, legacy control bytes and `ESC` prefixes, `CSI`/`SS3` cursor and function keys, SGR mouse, bracketed paste, focus, and the outer terminal's replies to our own queries (swallowed). Re-encodes keys with libghostty's key encoder, mouse with its mouse encoder (pane-relative), paste with its paste encoder, focus with its focus encoder |
| `layout.go` | 330 | Daemon side: tabs, each a binary tree of left/right and top/bottom splits; rectangles for the client's size; resize the ptys; folder of the foreground process (`proc_pidinfo`) so splits open where Claude runs; layout JSON broadcast as `L` frames |
| `ui.go` | 884 | The client: outer terminal setup and teardown, mirrors of each pane fed by its own stream, key bindings, mouse routing, tab bar, borders with the smiley, cell drawing |
| `daemon.go`, `main.go` | +90 | Layout ops (`split`, `newtab`, `focus`, `tab`, `resize-pane`, `ui-size`, `layout`), a pane that exits leaves the layout, `AMUX_SHELL` |
| `keys_split.py`, `claude_split.py`, `bench.py`, `redraw.sh` | 200, 100, 135, 30 | The tests below |

Lines added over the core-go base, by concern (non-test Go, approximate where a file mixes concerns): re-encoder about 520, layout about 400 in the daemon plus 150 in the client, drawing about 330, keys and bindings about 170. Total `+1,664 / -255` (the crude composer is gone). **measured** (`git diff --stat a3a9fe3`, line ranges in `ui.go`)

### How the input path works

1. On start the client writes `CSI ? u` (kitty flags query) and `CSI c` (DA1) and waits up to 500 ms for the DA1 answer. If the kitty answer came first, it pushes kitty flag 1 (disambiguate); otherwise it asks for modifyOtherKeys level 2 (`CSI > 4;2 m`). It then turns on bracketed paste, SGR any-motion mouse (1003 + 1006) and focus events, and enters the alternate screen.
2. A decoder turns the byte stream into events. Incomplete sequences wait for the next read; a lone `ESC` becomes the Escape key after 25 ms of quiet. Replies to queries (`CSI ? ... u`, `CSI ? ... c`, anything else starting `CSI ?` or `CSI >`) are dropped and never reach a pane.
3. Keys go through the bindings first. Everything else is encoded for the focused pane with `KeyEncoder.SetFromTerminal(mirror)`, so a pane that asked for kitty flags gets `CSI 13;2u` for shift-enter and a pane that did not gets `CSI 27;2;13~`, exactly as Ghostty would send them.
4. A paste is wrapped in brackets only if that pane turned bracketed paste on.
5. Mouse: row 0 is the tab bar (a click selects a tab). Otherwise the pane under the pointer is hit-tested; a press focuses it (sending focus-out to the old pane and focus-in to the new one if they asked for focus events, as tmux does) and is also forwarded. Coordinates are translated into the pane's rectangle and encoded with the pane's own tracking mode and format. A drag stays with the pane it started in. The wheel goes to the pane under the pointer, not the focused one: as mouse events if it tracks the mouse, as three arrow keys if it is in the alternate screen, and otherwise it scrolls our own view of that pane's scrollback.

### Who answers terminal queries

In composing mode **the daemon is the only answerer.** The client subscribes without the pass-through flag, so the daemon's libghostty terminal answers DA, cursor position, mode reports and `OSC 7501 ; ?` for every pane. The client's mirrors are built without a write-pty callback, so they answer nothing, and the outer terminal's replies to the client's own two queries are swallowed by the decoder. The doubled DA and cursor-position replies the Rust spike saw in pass-through cannot happen here, because the outer terminal never sees a pane's query. The probe's cursor-position query in the events run got exactly one reply, from the daemon. **measured** (the probe log's first chunk)

## H1: the key table in a two-pane split

`keys_split.py` adds an `amux` target to the round 2 oracle (libghostty-vt as the outer terminal, `probe.py` in the panes). For both targets it presses tmux-like keys through the outer terminal: `C-a s` to split, `C-h` / `C-l` to move. The left pane runs the probe in kitty mode, the right pane in legacy mode, both at once. Before each row the harness puts focus back on the intended pane through the target's CLI, because some rows are bound keys that move focus (`C-l`, `C-a`). Every row also records what reached the **other** pane. Full table: [tui-client/keys-split-table.md](tui-client/keys-split-table.md), raw data `keys-split.json`. One run of both targets takes about 76 s. **measured**

`same` means identical to `direct` (Ghostty straight into the probe, no multiplexer).

| pane | key | direct | amux ui | tmux 3.4 |
|---|---|---|---|---|
| kitty | shift-enter | `^[[13;2u` | same | **nothing** |
| kitty | ctrl-enter | `^[[13;5u` | same | **nothing** |
| kitty | alt-enter, shift-tab, alt-backspace, esc, ctrl-c, ctrl-r, ctrl-/, alt-b, alt-. | CSI u forms | same | legacy forms (`^[^M`, `^[[Z`, `^[^?`, `^[`, `^C` ...) |
| kitty | f1 | `^[[P` | same | `^[OP` |
| kitty | home / end | `^[[H` / `^[[F` | same | `^[[1~` / `^[[4~` |
| kitty | a, é, enter, tab, backspace, arrows, shift-up, ctrl-left, alt-left, pgup, delete, f5, shift-f5, f12 | | same | same |
| legacy | shift-enter | `^[[27;2;13~` | same | **nothing** |
| legacy | ctrl-enter | `^[[27;5;13~` | same | **nothing** |
| legacy | home / end | `^[[H` / `^[[F` | same | `^[[1~` / `^[[4~` |
| legacy | the other 25 keys | | same | same |
| both | ctrl-l, ctrl-a, ctrl-shift-a, alt-1 | the key | nothing (bound: move right, prefix, tab 1) | nothing (same bindings) |
| events | paste of 2 and of 3 lines | `^[[200~line1^Jline2^[[201~` | same | same |
| events | click, wheel up | `^[[<0;6;7M...` | at the right pane-relative row (11, as the probe's cursor report predicts) | same as amux |
| events | focus out then in | `^[[O^[[I` | same | same |
| events | wheel over the unfocused pane | | reaches that pane; focus unchanged | same |
| events | click the unfocused pane | | that pane gets `^[[I` then the click; the old pane gets `^[[O` | identical |
| events | then type `a` | | `a` in the clicked pane | same |
| all rows | leak into the other pane | | **none** | none |

Before the refocus fix the first run showed 15 "leaks". They were not leaks of the re-encoder: `C-l` (move right) moved focus mid-table and later keys correctly went to the newly focused pane. tmux hid the same effect only because its `C-a C-A` happened to move focus back. A structural action in a key table needs its own check, as the oracle spike warned.

**When the outer terminal has no kitty keyboard.** With the kitty request turned off (`AMUX_LEGACY_KEYS=1`) and Ghostty's library as the outer terminal, shift-enter still reached both panes correctly (`CSI 13;2u` in the kitty pane, `CSI 27;2;13~` in the legacy pane), because Ghostty sends the modifyOtherKeys form for modified Enter on its own and the decoder understands it. Esc, ctrl-c, alt-b, shift-tab and ctrl-/ also came through right. **measured.** In a terminal that sends a bare `CR` for shift-enter, nothing can tell it from Enter. The fallback then is the key the agent already accepts as a newline: alt-enter (`ESC CR`), which Claude Code treats as a newline, and which the decoder passes on as alt-enter. Ghostty supports the kitty protocol (it is the reference here). For **iTerm2 3.7.9** (measured: `Info.plist`), secondary sources say iTerm2 supports the kitty protocol since about 3.5 when an app pushes flags, possibly gated by the profile setting "Apps can change how keys are reported" (**reported**: [iterm2-discuss thread](https://groups.google.com/g/iterm2-discuss/c/8K_Ilf_0QEk), [terminal keyboard protocol survey](https://blog.fsck.com/releases/2026/02/26/terminal-keyboard-protocol), [iTerm2 CSI u page](https://iterm2.com/documentation-csiu.html)). I did not run the client in iTerm2; the real-terminal worker is the place to confirm it. Inside tmux 3.4 the client would get no shift-enter at all, so it must run outside tmux.

## H1: real Claude Code in both panes

`claude_split.py`: two Claude Code sessions (`command claude --setting-sources project,local --model claude-haiku-5-5`, throwaway folder under `./tmp`) side by side under `amux ui`, 160x45, libghostty-vt as the outer terminal. **measured**, all passed:

| Check | Result |
|---|---|
| Click in the left pane focuses it | yes (`focus` in the layout JSON became 1) |
| Type `alpha`, shift-enter, `beta` in the left pane | the prompt shows `alpha` and `beta` on two lines, not submitted |
| Nothing of it in the right pane | yes |
| Click in the right pane focuses it | yes |
| Paste `one-line\ntwo-line\nthree-line` | all three lines in the prompt, status stayed `idle` (not submitted) |
| Nothing of the paste in the left pane | yes |
| Three wheel notches over the left pane while the right is focused | focus stayed on the right pane, the right pane's screen did not change |

The probe rows above show the wheel reaching the pane under the pointer. In the Claude run there was nothing to scroll, so "scrolls the right pane" is shown by routing, not by a moved screen.

## H2: the client

What it does now (all **measured** by the harness smoke run unless marked):

- **Tab bar** on the top row (colour235 bar, active tab white on colour234, accent colour39), each tab's number, the folder name of its active pane, and **one status glyph per pane**: `◐` working, `●` blocked, `✓` done, `○` idle, `✗` error, `·` unknown. Shapes and colours both, borrowed from tuios; a pane that never reported is `·` (unknown), never `○` (idle). On the right: `● N needs you` when anything is blocked, then `(•ᴗ•) amux`. A `^A` marker shows while the prefix is armed. Glyph text came from the daemon's OSC 7501 status (idle was seen live; working and blocked were shown by core-go and not re-run here).
- **Splits** left/right and top/bottom with a one-column divider and, as in tmux with `pane-border-status bottom`, a border line under every pane of a split: `─ (•ᴗ•) ○ claude ~/proj ─────`, blue and bold for the focused pane, grey otherwise. When a pane is blocked the border also shows the agent's message. A pane alone in its tab has no border.
- **Keys:** prefix `C-a`; `s` split left/right and `i` top/bottom in the current pane's folder; `c` new tab in that folder; `x` close pane; `d` detach; `N` next pane that is blocked, else done; arrows or `h/j/k/l` resize by 5 cells, repeatable for 600 ms like tmux's `-r`; `C-a C-a` next pane. Root: `M-1..9` tab, `C-PageUp/PageDown` previous/next tab, `C-h/j/k/l` move between panes, `Ctrl-\` detach. Smoke-tested: split s, split i, resize twice with one prefix, new tab, `M-1`, `C-PageDown`, close, detach (the daemon kept all panes). `N`, `C-a C-a` and the tab-bar click were not exercised by a test.
- **Resizing the outer terminal reflows the layout:** 100x30 to 80x24 gave 32/47 columns and 11/10 rows, ratios kept.
- **Layout in the daemon:** detach and attach again restores tabs, splits and focus. `amux list -json` prints `{cols, rows, focus, tabs: [{id, name, active, panes: [{id, x, y, w, h, border, cwd, active, state, kind, msg, cmd}]}]}`, which is what the harness used.
- **Panes do not attach to tmux:** new panes run `AMUX_SHELL` (`/bin/zsh -f` for the try daemon), and every pane has `AMUX_PANE` set and `TMUX` removed, as in core-go.
- Polish details that cost little: the cursor shape the focused program asked for is passed on (DECSCUSR, not verified by eye); our frames use synchronised output, and a pane that holds a synchronised frame is not redrawn for up to 200 ms; a wide character that would cross the pane edge is drawn as a space; the tab bar and borders are only re-sent when they change.

**Why compose every tab, not "pass-through when alone".** Pass-through gives a single pane everything for free (images, hyperlinks, every underline style, the outer terminal's own selection) and costs nothing in code. But the tab bar and the status glyphs are the point of this product, and pass-through cannot keep a row of the screen for them: the program owns the whole screen, scroll regions and alternate screen included. Mixing modes would also mean replaying a pane's modes onto the outer terminal on every switch into a single-pane tab, and undoing them (kitty flags, mouse, paste) when switching back to a split, with a full redraw both ways. That is two input paths to test instead of one. Since the re-encoder turned out correct and small, one composed path is simpler. Keep `amux attach <pane>` as the escape hatch for the rare case that needs pass-through (an image viewer, a full-screen pane in another terminal).

## Measurements

| Measure | amux | Reference | How |
|---|---|---|---|
| Echo latency at the client pty, 200 keys, quiet machine | pass-through attach: p50 0.67 ms, p99 3.1 ms. ui in a split: p50 1.96 ms, p90 7.1 ms, p99 15.8 ms, max 20.6 ms | tmux 3.4 split: p50 0.74 ms, p99 4.3 ms | `bench.py`, **measured** |
| Same, second run while the redraw test ran beside it | attach p50 0.66 ms; ui p50 6.4 ms, p99 20.6 ms | tmux p50 0.18 ms, p99 1.3 ms | **measured**; shows the ui is the most load-sensitive |
| CPU while both panes of a split print 200,000 lines each | 5.1 s wall; daemon 3.7 s CPU, client 0.7 s | tmux: 4.4 s wall; server 4.2 s, client 0 | `bench.py` second run, **measured** |
| Redraw: client inside a pane of a second daemon, each composed pane compared with the real pane cell by cell (text, colours, bold, faint, italic, inverse, underline) | **0 differing cells** in 7 compares: Neovim on a 3,000-line file with CJK and emoji, after `:vsplit` and a jump, after `:help`; Claude Code idle and with text typed | | `redraw.sh` + `region.py`, **measured** |
| Key table run, two targets | 31 s amux, 33 s tmux | | **measured** |

The latency is all ours: the echo travels the same daemon path as pass-through (0.67 ms) and then waits for the client to draw a frame. A first version redrew the whole tab bar and every border on each key (about 5 KB per keystroke); sending chrome only on change cut that to one pane row. A further cut is to draw only the dirty row without re-querying the render state of every visible pane. The p99 of 16 to 20 ms is still below a 60 Hz frame and was not felt in the smoke runs, but the owner should judge it by eye.

## What still breaks or is missing

- **Images.** Kitty graphics and sixel are lost in a composed pane: the mirror holds them, but the client would have to re-emit them clipped to the pane, which is real work (a placement per image, clipping, z-order). This is the biggest functional loss of this shape. Claude Code does not need images today; image viewers and some TUIs do.
- **Hyperlinks (OSC 8), curly and coloured underlines, the window title, the palette.** Each is more output code in `cellSGR`; hyperlinks need a per-cell link lookup. Not done. Strikethrough, overline, blink and invisible are done.
- **Wide characters at a pane edge** are drawn as a space (the character is lost there, as in tmux). Wide characters inside a pane were exact in the Neovim compare.
- **Cursor shape** is forwarded but not checked by eye. Cursor colour is not.
- **Synchronised output** of a pane is honoured with a 200 ms cap; not measured against a tearing test.
- **Selection and copy.** With mouse reporting on, the outer terminal's own selection needs a modifier (Option-drag in iTerm2, Shift-drag in Ghostty; **reported**, not tested), and it selects across both panes, as with tmux. tmux has a vi copy mode to the clipboard, so we need our own: libghostty-vt already has selection and search on a terminal (`selection.go`, `search.go` in the binding), and the client already has a scrollback view per pane (the wheel uses it). Copy mode is then: freeze the mirror's viewport, a cursor moved by vi keys, `v` to start a selection on the mirror, `y` or Enter to read the selected text and write it to the clipboard with OSC 52 (works over ssh) or `pbcopy` (local), plus drawing the selection inverted. My estimate is 300 to 400 lines, about the size of the re-encoder. Not built.
- **Mirror scrollback** is capped at 10,000 lines per pane in the client; deeper history lives only in the daemon.
- **Bound keys are taken from programs**, as in tmux: `C-h/j/k/l` never reach a shell or Neovim (Neovim pass-through, which the brief left optional, is not done), `C-l` clear-screen included. A real version should make the root bindings configurable and say which keys they take.
- **A client killed with SIGKILL** leaves the outer terminal in kitty, mouse and alternate-screen modes (the same as core-go's attach); `reset` fixes it.
- **The `done` state never clears** when he looks at the pane, so `N` keeps finding it. The daemon should mark done as seen on focus.
- **One UI size for the daemon.** Two clients of different sizes fight: the last one to send its size wins.

## What a real version of this client still needs, and its size

Estimates, not measured. On top of what is here (about 1,600 lines of client plus layout):

| Piece | Lines |
|---|---|
| Copy mode with vi keys, search, OSC 52 and pbcopy | 300-400 |
| Hyperlinks, underline styles, title, cursor colour | 100-150 |
| Zoom, swap and move panes and tabs, rename tabs, break a pane to a tab | 150-200 |
| Config for keys and colours (one file, reload on change, refuse a bad file) | 150-250 |
| Done-as-seen, attention key across tabs, quiet notifications | 100 |
| Images (kitty graphics placements clipped to panes) | 300-500, optional |
| Neovim-aware `C-h/j/k/l`, popup shell (`prefix g`), screensaver | 150-300, optional |
| Tests: the oracle tables as CI, a hidden scenario set | 300 |

So a client the owner could live in is roughly **2,500 to 3,500 lines** of Go with images left out, on top of the daemon. That fits the "smallest credible daemon is about 3,500 lines" from round 2 for the whole product.

## Where this shape is weaker and where it is stronger

**Weaker than letting the terminal draw the splits (shape b) or a native window (shape c):**

- Everything the outer terminal does well per pane is lost or must be redone: images, hyperlinks, native selection, the terminal's own scrollback and search, smooth scrolling, per-pane font rendering.
- A terminal inside a terminal adds a frame of latency (2 ms median, up to 20 ms tail here) and doubles parsing: each byte is parsed by the daemon, by the client's mirror and by the outer terminal.
- We own the input stack. It is correct today against the harness, but every new terminal protocol (kitty key event types, new mouse modes) is ours to add. In shape b the terminal handles input natively for each pane.

**Stronger:**

- **Works over ssh and in any terminal**, including Linux machines and a phone ssh app: the client is just a program in a terminal. Shapes b and c are tied to one app on one Mac.
- **Full control of looks and status:** the tab bar, glyphs, borders with the smiley, the "needs you" count, and later a screensaver, all drawn by us, identical in iTerm2, Ghostty and over ssh.
- **One window, one process to reason about**, as with tmux: detach and reattach restore everything, and the layout is data an agent can read.
- **Input is better than in tmux 3.4**, measured: shift-enter and ctrl-enter work, kitty keys reach Claude and Neovim, and focus and mouse behave as in tmux.

## What this means for the design

- Shape (a) is viable: the input problem that round 2 found is solved by a small decoder in front of libghostty-vt's encoders. Do not use tmux's approach of translating everything to legacy keys.
- If shape (a) is chosen, compose every tab and keep `attach <pane>` as the pass-through escape hatch. One input path is easier to test than two.
- Keep layout in the daemon and the layout JSON as the contract; the harness, agents and any future client (native window, terminal tabs) all read the same thing.
- Make the oracle's split key table, the Claude split check and the redraw compare part of the test suite from day one; they found my own structural mistake within minutes.
- The weaknesses of this shape are images and native selection. For somebody who rarely uses images and is happy with a vi copy mode, they are acceptable. Budget the copy mode as part of the first version, not later.
- The status glyph language (shape plus colour, unknown distinct from idle) and the border label carry over to any shape.

## Try it

A daemon is left running for you with two panes side by side in one tab: a `zsh -f` shell on the left and an idle Claude Code session (Haiku, in a throwaway folder, no pending prompt) on the right. Daemon pid 17327, socket `~/.r3-tui.sock`, binary `tmp/try/amux`.

Run the client **outside tmux**, because tmux 3.4 drops shift-enter before it reaches us. Ghostty is simplest, since it runs the command itself:

```sh
/Applications/Ghostty.app/Contents/MacOS/ghostty -e tmp/try/amux ui
```

In iTerm2, a new window whose profile command is the same `.../tmp/try/amux ui` works too. Running it inside tmux also works for everything except shift-enter and ctrl-enter.

What to press: tmux-like keys. `C-a s` and `C-a i` split, `C-a c` new tab, `M-1..9` and `C-PageUp/PageDown` switch tabs, `C-h/j/k/l` move, `C-a` then arrows or `h/j/k/l` resize (press again quickly to repeat), `C-a x` closes a pane, `C-a N` jumps to an agent that needs you, `C-a d` or `Ctrl-\` detaches. Click a pane to focus it; click a tab to switch.

Ten minutes of things to notice:

1. In the Claude pane, type a line, press shift-enter, type another: you get two lines, not a submit. Paste three lines: they stay in the prompt.
2. Split the shell pane (`C-a s` with the shell focused): the new pane opens in the same folder. Split the Claude pane: the new shell opens in Claude's project folder.
3. Watch the glyphs in the tab bar and on the border while Claude works on a small prompt: `◐` working, `●` and a "needs you" count on the right when it asks permission, `✓` when done. The plain shells show `·` (unknown), never `○`.
4. Scroll the wheel over the pane you are not focused on: that pane scrolls, focus stays put. Over the shell pane the wheel scrolls our own view of its history; any key returns to the bottom.
5. Resize the window: the panes reflow and keep their proportions.
6. Detach (`C-a d`), run the same command again: tabs, splits and focus come back.
7. Typing feel: compare with tmux in another window. Is there any lag you can feel? (Measured: about 2 ms median, up to 20 ms worst.)
8. Looks: the colours are tmux-like; the borders carry a smiley. Tell me what you would change.
9. Selection: drag with the mouse does nothing native while the client has the mouse; Option-drag in iTerm2 or Shift-drag in Ghostty should select (across both panes). There is no copy mode yet.
10. Note any key you press that does not do what you expect.

Note: Claude Code in that pane shows "auto mode on" in its footer; give it only harmless prompts in the throwaway folder.

To stop everything: `kill 17327 && rm -f ~/.r3-tui.sock` (the panes exit with it).

## Not done / could not read

- Not run in iTerm2 or the Ghostty app; all runs used libghostty-vt as the outer terminal or a pty. iTerm2's kitty support is **reported**, not measured.
- No real copy mode, images, hyperlinks or Neovim-aware pane moves.
- `C-a N`, `C-a C-a` and tab-bar clicks were not exercised by a test; working and blocked glyphs were not observed live in this client (status plumbing is core-go's, measured there).
- The "wheel scrolls the right pane" check with Claude shows routing (focus and the other pane unchanged), not a scrolled screen.
- CPU at idle with the client attached, and wakeups during heavy output, were not measured.
- Side effects on the machine: a few throwaway Claude sessions (Haiku) in `./tmp/proj-a` and `./tmp/try-proj` of this worktree. No trust dialog appeared, so nothing was written to `~/.claude.json` by me as far as I saw.
