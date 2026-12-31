# Looks spike: everything the daemon can draw itself, with no shader

Date: 2026-12-22. Machine: Apple M1 Max, macOS 27.2.1, Ghostty 1.4.0 stable, 110 x 32 cells at font size 13. Branch `spike/looks-cells`. Nothing here is merged into `src/`.

Each claim is marked **measured** (a number we took), **seen** (looked at in a recording or a still), **read** (in source or documentation) or **reasoned**.

## Verdict

1. **We do not need a shader for the look you asked for.** The kitty graphics protocol in stock Ghostty gives us a glowing, colour-drifting line, glass tabs, a dimmed backdrop and soft bursts of light, while all text at rest stays real terminal text.
2. **Whole panes can move as pictures, by the pixel, several at once.** The earlier spike thought that needed our own build of Ghostty. We draw a pane's text to a picture with the same font, fly it, and swap it for real cells when it lands.
3. **Glow that stands still is free: 0% GPU and about 0% CPU.** Only motion costs: about 15% of one CPU core for Ghostty and 3% for us while something moves at 120 frames a second.
4. **Typing does not get slower.** In the real daemon, with the pictures moving all the time, the echo stays at about 1 ms, the same as without them.
5. **Cells alone are a good fallback, not the goal.** Colour fades and sideways slides look fine. Anything moving up or down steps by a whole row and looks cheap.

## See it

Run these from a terminal in the worktree's `.github/adrs/001-agentic-multiplexer/research/spikes/looks-cells/` folder. Each opens its own Ghostty window, with its own config, in front. The first run builds the program.

| Command | What you see | Clip in `media/` |
|---|---|---|
| `./show.sh` | **Start here.** You drive it: the keys are on the last row (`o` is the overview, `j` and `k` scroll, `a` changes the agent's state, `v` lets the colour drift all the time) | |
| `./show.sh tabs` | Tab bar at rest, tabs switching, a tab that needs you, a tab that is done | `px-tabs.mp4` |
| `./show.sh focus` | The line travels between panes. Its front edge goes fast and its back edge follows, like a cursor smear | `px-focus.mp4` |
| `./show.sh panes` | Panes open and close | `px-panes.mp4` |
| `./show.sh move` | Panes swap places and zoom | `px-move.mp4` |
| `./show.sh agent` | Working (a light runs round the pane), blocked (two amber bursts, then an amber line), done, error | `px-agent.mp4` |
| `./show.sh side` | Sidebar slides in, finder scales in over a dimmed screen | `px-side.mp4` |
| `./show.sh over` | All tabs shrink to live thumbnails and you pick one | `px-over.mp4` |
| `./show.sh scroll` | Scrollback moving by the pixel, not by the row | `px-scroll.mp4` |
| `./show-ph.sh` | **The real `ph`**, patched, with your keys. Only the line and the active tab are pictures here. It has its own daemon and never touches `~/.ph`. `C-a d` leaves | |

Add `cells` to see the same scene without pictures, for example `./show.sh panes cells` (clips `cells-*.mp4`). `./show.sh all` plays everything.

`fx/` is a stand-in with invented content, not `ph`. The clips are recorded at 60 frames a second; the window itself runs faster.

## How it works

- **Paint once, then only move.** At start we send sprite sheets: strips of glow in 8 strengths, corners, tab shapes. After that a frame says "show this part of that picture here". One such message is about 60 to 90 bytes and uploads nothing. **measured**: Ghostty took 400,000 of them a second.
- **The colour drift is a window sliding along a long gradient strip.** No pixels are sent for it.
- **Exact sizes.** The protocol scales pictures only to whole cells. We give each picture a transparent margin and take in as much of it as fills the last cell, so any size works. That makes the zoom and the thumbnails smooth. **seen**
- **Layers.** Light goes under cell backgrounds, so a popup or a program's own colours cover it. Moving panes go over the text. **seen**
- **Two clocks.** Pictures have their own 8 ms clock in the daemon. A frame of text never waits for a frame of pictures.

## Measurements

### Typing echo, real daemon and client

`echo.py`: a key goes in at the client's terminal, we time its letter coming out. 200 keys a row, 2 rounds, machine under very heavy load from other work (load average 100 to 300). It does not include the time Ghostty needs to show it. **measured**, `echo-results.jsonl`.

| | 1 pane, median | 1 pane, 95% under | 22 panes, median | 22 panes, 95% under |
|---|---|---|---|---|
| No pictures | 1.07 to 1.28 ms | 1.6 to 2.4 ms | 1.30 to 1.49 ms | 2.6 to 2.9 ms |
| Pictures at rest | 1.00 to 1.16 ms | 1.5 to 2.0 ms | 1.21 to 1.62 ms | 2.7 to 3.0 ms |
| Pictures moving all the time | 1.04 to 1.05 ms | 2.2 to 2.4 ms | 1.06 to 1.43 ms | 2.3 to 2.7 ms |

The differences are noise. Daemon and client use under 1% CPU each while the line moves without a pause.

### Cost

One window, reused for all runs, not focused, 6 to 8 s each. CPU is a share of one core. GPU is the time of our own Ghostty process only. **measured**, `cost-results.jsonl`, round 2.

| | Ghostty CPU | Ghostty GPU | Our program |
|---|---|---|---|
| No pictures, at rest | 0.7% | 0% | 0% |
| **Glow at rest, 3 panes or 22** | **0.0%** | **0.0%** | **0%** |
| Colour drifting, 120 a second | 15.5% | 22% | 2.7% |
| Colour drifting, 60 a second | 13.4% | 5.6% | 1.5% |
| Colour drifting, 20 a second | 5.7% | 2.3% | 0.5% |
| A light round 8 of 22 panes, 120 a second | 22.5% | 10.5% | 3.6% |
| A change every 0.25 s without rest, 3 panes | 19.1% | 8.9% | 3.4% |
| The same, 22 panes | 19.4% | 7.8% | 3.5% |
| Cells only, colour drifting | 17.9% | 7.6% | 3.2% |
| Cells only, a change every 0.25 s | 20.5% | 7.7% | 3.6% |
| **A picture loop the terminal runs itself, even at 5 steps a second** | **15%** | **26%** | **0%** |

- GPU shares move a lot between runs (6% and 29% for the same drift), because the chip changes its speed. Trust "zero or not zero" and the CPU column.
- **Do not use the terminal's own picture loops.** They cost us no bytes, but Ghostty 1.4 worked as hard for 5 steps a second as for 30. We did not chase why. The showpieces still use them for the spinner and the amber breathing, so the showpieces cost 15% at rest. A real build must not.
- Memory: the sheets are 50 MB of pixels. Ghostty used about 60 to 100 MB more with them.
- A covered window draws nothing and costs nothing. **measured** by accident in round 1.
- For comparison, the earlier spike's shader took about 38% GPU with its loop always on. That was a machine-wide number, so compare loosely.

### Frames and bytes

- **On the glass: 88 to 114 different frames a second** when we send 120, while the machine was at load 100 to 200. At 60 we got 59.5, at 20 we got 21. **measured** by comparing pixels between captured frames.
- We send a frame every 8.36 ms at the median, and 99% within 8.5 to 12 ms.
- Moving the line and tab all the time is about 80 KB/s. The same drift in cells is about 5 times more, because every border cell is repainted.
- A pane that moves is drawn to a picture first: 1.4 to 7.5 ms at the median, 33 ms at worst, and 100 to 400 KB each. This is the only heavy moment, and it falls on the first frame.
- Attaching sends 9.4 MB once. Better compression makes it about 6 MB.

### A slow client

The daemon skips picture frames while the client has anything unread. After 3 s with nobody reading, only 13 to 15 KB were waiting. **measured**. We did not test over ssh. **reasoned**: 9.4 MB is 7 to 8 s on a 10 Mbit line, so over ssh we should send fewer sheets or use cells.

## Limits

| Case | What happens |
|---|---|
| Window resize, font size change | Works. Font size needs new sheets, about 0.3 s. **seen** (`media/limits.jpg`) |
| Light theme | Works with sheets painted for it. The glow is softer. **seen** |
| Other shaders in the chain | Works together. A bloom shader runs over our pictures too. **seen** (`media/with-owner-shaders.jpg`); cost together not measured |
| Your background picture | A flying pane is opaque, so your wallpaper would vanish behind it for about 0.25 s. **reasoned** |
| Inside tmux 3.4 | No pictures at all, and our commands leaked into tmux's title. We must ask the terminal first (it answers in 0.2 ms) and use cells. The query is tested in `probe.py`, not built into the showpiece. **seen** |
| iTerm2 | Its source has the protocol with cropping, offsets and layers, but its picture loops are empty stubs. **read**. We did not run it, because it would have used your settings. Speed there is unknown |
| Font | To fly a pane we must know the font. The showpiece has "MesloLGS NF" 13 built in. With the wrong font the text would jump when it lands |
| Programs that show pictures in a pane | `ph` does not pass them on today. If it ever does, their numbers must not clash with ours. **reasoned** |
| Real blur behind a popup | Not possible. We can dim, not blur. A shader can |
| Fading a picture | Only by sending several strengths. A popup can grow and shrink but not fade |
| A bright border crossing its neighbour's label | An amber line round an unfocused pane runs through that pane's label. The focused pane has a chip that hides it; others need one too. **seen** |

Two things that cost us time and will again: placement number 0 means "a new one each time", so ours start at 1; and Ghostty converts cell colours to Display P3 but not picture colours, so we convert them ourselves. **measured**

## Cost to build

- The line and the tab in the real daemon: about 150 lines of our own (`ph-fx.patch`) plus the sheets and the protocol (`fx/src/tex.rs` and `gfx.rs`, 420 lines), one new crate (`flate2`). This runs today.
- Flying panes, pixel scrolling, overview, popups: about 120 lines to draw text with the system's font (`text.rs`, macOS only, 3 crates), and the daemon must keep the old layout for a moment to know where things came from. **reasoned**: 400 to 600 lines more, and it touches `Core::render` and `relayout`.
- Frame timing: `select` woke us 2 ms late on macOS, so 120 frames became 96. A critical timer fixed it in the showpiece. The patched daemon still uses its normal wait.
- Testing without a window: `headless.py` draws what a program would show. It found that the first patched `ph` sent no pictures at all, which the byte counts had hidden.

## What we recommend

1. **Adopt the line and the tab as pictures now**, still at rest, moving for about a quarter second on focus and tab changes, brighter for a second after. This is most of the look for the least code, and it costs nothing at rest.
2. **Then pixel scrolling.** You called scrolling jittery, and this is the biggest change to how the tool feels.
3. **Then panes that fly** when they open, close, swap and zoom, and the overview.
4. Keep the cell version for terminals without pictures and for ssh.
5. No drift and no loops at rest by default. If you want the colour to drift all the time, do it at 20 frames a second (about 6% CPU).
6. A shader stays worth having for two things only: blur, and light that falls on text. Compare with the shader spike before deciding.

**Your call:** should the colour drift all the time at about 6% CPU, or only when something changes? We suggest only on change.

## Opening windows without disturbing you

Started on its binary, Ghostty 1.4 forces itself to the front (**read** in `AppDelegate.swift`). With `open -g` it makes no window. But `open -g -n -a Ghostty <a folder> --args --config-file=...`, with the command in the config file, opens a window at once and leaves you where you were. **measured**: a watcher that ran from before the launch to after the close saw your app in front the whole time. `open.sh` does this now. It opens on the desktop you are on; we did not find a way to choose another one without changing your settings. You could do that by hand: give a copy of Ghostty its own name and use "Assign to Desktop" in the Dock.

## Files

- `show.sh`, `show-ph.sh`: the showpieces. `rec.sh`: record one. `cost-all.sh`: the cost table again, also with other shaders if their files are named.
- `fx/`: the program (1,300 lines of scene, 420 of pictures, 120 of text). `ph-fx.patch`, `ph-build.sh`: the patched `ph`.
- `probe.py`, `echo.py`, `cost.py`, `headless.py`: the tests. `*-results.jsonl`: raw numbers. Runs whose window was covered are left out.
