# The daemon contract for the language experiment

This is everything a daemon must do to be tested by the referee's runner and battery. It was written from what the Go core in `research/spikes/verification/` does today (`proto.go`, `core.go`, `host.go`), so the Go starting point meets sections 1 to 8 already. Section 9 is what the five contest features add. A daemon in any language can be written from this page without reading the Go code.

Where the Go core does something by accident rather than by decision, the page says so and names the rule to follow. When the two differ, this page wins.

## 1. Starting and stopping

The runner starts the daemon with a command it is given, for example:

```
runner run --daemon-cmd '/path/to/ph daemon {sock} {state} {log} {restore}' --workflows workflows/core
```

The runner fills in the placeholders:

| Placeholder | Meaning |
|---|---|
| `{sock}` | Unix socket path to listen on. Always under `$HOME`, short (macOS caps socket paths at 104 bytes). |
| `{state}` | File where the layout is saved after every change. |
| `{log}` | Optional log file. The runner never reads it. |
| `{dir}` | A fresh empty folder for this run, also the daemon's working directory. |
| `{restore}` | The word `restore` when the runner restarts the daemon after killing it, else empty. |

The daemon runs in the foreground until it gets SIGTERM or SIGKILL. It must have its socket accepting connections within 5 s. Anything printed to stdout or stderr goes to `{dir}/daemon.stderr`, which the runner attaches to failure reports, so print panics and stack traces there.

Environment the runner sets for the daemon:

| Variable | Meaning |
|---|---|
| `PH_DEFAULT_CMD` | The program for a pane opened without argv (by `newtab`/`split` with empty argv, or by `C-a c`, `C-a s`, `C-a i`). Split on spaces. Falls back to `$SHELL`. The runner sets it to `<phfake> sh`. |
| `PH_SCROLLBACK_BYTES` | Feature 3: per-pane scrollback memory budget in bytes. Runner sets 4194304. |
| `PH_CLIENT_BUFFER` | Feature 4: per-client budget of unsent output in bytes. Runner sets 8388608. |

Accident in the Go core: it ignores `PH_DEFAULT_CMD` and starts its own built-in fake shell (`ph fake sh`, the daemon binary re-executing itself). That behaves the same in every workflow, so it is tolerated in the baseline, but a new daemon must not contain fake programs. Pane programs are always started from argv exactly as given.

**Socket file.** On start, if `{sock}` exists and nothing answers on it, remove it and listen. If another daemon answers on it, exit with a non-zero code and leave it alone. (Accident in the Go core: it removes the file unconditionally, so a second daemon silently takes over a live one's socket. The battery checks this.)

**Restore.** With `restore`, read `{state}` and rebuild every tab, split, pane name, the tab order and the active tab and pane, then start every pane's program again. A pane whose argv contains `--session-id X` is started with that pair replaced by `--resume X`; its saved argv stays the original. Without `restore`, start empty. (The simpler rule "always restore if the file exists" is fine too, as long as `{restore}` empty plus an existing file still works for the first start, which only happens in the battery's fault test.)

**Save.** Write `{state}` after every request that changes anything, including focus and tab switches, atomically (write a temporary file, then rename). The file format is the daemon's own; only the restore behaviour is tested.

**Exit codes.** 0 on SIGTERM. Non-zero if it cannot listen. Nothing else is tested.

## 2. Transport and framing

A Unix stream socket. Every message in both directions is a frame:

```
1 byte type | 4 bytes payload length, big-endian | payload
```

| Type | Direction | Payload |
|---|---|---|
| `J` | both | One JSON object: a request or a reply. |
| `O` | daemon to stream client | Raw pane output bytes. |
| `E` | daemon to stream client | JSON status event `{"pane":"A","state":"blocked","kind":"permission"}`. |
| `R` | daemon to stream client | Feature 4: bytes that redraw one pane on a blank terminal. |

**One request per connection.** The client connects, sends one `J` frame, reads one `J` reply, and the daemon closes the connection. The only exception is `subscribe`, after whose reply the connection becomes a stream (section 7).

**Bad input.** A frame that is not type `J`, a payload that is not a JSON object, an unknown op, or a frame larger than 16 MiB: reply `{"ok":false,"err":"..."}` if you can, otherwise close the connection. Never crash, never hang, and never allocate the length a frame header claims before the bytes arrive. A connection that sends nothing for 5 s, or half a frame and then nothing, is closed. (Accidents in the Go core: it allocates whatever length the header claims, up to 4 GiB; it closes silently instead of replying to bad frames; it never times out a silent connection. The battery measures all three.)

## 3. Requests and replies

Request fields (all optional except `op`):

| Field | Type | Used by |
|---|---|---|
| `op` | string | every request |
| `pane` | string | target pane by name; empty means the focused pane |
| `name` | string | name for a new pane; empty means `p<id>` |
| `argv` | string array | program for a new pane; empty means `PH_DEFAULT_CMD` |
| `cwd` | string | working folder for a new pane; empty means the folder of the pane it splits |
| `data` | bytes, **base64** in JSON | input bytes, split direction, resize direction |
| `cols`, `rows` | int | `ui-size` |
| `a`, `b` | int | `tab`, `state` |
| `history` | bool | `read` (feature 3) |
| `tab`, `to` | int | `move-pane`, `move-tab` (feature 2) |
| `dir` | string | `move-pane` (feature 2) |

`data` is base64 because Go's JSON encoder writes byte arrays that way. It is an accident, but it is binary-safe and every language has base64, so it stays the rule. `a` and `b` are overloaded integers from round 3, also an accident; new ops use named fields instead.

Reply: `{"ok":true|false, "err":"...", "id":N, "text":"...", "data":"base64"}`. Only `ok` is always present.

| op | What it does | Reply |
|---|---|---|
| `newtab` | New tab at the end holding one new pane running `argv`; the new tab becomes active and the pane focused. | `id`, `text` = pane name |
| `split` | Split `pane` (or the focused one); `data` = `"v"` puts the new pane below, anything else to the right. The new pane is focused. | `id`, `text` |
| `kill` | Close `pane`: end its program (section 6) and remove it from the layout. | ok |
| `focus` | Focus `pane` and make its tab active. | ok |
| `tab` | `a` > 0: make tab `a` (1-based) active. Else `b` = +1 or -1: next or previous, wrapping. | ok |
| `ui-size` | The attached client's window is `cols` x `rows`. Ignored unless cols > 2 and rows > 3. Every pane is re-laid out and its program told its new size. Sizes above 1000 x 1000 may be refused with an error. | ok |
| `resize-pane` | Move the nearest divider of `pane`; `data` = one byte `L`, `R`, `U` or `D`; `a` = cells. | ok |
| `input` | Raw bytes from the client's outer terminal: keys, pastes, replies to the client's queries (section 5). | ok |
| `send` | Raw bytes written to `pane`'s program as is (an agent's send-text). | ok |
| `key` | `data` = a key name such as `C-c`, `S-Enter`, `Up`, `a`; encoded for `pane` with its current modes. Unknown names: error. | ok |
| `attach`, `detach` | A UI client came or went. Counted in `clients`. Attaching marks the focused pane seen. | ok |
| `next-needy` | Same as the `C-a N` key (section 5). | ok |
| `redraw` | Bytes that recreate `pane` on a blank terminal of the same size. | `data` |
| `state` | The snapshot (section 4). `a` = 1 also fills each pane's `redraw` field. | `text` = JSON |
| `subscribe` | Turns the connection into a stream (section 7). | ok, then frames |

A request naming a pane that does not exist gets `{"ok":false,"err":"no such pane X"}`. A request that needs a pane when there is none gets an error, never a crash. (Accident in the Go core: `key` and `redraw` with no pane dereference nothing and crash the daemon; see baseline.md.)

## 4. The state snapshot

`state` returns this JSON in `text`. Pane order within a tab is the split tree's leaves left to right, top to bottom. Tab order is the order the owner sees.

```json
{"cols":120,"rows":40,"focus":"A","clients":1,"subs":0,"drops":0,"unhandled":0,
 "tabs":[{"active":true,"mark":"blocked","panes":[
   {"name":"A","x":0,"y":1,"w":60,"h":38,"term_w":60,"term_h":38,"title":"size=60x38",
    "state":"blocked","kind":"permission","unseen":false,"text":"...","cursor":"3,2",
    "argv":["..."],"pid":1234,"exit":"","mode":""}]}]}
```

| Key | Meaning |
|---|---|
| `cols`, `rows` | Client window size. Row 0 is the tab bar. |
| `focus` | Focused pane's name (the active pane of the active tab). |
| `clients` | Attached UI clients (attach minus detach). |
| `subs` | Open stream connections. |
| `drops` | Feature 4: stream clients dropped for going over budget, since start. |
| `unhandled` | Input sequences or prefix keys that did nothing. |
| `tabs[].active`, `.mark` | Whether the tab is in front; its attention mark: the worst of its panes, ranked `blocked` > `error` > `done` > `working` > empty. A pane's mark is `blocked` if blocked, its state if it is done or error and unseen, `working` if working, else empty. |
| `x`,`y`,`w`,`h` | The pane's box in the window (section 8). |
| `term_w`,`term_h` | The size the pane's terminal emulator has. Must equal `w`,`h`. |
| `title` | The pane's window title (OSC 0/2). The fake programs set it to `size=WxH` of what they were told. |
| `state`, `kind` | From OSC 7501 (section 6): `none`, `idle`, `working`, `blocked`, `done`, `error`; kind `permission`, `question`, `auth` or empty. |
| `unseen` | A `done` or `error` nobody has looked at: true when it arrives while the pane is not focused with a client attached, false once it is. |
| `text` | The visible screen as plain text, trailing spaces and trailing empty lines trimmed, rows joined with `\n`. |
| `cursor` | `x,y` of the cursor in the visible screen, 0-based. |
| `redraw` | Only with `a`=1: `same` if replaying `redraw` into a fresh emulator gives the same cells and cursor, else a short description. |
| `argv` | The argv the pane was started with (the original one after a restore). |
| `pid` | Feature 1: the pane program's process id; 0 once it has ended. |
| `exit` | Feature 1: empty while running; `N` for exit code N; `sigN` for killed by signal N. |
| `mode` | Feature 5: `copy` in copy mode, else empty. |

The runner flattens this into `pane.key=value` pairs (`A.size=60x38`, `A.pos=0,1`, `A.term`, `A.prog` (title without `size=`), `A.state`, `A.kind`, `A.unseen`, `A.text`, `A.cursor`, `A.tab`, `A.pid`, `A.exit`, `A.mode`), plus `tabs`, `active` (1-based), `focus`, `clients`, `subs`, `drops`, `unhandled`, `tab.N.mark` and `tab.N.panes` (names joined with commas). Those are the names the workflows use.

## 5. Keys, pastes and the outer terminal

The client puts the outer terminal (Ghostty) in kitty keyboard mode with flag 1 and bracketed paste, and sends the daemon exactly the bytes the terminal produces, in `input`. The daemon decodes them into key, paste, mouse and focus events, runs the prefix bindings, and re-encodes everything else for the focused pane according to the modes that pane's program asked for (legacy, kitty flags, bracketed paste).

How the runner writes keys: plain printable keys and Enter (`\r`) as themselves; any key with modifiers as kitty CSI u, `ESC [ codepoint ; 1+mods u` with shift 1, alt 2, ctrl 4 (so `C-a` is `ESC[97;5u`, `S-Enter` is `ESC[13;2u`, `N` with shift is plain `N`); Escape as `ESC[27u`; arrows as `ESC[A` to `ESC[D`. A paste is `ESC[200~` text `ESC[201~`.

Prefix `C-a`, then:

| Key | Action |
|---|---|
| `s` / `i` | split right / below, default program |
| `c` | new tab, default program |
| `x` | close the focused pane |
| `N` | focus the pane waiting longest for the owner: blocked panes first, then unseen done or error, oldest first; skip the focused one |
| `n` / `p` | next / previous tab |
| `1`..`9` | tab by number |
| `C-a` | next pane in the tab |
| `!` | feature 2: move the focused pane to a new tab |
| `[` | feature 5: copy mode |

Replies from the outer terminal to the client's own queries (`ESC[?1u` kitty flags, `ESC[?...c` device attributes) arriving in `input` are swallowed, never passed to a pane. A program in a pane that asks the terminal a question (DA1 `ESC[c`) gets exactly one answer, from the daemon's emulator.

A pasted block goes to a program with bracketed paste on as one bracketed block; to a program without it as the plain text with line ends as `\r`.

## 6. Panes, programs and status

A pane's program is started on a new pty with the pane's size, as a session leader with the pty as its controlling terminal. Environment: the daemon's own, plus `PH_PANE=<pane name>` (the Go core sets the numeric id; either passes, no workflow reads it) and `TERM=xterm-256color` (the Go core does not set it; no workflow reads it yet). When a pane's box changes, the pty is resized (the program gets SIGWINCH) and the emulator resized to the same size.

**Status.** A program reports status with OSC 7501: `ESC ] 7501 ; state=<s>[:kind=<k>] ESC \`, `s` in `idle working blocked done error clear` (`clear` sets `none`). A shell prompt mark `ESC ] 133 ; A` in a pane's output sets its state to `none`: the agent that was running there is gone even if it never said so.

**A program ends.** Today (Go core): the pane is removed whatever the reason, its sibling takes the space, and if it was focused its tab's first remaining pane is focused. Feature 1 changes this, see section 9.

**Closing a pane** (`kill`, `C-a x`): send SIGHUP to the program's process group, close the pty. Feature 1 adds: if it is still alive after 1 s, SIGKILL the group; always reap it.

## 7. Streams

`subscribe` replies ok and then sends frames until the client or the daemon closes. Today (Go core): every pane's output as `O` frames with no pane name, and every status change as `E`, through a queue of 16 frames (`a` can raise it); a client whose queue is full is dropped. Accidents: the `O` frames do not say which pane they belong to, no redraw is sent first, and a dropped client whose socket is full is never actually disconnected (see baseline.md). Feature 4 replaces this; see section 9.

## 8. Layout

Row 0 is the tab bar. A pane alone in its tab gets the whole area below it: `cols` x `rows-1` at `0,1`. In a tab with several panes, each split divides its rectangle: side by side, the left gets `round((W-1) * ratio)` columns (at least 1, at most W-2), then a one-column divider, then the rest; stacked, the top gets `round(H * ratio)` rows (at least 2, at most H-2). Every pane in a split tab then gives its bottom row to a border line. A new split has ratio 0.5 and the new pane goes right or below. When a pane is removed, its sibling takes the parent's place. The runner checks after every step that no pane leaves the window, none overlap, every cell is a pane or a one-column divider, the focus is in the active tab, exactly one tab is active, every terminal and program has its pane's size, and the focused pane with a client attached is never `unseen`.

The lone-pane rule differs from tmux (tmux keeps a border row; we give it back). That was a deliberate choice left open in ADR-002, not an accident.

## 9. What the five features add

**Feature 1: how a program ends.** Snapshot gains `pid` and `exit`. Exit code 0: the pane is removed as today. Non-zero code, or killed by a signal: the pane stays where it is, with `exit` = `N` or `sigN`, `state=error`, `unseen` true unless it is focused with a client attached (so its tab shows `error`), its last screen kept, its box unchanged, until it is closed with `kill` or `C-a x`. Closing a pane ends its program within 3 s even if it ignores SIGHUP (SIGKILL the group after 1 s). No pane program is ever left as a zombie. `send` and `input` to an ended pane are ignored.

**Feature 2: moving panes and tabs.** `move-pane` with `pane`, `tab` (1-based target; 0 = a new tab at the end) and `dir` (`v` below, else right): the pane leaves its tree as if closed (its sibling takes the space; an emptied tab disappears and later tab numbers shift down) and is split next to the target tab's active pane. Its program, screen and process stay the same; it is told its new size; it is focused and its tab becomes active. `move-tab` with `tab` and `to` (both 1-based): moves the tab to position `to`; the active tab stays the same tab. `C-a !` moves the focused pane to a new tab at the end. All of it is saved and restored.

**Feature 3: scrollback.** Each pane keeps scrollback within `PH_SCROLLBACK_BYTES` of emulator memory (default 10 MiB when unset); the oldest lines go first. `read` with `pane` and `history: true` returns in `text` the whole scrollback plus the visible screen as plain text (same trimming as the snapshot `text`), oldest first. With `history` false it returns the visible screen. Measured for orientation: libghostty-vt with a 4 MiB cap keeps 3,650 rows of a 120-column pane.

**Feature 4: streams with a budget.** `subscribe` with `pane` = P streams only P: first one `R` frame (bytes that redraw P on a blank terminal of its size, as `redraw` returns), then P's output as `O` frames, in order, nothing lost or repeated. (`subscribe` without `pane` keeps today's behaviour.) The daemon holds up to `PH_CLIENT_BUFFER` bytes (default 8 MiB) of output a client has not read yet. Under that, the client is never dropped and the pane's program is never slowed by it. Over that, the daemon closes the client's connection and adds one to `drops`. A slow or stalled client never delays other clients or requests: a `state` request answers within 250 ms while a pane floods. A client that reconnects gets a fresh `R` frame first.

**Feature 5: copy mode.** `C-a [` puts the focused pane in copy mode (`mode=copy`) with a copy cursor at the pane's cursor. Keys in copy mode go to copy mode, never to the program: `h j k l` and the arrows move one character or row (a wide character is one step; the cursor never rests on its second cell); `0` and `$` go to the first and last character of the row; `g` goes to the oldest line kept in the scrollback, `G` to the bottom; `v` starts a selection at the cursor; `y` copies the selection (from the start to the cursor, inclusive, in reading order whichever came first) into the daemon's copy buffer and leaves copy mode; `q` or Escape leaves without copying. The copied text has trailing spaces trimmed on each line, rows the emulator soft-wrapped are joined with no newline, other rows are joined with `\n`, and wide characters appear once. The program keeps running in copy mode; its output does not move the view or the selection. `get-buffer` returns the copy buffer in `text`. These rules match tmux 3.4's vi copy mode for the cases in the workflows (checked).
