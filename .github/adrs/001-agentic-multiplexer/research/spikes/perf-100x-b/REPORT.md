# How much faster can ph's drawing get? Spike perf-100x-b

Date: 2026-12-24, 10:00 to 10:50. Machine: an M1 Max in use, built-in display, Ghostty 1.4.0. Branch `spike/perf-100x-b`, nothing merged. Model: Claude Fable 5.2 (`claude-fable-5-2`).

Grades: **measured** (a number from a run here), **read** (Ghostty's source), **reasoned** (my judgement). Nothing was judged by eye in a live window: my windows stay behind yours. The clips are drawn off screen.

## 1. Verdict

1. **A picture: at most 2.9 times cheaper, and I got 1.36.** In the same window, 27 pictures a second cost 12.8% of the GPU with today's shader, 4.4% with an empty shader and 4.0% with no shader at all. Stock Ghostty draws the whole window for every picture and offers nothing to shade less of it (read). A gate at the top of the shader brought 12.8% to 9.4% with the same pictures.
2. **Pictures at rest: 9 times fewer with the same step from one to the next, and 28 times fewer at one a second.** Rest went from 12.8% to 1.0% of the GPU (3 pictures a second, colours taking 90 s for a turn instead of 9) and to 0.4% at 1 a second.
3. **"100 times" exists in one place only: rest with nothing moving.** `colours=off` already gives 0.2% against 13.8% (69 times), and a window that sends nothing costs 0.0%. It does not exist for a picture, a switch or a working agent.
4. **The states you are in most can be 3 to 6 times cheaper**, with slower lights: one agent at work 23% to 4.7%, a blocked agent's 6 seconds 43.5% to 7.6%, typing 26% to 7.4%. Ghostty's CPU falls with them: 10% to 1.2% of a core at rest, 20% to 6% with an agent at work.
5. **A switch stays about where it is.** It is 30 pictures in 266 ms at 25 to 30% of the GPU, with a floor of 11%. The gate gives 1.2 times. I would not draw fewer pictures there: that is the part you feel.

The one sentence: GPU share is pictures a second times the cost of a picture; the cost has a floor 2.9 times under today, so everything else must come from sending fewer pictures, and today ph sends its slow lights at the pace of its fast ones.

## 2. The ideas, ranked

All shares are of the GPU for our own Ghostty process, in a window of 2704 by 1698 pixels, 10 panes and the sidebar, not in front, `custom-shader-animation = false`. "Today" is 12.8% at rest and 23.1% with one agent at work unless a row names its own neighbour.

| # | Idea | Measured | Cost in look | Cost in code | Risk | Do |
|---|---|---|---|---|---|---|
| 1 | Only short moves get the fastest pace. Today a blocked agent's breath (6 s) and a finished one's ring (1.6 s) are sent 112 times a second. | Blocked: 675 pictures in 6 s, 43.5% GPU and 39% of a core in Ghostty. With the knob: 17.5% and 20%. | None expected: the breath runs at 60 a second. | 3 lines in `Fx::start`. | Low. | Now |
| 2 | Slow colours at rest: a turn in 90 s at 3 pictures a second, instead of 9 s at 30. | Rest 11.4% to 1.1%; at 1 a second (a turn in 270 s) 0.4%. The step between two pictures stays 5 of 255. | The colours drift 10 times slower. At today's speed, 10 a second saves 3 times (3.9%) with a step of 13 of 255, which may shimmer. | About 25 lines: two constants, or slow only after some seconds without a key. 2 workflows. | Low. It is a taste call. | Now, after you choose |
| 3 | A calmer working light: 15 to 20 pictures a second. | One agent: 22.6% to 12.9% at 30 a second and 8.0% at 15. | At 15 with today's lap (5.2 s) the head jumps 37 pixels: `clips/work-15.gif`. With a lap of 15.6 s at 20 a second the step is today's: `clips/work-20-slow-lap.gif`. | 2 numbers in the shader, 1 in `fx.rs`. | Low. | Now, after you look at the clips |
| 4 | A gate at the top of the shader: the daemon says in 14 numbers which columns and rows of cells hold only text, and such a pixel leaves at once. | Rest 12.8% to 9.4%, working 23.1% to 16.8%, typing 26.7% to 19.1%, a tab switch 25.4% to 21.2%. Off screen the same pictures in all 6 scenes. | None. | 15 lines of shader, 50 in `fx.rs`, a new layout version. It takes the entries of panes 13 to 19. | Low: all the gate can do is show plain text. | Later |
| 5 | 1 to 4 together (`calm` in `win/run3.txt`). | Rest 1.0%, working 4.7 to 5.0%, blocked 7.6%, typing 7.4 to 8.9%. | As 2 and 3. Here the sparks and the breath also ran at 15 a second, which I did not look at. | | | |
| 6 | Sparks while typing. | 8 keys a second: 62 pictures a second, 24.9 to 26.8%. `cursor=plain`: 15.7%, of which 12.8% is rest. Sparks at 30 a second: 19.1%. | Plain has no smear and no sparks. | A constant. | None. | Your call |
| 7 | The cells of ours in a key colour, so that a pixel knows by one read whether it is text. Exact for any number of panes, no numbers. | Off screen 2.3 ms to 1.6, the same as the gate of 4. Not tried in a window. | A ground of (0,4,0) under border cells if the shader is ever off. | `draw.rs` and the shader, about 150 lines. | Another shader before ours can move the key. | Not before 4 |
| 8 | Make the 12% of pixels that draw lines cheaper. Off screen, in one run, the first file took 1.72 ms with a gate and 0.97 when every pixel left at the gate: the lines are what is left. | Not tried. This is the way from 1.36 times to the 2.9 of the floor. | None. | A rewrite of how a pixel finds its pane: days. | Medium. | Later, if 1 to 4 are not enough |
| 9 | Ask for a picture by writing one cell, not a number. A number makes Ghostty build every row again (read: any palette change marks the whole screen). | 30 a second: Ghostty's CPU 12.2% to 6.1%, GPU 14.6% to 11.5%. | None. | The shader would need its own clock, from `iTime` and the cursor's last move. Fragile. | High. | No |
| 10 | No shader: cells and kitty pictures. | A picture costs the same without a shader as with an empty one (4.0% and 4.5%). The look in cells costs 0.0% at rest and 0.8% with an agent at work only because it moves nothing. | The look of today's shader. | | | No, not for speed |
| 11 | Your background picture off. | 13.8% to 12.3%. | Yours. | None. | | No |
| 12 | Our own window (looks-native), or our own renderer on libghostty. | Not measured here. Only this gets under Ghostty's floor: it can keep the text as one layer and draw only what changed (reasoned). | Parked by you on 2026-12-22. | A terminal of our own. | High. | No |

What Ghostty offers, read in `src/renderer/generic.zig` of 1.4.0: the cells are drawn into a texture, then every custom shader runs as one triangle over the whole window (lines 2012 to 2040). There is no scissor, no smaller target and no skipping of the pass. A picture is drawn only when cells or the palette changed, or when `custom-shader-animation` asks for one every 8 ms (1136 to 1175, 1794 to 1802). A shader has one texture, the picture, so nothing can be computed once and kept.

What ph sends, counted by a client with no window (`scenes.py`, `bursts.py`): at rest on mains 29 frames and 1.1 KB a second, every one a picture; with one agent at work 58 and 2.2 KB; with `colours=off` 0 at rest and 8 at work; in a window without the focus 0. A change of pane, a tab switch, a popup, a pane opening or closing: 24 to 31 frames in 213 to 273 ms. One key: 26 frames in 452 ms. An agent that finishes: 182 frames in 1.6 s. One that asks: 675 in 6 s.

How it looks: the gate draws the same pictures as today, 0 pixels apart at rest, at work, under a popup and in a pane change, and 1 to 3 pixels by 1 of 255 in the two other scenes, so there is nothing to put side by side. The paces change motion and not a still picture, so they are clips: `clips/work-60-today.gif` (played at 50 a second, the most a GIF can), `work-30.gif`, `work-15.gif`, `work-20-slow-lap.gif`.

## 3. The three I would build first

1. **Paces that fit what moves** (ideas 1 to 3). About 60 lines and 3 workflows, half a day. First `fine` for short moves only: no change of look, and it takes the worst burst from 43.5% to 17.5%. Then the two you choose from: how slow the colours may turn at rest, and which working light. This is 5 to 13 times in the states that last.
2. **The gate** (idea 4). A day with the layout version, `make shader-check` and the docs. 27% off every picture at rest and at work. The scratch is `shaders/mask.glsl` and `quiet` in `src/fx.rs` of this branch.
3. **Cheaper line pixels** (idea 8), only if you still want more per picture. Start with a spike of a day: it is the only way to the other 2 times, and I did not try it.

## 4. What did not work

- **A gate that tests every pane's box** with numbers the compiler knows: 2.30 to 2.02 ms off screen. Twenty tests for every pixel cost what they save.
- **The fast way that exists, for all 20 panes instead of 4**: 2.0 to 1.65 ms. Code after it still slows it, as the last worker found.
- **The gate in floats only**: no gain I could see in the noise. And `exp2` is not exact on this GPU: `exp2(-1.0)` times an even number gave a fraction, so a bit test built on it read wrong bits. Round it.
- **Fewer pixels by Ghostty's own means**: there are none (above).
- **The costly part once, in a texture**: a shader gets one texture and keeps nothing between pictures.
- I did not try one shader file instead of two with the gate first. In a window a second empty pass costs 0.2 to 1.1 points, so little is there.

## 5. What I could not measure

- **A window in front.** Mine never had the focus. A small pty tells ph that it has, so ph animates as if.
- **Energy**, and the worst gap between two pictures during a switch.
- **GPU time is not a steady unit.** The same build at rest gave 7.8%, 11.4%, 12.4 to 14.1% and 13.8% in four runs, and a picture costs fewer milliseconds the more of them there are (1.5 ms at 27 a second, 0.9 at 120, no shader). So compare neighbours: run 3 takes today, the gate and the empty shader in turns, three times, and each agrees with itself within about 10%. In milliseconds a picture of today's shader is 4.6 to 5.0 at rest and 2.2 in a switch by this counter, not the 2.0 of the brief, which is the shader alone off screen.
- **Pictures drawn** only where `counter.glsl` ran: 29 a second at rest, 58 at work, 72 to 81 in switches, 62 typing, 105 for a blocked agent. Elsewhere I counted what ph sent.
- **The shared GPU**: the "others" column is the other windows of Ghostty, 1 to 28% during my runs. I opened no second window of my own.
- **The look of slow paces in a live window.** The four clips are drawn off screen. Sparks and the breath at 15 a second have no clip.

Checks on the scratch daemon, which draws as today while no knob is set: `make test` 186 passed, 0 failed; `make lint` clean. `make bench`, `make shader-check` and the battery were not run.

## 6. Windows and processes

4 Ghostty windows over the whole task, one at a time, each opened with `open -g -n` behind the others, closed by its pid: one smoke test (25 s), then runs 1 to 3 (about 6, 5 and 5 minutes, between 10:16 and 10:43). No AppleScript, no Apple events, no keys sent to a window. `window-save-state = never` in my config, as `ph --dev` has.

Started and stopped, all by pid: 4 Ghostty (22569, 23574, 73397, 14427), 4 daemons on `~/.ph-pfb-win.sock` (22355, 23355, 72902, 13870) and one that never got a window (21624), 5 watchers, and the daemons of `scenes.py`, `bursts.py` (`~/.ph-pfb-sc-*`, `~/.ph-pfb-bu-*`), each stopped by its script. One shell of mine hung on a typing mistake and I killed it (98358). No socket of mine is left.

## Run it again

From the root of this worktree, with the packages of `make shader-check`:

```sh
PY=/path/to/venv/bin/python; S=.github/adrs/001-agentic-multiplexer/research/spikes/perf-100x-b
make build tools
$PY $S/scenes.py tmp/scenes          # the scenes, and what the daemon sends in each state
$PY $S/bursts.py                     # frames after each event
$PY $S/mkmask.py                     # the scratch shaders with a gate
$PY $S/bench.py tmp/scenes today=shader/phactory.glsl,shader/phactory.glsl:2 mask=$S/shaders/mask.glsl,$S/shaders/mask.glsl:2
$PY $S/clips.py tmp/scenes tmp/clips # the clips
swiftc -O -o tmp/winid $S/win/winid.swift && $PY $S/win/measure.py PLAN 6    # opens a window behind yours
```

Results as they came: `win/run1.txt`, `win/run2.txt`, `win/run3.txt`. The plans are the first words of their rows.
