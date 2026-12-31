# Looks spike: stock Ghostty, one shader, driven by the daemon

Date: 2026-12-22. An M1 Max with a 120 Hz screen, Ghostty 1.4.0 unmodified. "Measured" means a script here printed it. "Seen" means we looked at a recording or a screenshot. "Read" means Ghostty's source or docs. "Reasoned" means we did not test it.

- [Verdict](#verdict)
- [Showpieces](#showpieces)
- [How it works](#how-it-works)
- [Every channel into a shader](#every-channel-into-a-shader)
- [Measurements](#measurements)
- [Limits](#limits)
- [Your own shaders, reloading and shipping](#your-own-shaders-reloading-and-shipping)
- [What it costs to build](#what-it-costs-to-build)
- [Recommendation](#recommendation)

## Verdict

1. Stock Ghostty can do nearly all of the look you described. Every pane moves on its own, several at once, with sharp text. The first visual spike said one pane at a time with smeared text. That was wrong.
2. The daemon can tell the shader everything: the box, old box, state and event times of 30 panes, 20 tabs, a popup and a sidebar. It uses 720 bytes of colour palette and no pixel of the screen.
3. Typing stays as fast: 0.7 ms median with 22 panes while things animate, against 0.5 ms without any of this.
4. At rest it costs nothing: 0% GPU and 0% CPU, if Ghostty's own animation loop is off. While something moves it costs 18 to 34% of GPU time in our small window. Three other shaders keep that loop on, and they alone cost 25 to 33% all the time.
5. It stops at what the picture does not contain. A closed pane or popup cannot fade out its own text, because Ghostty gives a shader no previous frame.

## Showpieces

Build once with `./build.sh` (a copy of ph in `./tmp`, nothing installed). Then run one of these from this folder. **Each opens a Ghostty window that comes to the front**, so run them when it suits you. They refuse to run without a terminal, so no agent can start them behind your back.

| Run | Watch | What you see |
|---|---|---|
| `./run.py tabs` | `media/tabs.mp4` | The active tab's light slides and stretches to the next tab. A blocked tab opens an amber line and breathes. A done tab gets a green line. |
| `./run.py focus` | `media/focus.mp4` | The ring round the pane in front leaps to the next pane. Its leading edge arrives first and its trailing edge catches up, like a cursor smear. |
| `./run.py split` | `media/split.mp4` | A pane slides in from its edge with its text. A closed one leaves a fading light as the neighbour grows over it. |
| `./run.py zoom` | `media/zoom.mp4` | A pane grows to fill the tab and goes back over the others. Then a divider moves. |
| `./run.py states` | `media/states.mp4` | Blocked breathes amber for 6 s, then stays bright. Done runs a green light round the edge once. Error blinks red twice. |
| `./run.py popup` | `media/popup.mp4` | A finder rises over a blurred, dimmed screen. |
| `./run.py sidebar` | `media/sidebar.mp4` | The sidebar slides in and every pane makes room. |
| `./run.py many` | `media/many.mp4` | The same with 22 panes. |
| `./run.py play` | | A window with your keys, to feel it. |
| `./run.py all` | | All of them in a row. |

Options: `--yours` adds the shaders whose files `SHADERS` names, with `:` between them (`media/focus-yours.mp4`, `media/split-yours.mp4`). `--light` uses a light theme. `--live` keeps a small light moving round working panes. `--stamp` lets Ghostty run the clock.

The clips were made before the last three changes: light no longer crosses the labels, panes are skipped faster, and large window padding is handled. `media/still-focused-pane.jpg` shows the final shader. We did not record again, since each recording takes the focus.

## How it works

The daemon draws the same cells as today, so any other terminal shows today's ph. In the same update it writes numbers into palette entries 16 to 255 (`OSC 4`). Ghostty hands the live palette to shaders as `iPalette`, exactly. The shader reads them and does three things:

- **Lines.** It covers the cell-drawn borders and draws its own thin ones, with the glow worked out from the distance to the line. It reads no neighbouring pixels for glow, so text never blooms.
- **Motion.** The cells jump to the new layout at once. For 220 ms the shader works out where each pane is on its way, and shows that pane's pixels shifted by whole pixels. That is why text stays sharp.
- **Time.** Every event has its own time stamp, so many animations run at once and typing restarts none.

A pane's program may use colours 16 to 255 too. The daemon draws every pane cell itself, so it sends those as true colour with xterm's standard values.

**Who runs the clock** was the main choice. We built three ways:

- **Tick** (recommended): the daemon sends its own clock every 8 ms, only while something moves. It works with Ghostty's loop on or off and does not touch the cursor.
- **Stamp**: a change of cursor colour starts Ghostty's clock. It sends less, but the loop must run, and it fails while a program hides the cursor.
- **Poke**: a stamp, plus rewriting one blank cell to ask for each frame. It is no clear win over tick.

## Every channel into a shader

Measured with `probes/run.py`, where the shader itself checks each number.

| Channel | Result |
|---|---|
| Palette 16 to 255 (`OSC 4`) | Exact, all 240 entries: 720 bytes. An OSC 4 longer than 2 KiB is dropped whole, so send at most 100 entries in one. |
| Cursor colour (`OSC 12`) | Exact, and stamps `iTimeCursorChange`. |
| Cursor stamp while the cursor is hidden | Does not work. |
| Cursor place, style, visibility | Work. The place gives the exact position of the cell grid. |
| Foreground and background (`OSC 10`, `11`) | Exact, but they change the screen. |
| Selection colour (`OSC 17`) | Does not arrive. It comes from the config only (read). |
| Cells as data, coloured blocks the shader hides | 4 bits a channel arrive, 1.5 bytes a cell. 8 bits do not, because of the conversion to Display P3. We do not need them. |
| Previous frame | None. Only `iChannel0`, this frame (read). |
| Time | `iTime`, and when the window last gained focus (read). |

Most of these reach the shader only when some cell also changed.

## Measurements

Our window was 1920 x 1130 pixels. A full screen has more pixels, so expect more GPU there (reasoned). GPU is our Ghostty's own GPU time as a share of the clock. The chip slows down when idle, so these shares look high, and they varied by about 10 points between runs. Two other spikes were running.

**Cost** (`./measure.py cost`). "Moving" is a worst case: focus or tab changes 5 times a second without a pause.

| Setup | Panes | At rest, CPU / GPU | Moving, CPU / GPU |
|---|---|---|---|
| ph as today, no shader | 1 | 0% / 0% | 0.6% / 0.5% |
| | 22 | 0% / 0% | 0.6% / 0.4% |
| **Ours, loop off, tick 8 ms** (final loops) | 1 | 0.4% / 0.1% | 11% / 18% |
| | 22 | 0.5% / 0.3% | 13% / 34% |
| Ours, loop off, tick 16 ms (earlier shader) | 1 | 0% / 0% | 6% / 11% |
| | 22 | 0% / 0% | 12% / 22% |
| Ours, slow lights at 30 a second (earlier shader) | 1 | 3% / 5% | 9% / 21% |
| | 22 | 3% / 12% | 10% / 41% |
| Ours, Ghostty's loop on (final loops) | 1 | 8% / 19% | 7% / 20% |
| | 22 | 5% / 42% | 6% / 44% |
| Three other shaders, loop on | 1 | 6% / 32% | 7% / 42% |
| | 22 | 7% / 33% | 6% / 40% |
| Ours and the three others, loop on (earlier shader) | 1 | 6% / 42% | 12% / 45% |
| | 22 | 7% / 51% | 12% / 55% |

The daemon used 0 to 1.6% CPU. "Earlier shader" means before the last speed-up, so those rows are on the high side. A first run of the three others gave 25% and 12% at rest, which shows the spread.

**Typing echo** (`./measure.py echo`), from key to frame at the socket, 150 keys each, last run:

| | 1 pane | 22 panes |
|---|---|---|
| Today, at rest | 0.47 ms | 0.53 ms |
| Tick, at rest | 0.43 ms | 0.63 ms |
| Tick, while animating | 0.53 ms, p95 0.8 ms | 0.66 ms, p95 4.8 ms |

Our first version took 9.8 ms with 22 panes, because a clock tick started the 8 ms wait between frames. Now only changed cells start it. This does not include the time Ghostty takes to show the frame.

**Smoothness** (`./measure.py pace`): a new picture every 8.9 ms at the median, about 110 a second, p95 13 to 14 ms, worst 18 to 51 ms, with tick at 3 and 22 panes. With a 16 ms tick Ghostty still shows pictures that often, but the motion changes only 60 times a second.

**Bytes** (`./measure.py bytes`): a focus move is 8.9 kB against 8.0 kB today. Moving all the time adds 3.4 kB a second. A blocked pane's 6 s of breathing is 20 kB. At rest nothing is sent.

**A slow client** (`./measure.py slow`) that read about 20 kB a second had 112 kB waiting after 8 s, and the fast client beside it was not held back. The daemon stops sending ticks to a client with more than 4 kB unread, so animations skip to the end instead of piling up.

## Limits

**Cannot be done this way**

- Fade out the text of a closed pane or popup, or cross-fade two tabs. The old text is gone. We show a fading outline instead. The daemon could hold the old cells back for 150 ms, but that makes closing slower.
- Show what is under a popup while it grows. The part it will cover stays plain.
- Draw text between cells, or at another size.
- Open a window without taking the focus. Ghostty 1.4 calls "activate" for every new window (read). With `open -g` the focus stayed, but no window was made (measured).

**What happens when**

| Case | Result |
|---|---|
| Font size changed | Works after the next size report (seen at 9, 13 and 17 points). |
| Window padding | Works (seen with 24 x 30). A program with a bar or underline cursor makes us estimate the grid, which can be a row off with large padding (reasoned). |
| Window resized by hand | Nothing slides, it snaps, by design. Not tested by dragging. |
| Light theme | Lines become ink and work (seen). ph's own light text for labels is unreadable there. That is today's ph, not the shader. |
| iTerm2 and others | Today's ph, without glow (reasoned, not opened). Entries 16 to 255 of that window change until ph leaves. |
| ph inside tmux | tmux 3.4 lets none of the numbers through, so you get today's ph (measured). |
| Detach | The palette is reset (measured). After `kill -9` of the client, colours 16 to 255 stay wrong in that window until `printf '\e]104\e\\'` (reasoned). |
| Your own palette for 16 to 255 | Ignored inside ph: programs get xterm's colours. |
| More than 30 panes in a tab, or 20 tabs | The rest get no effects. |
| Window without focus | The ring goes quiet, state lights stay. Tick still animates. |
| Linux | Not tested. |

One thing we could not explain: in our second launch the window's content stayed black while the title worked. It did not happen again in more than 20 later launches. Ghostty's own docs warn that a bad shader can blacken the window, so there must be an easy way to switch ours off.

## Your own shaders, reloading and shipping

- **Chaining works.** Ours ran first and last in the chain with three others, and a cursor smear flies with our ring (seen). Ours reads numbers and not colours, so a bloom cannot confuse it. Put ours first: then the smear is drawn over finished panes.
- **The catch is the loop.** A smear needs `custom-shader-animation` on, so the GPU never rests. Our shader could draw a smear itself from the same numbers, and then the loop could go off. That is worth trying.
- **Reload works live.** Sending SIGUSR2 to Ghostty reloads the config. It picked up an edited shader, a new one and a removed one, with ph still attached (`probes/ship.py`, measured).
- **Shipping needs one line from you, once:** `config-file = ?~/.ph/ghostty.conf`. The `?` means a missing file is fine. After that ph can add, change or remove its shader by itself. No escape sequence can do it (read). Other Ghostty windows run the shader too, but it passes them through untouched.

## What it costs to build

- 411 lines of Rust in one new file, about 180 more elsewhere (a good part is the demo popup and sidebar), and 358 lines of shader. The patch is `ph.patch`. Nothing in `src/` changed on this branch.
- **New state in the daemon:** the previous box of each pane, tab and popup, and when each last changed.
- **New timing:** a tick while something moves. It must never count as a frame, or typing slows down.
- **Decisions to change:** `adrs/client.md` says the client's palette is never touched, and so does `docs/protocol.md`. Both would have to change, and the numbers become a contract between daemon and shader with a version in it.
- **Testing:** workflows can check the numbers sent. The picture itself needs eyes, or a window you agree to.
- Our guess is 2 to 3 days of agent work with workflows, mostly for the edges: attach, two clients, windows of different sizes. This spike sends one scene to all clients.

## Recommendation

1. Adopt the palette numbers and the tick clock. They are the base for everything here, and a build of our own could read the same numbers later.
2. Ship first: ring, tab line, state colours, focus move, split, close, zoom. Then the sidebar and popup when those exist.
3. Rest by default. Let the slow light on working panes be a setting, off.
4. Keep the cells complete without the shader.
5. Try our own cursor smear in the same shader, so the loop can go off.

**Three ideas worth keeping**

1. The palette as a 720 byte message, with every event carrying its own time.
2. Move whole pixels of finished panes instead of scaling them.
3. Leading and trailing edges with different speeds. That one trick makes the ring and the tab feel like a cursor smear.
