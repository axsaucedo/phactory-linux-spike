# How much faster can ph's drawing get

Written by claude-opus-5-6 on 2026-12-24. Branch `spike/perf-100x-a`. Nothing here is merged. Measured on an M1 Max in use, in Ghostty 1.4.0 test windows (2704 by 1698 pixels, sidebar on, 10 panes, a background picture).

## 1. Verdict

1. **At rest with two agents at work: GPU share from 20% to 3.8%, Ghostty's CPU from 19.5% to 3.5% of a core.** That is about 5 times less of each, with ph, its client and Ghostty all real. With nobody at work it is 9.5% to 3.9%, and 11% to 3.3%.
2. **Pictures at rest go from 55 a second to 10.** That is where nearly all of it comes from. The look stays close, but the working light is softer and half as fast, and the strings move at a quarter of their speed.
3. **One picture can get at most about 2.1 times cheaper.** Ghostty's own drawing, with no shader at all, is already half of today's picture. The leaner shader I tried gets 1.35 times, with the same pixels.
4. **A tab switch or pane change costs about 1.2 times less GPU with the leaner shader alone.** It did not get smoother in my window, which already kept up.
5. **"100 times" exists in one place only: when ph stops drawing.** At 1 picture a second I measured 0.23% GPU, about 60 times less than today. One every 2 seconds would be about 100 times, and none is none. No faster shader gets there.

## 2. Ideas, ranked

| | Idea | Measured gain | Look | Code | Risk | Advice |
|---|---|---|---|---|---|---|
| 1 | **Calm rest.** 10 pictures a second at rest. The daemon sends 3 bytes that change nothing, and the shader takes slow motion from Ghostty's own clock | GPU 20% to 3.8%, CPU 19.5% to 3.5% (together with idea 2) | Softer, longer, slower working light; slower strings | About 30 lines in `fx.rs`, 10 in the shader | Medium, see section 3 | Do now, after you have seen it |
| 2 | **Leaner shader.** Plain text is recognised with numbers worked out once a picture | Shader's own part 1.4 to 2.7 times cheaper, table below | None: 180 pictures, no pixel off by more than 1 of 255 | About 130 changed lines in the shader | Low | Do now |
| 3 | **A question stops costing 104 pictures a second.** When an agent asks, ph ticks every 8 ms for 6 s, though only the first 0.7 s need it | 104 to 33 pictures a second over 7 s | Not visible, I expect: the breath steps by about 4% | 1 line | Low | Do now, even if nothing else |
| 4 | **Typing at 30 pictures a second** instead of 60, for the sparks | 61 to 32 pictures a second; CPU 19.5% to 7.5% (with 1 and 2) | Sparks move in larger steps | 1 line | Low | Do with 1, if you like the sparks |
| 5 | **Rest while you are away.** After a minute without a key, one picture every 2 s or none | 2 a second: 0.59% GPU. 1 a second: 0.23%. None: 0 to 0.2% | The light stands still when you only watch | About 10 lines | Low | Do later; your choice |
| 6 | **No background picture** | Ghostty's own part of a picture about a third cheaper (6.6% to 4.7%, 8.6% to 5.6%) | The wallpaper is gone | None, a setting of Ghostty | None | Your choice; I would keep it |
| 7 | **Look in cells and small pictures, no shader at rest** | At most what the lean shader still costs: 12.7% to 8.2% at 60 a second, so under 1 point at 10 a second | Loses the glow and smooth curves | Hundreds of lines (my estimate) | High | Do not |
| 8 | **Clock in a cell's colour** instead of the palette | CPU 8.9% against 17.7%. The 3 bytes of idea 1 cost 8.4% | None | About 40 lines (my estimate) | Medium | Only if idea 1's bytes stop working |
| 9 | **Own window, or ph as its own renderer** | Not measured here. `looks-native` found about 0 to 0.6% CPU for its own process | Better motion | 4,000 to 6,000 lines by that spike's estimate | High | Do not for speed |

### The shader's own time

Off screen, GPU at full clock, each picture its own pass, 60 turns. Times are the smallest seen, less 0.09 to 0.10 ms for the bare copy under it.

| | Today | Lean | |
|---|---|---|---|
| At rest | 0.89 ms | 0.56 ms | 1.6 times |
| Tab switch | 1.20 ms | 0.84 ms | 1.4 times |
| Pane change | 1.18 ms | 0.83 ms | 1.4 times |
| Popup or zoomed pane | 1.92 ms | 0.71 ms | 2.7 times |
| An empty shader | 0.05 ms | | the floor for one file |

In the window, at 60 pictures a second: today 17.2% of the GPU, lean 12.7%, no shader 8.2%. That is 2.9, 2.1 and 1.4 ms a picture. These are longer because the GPU runs at a low clock when it has little to do. The 1.1 ms of an empty shader in the brief is therefore almost all Ghostty's own drawing.

### In the window, today against calm

| | Pictures a second sent | GPU | Ghostty's CPU |
|---|---|---|---|
| Two agents at work, all real | 55 to 10 | 20.3% to 3.8% | 19.5% to 3.5% |
| Nobody at work, all real | 28 to 10 | 9.5% to 3.9% | 11.0% to 3.3% |
| An agent asks (first 6.5 s), replayed | 104 to 29 | 22.7% to 5.8% | 28.3% to 4.6% |
| Typing 10 keys a second, replayed | 61 to 32 | 14.3% to about 7% (one run) | 19.5% to 7.6% |
| A tab switch every 0.5 s, replayed | 88 to 63 | 19.4% to 11.4% | 17.4% to 9.6% |
| A pane change every 0.5 s, replayed | 87 to 63 | 21.7% to 12.6% | 22.2% to 11.5% |

"All real" is the mean of 2 runs of each build, one build after the other. "Replayed" is ph's recorded output played into the window, in turns, 2 runs each. In the last two rows the switches themselves are not drawn at a lower rate; the saving is the rest between them and the leaner shader.

The whole machine's GPU power went from about 1.5 W to 0.37 W with agents at work, and from 1.2 W to 0.36 W without. Everything else on the machine is in that number, and it was 0.6 to 1.3 W a few minutes later with no window of mine open. So read it as a direction, not a figure.

### What a person would notice

`today-and-calm.jpg` has both, today above. The largest change of a pixel from one picture to the next, of 255 (the 99th percentile of those that change):

| | Today, every 18 ms | Calm, every 100 ms | Today's motion shown every 100 ms |
|---|---|---|---|
| Lines and working light | 69 | 16 | 91 |
| Tab bar with the strings | 19 | 21 | 78 |

So calm does not step harder than today does, because it moves slower and the light has no hard head. Today's motion at 10 a second would step visibly. The rule behind it: the pictures you need go with how fast things move. I judged this from numbers and stills, not from watching it move. **Whether 10 a second looks smooth is for you to say.**

## 3. The three I would build first

1. **The one-line fix for questions** (idea 3). Half an hour with its workflow.
2. **The leaner shader** (idea 2). `lean.glsl` is the file. It passes all 166 checks of `make shader-check`, as today's does, and `same.py` compares it with today's.
3. **Calm rest** (idea 1), with typing at 30. `calm.patch` holds ideas 1 to 4 together and builds. Left to do: the numbers' version and `docs/protocol.md` section 10 (entries 18 and 21 mean something else), `make shader-check` (its test for the working light turns the daemon's clock, which that light no longer uses), workflows that count ticks, and a word in `ph look` if you want to choose the rate.

What could break in calm rest:

- **It relies on Ghostty drawing a picture for any output, even output that changes nothing.** 1.4.0 does (`rebuildCells` always marks the picture as new). If a later version stops, the lights freeze at rest. Changing one cell's colour would bring them back for about the same CPU (idea 8).
- **Ghostty's clock for shaders is a 32-bit float.** After about 12 days in one window its steps are longer than 0.1 s, and the slow lights would start to jerk. A new window starts it again. I read and reasoned this; I did not wait for it.
- **The strings no longer speed up while agents work.** They still swing a little wider.
- `make test`, `make battery` and `make bench` were not run on the calm build.

## 4. What did not work

- **One shader file instead of two.** 0.95 ms against 0.65 for two files. More code in one file makes every costly pixel dearer.
- **Finding the pane by fixed numbers all the way through.** Slower, 0.69 against 0.59 ms in the same run.
- **Drawing only a part of the window.** Ghostty clears and redraws everything for each picture: no scissor, no smaller pass, no last picture to start from (read in `generic.zig` and `RenderPass.zig`). Extra shader files run over the full window too.
- **Animated kitty pictures as a clock.** Read, not tried: each step is a full picture too, so it saves nothing over the 3 bytes.
- **My first calm shader had a fault.** A comment swallowed a line, and the light round the lines filled whole cells. I saw it in a capture, fixed it and ran the "all real" rows again. The replayed calm rows and the calm rows at 1 to 30 a second in `cost.jsonl` are from before the fix. Off screen the fixed shader costs the same as the lean one, so I expect them to hold, but I did not repeat them.

## 5. What I could not measure

- **A window that truly has the focus.** A small program told ph it had, and dropped the real reports.
- **ph's own energy.** Only the whole GPU's power can be read without root, and other work moved it by more than ours.
- **The worst gap in a switch.** I counted pictures: 73 to 77 a second of 87 sent, with either shader.
- **A clean "shared GPU" case.** Other Ghostty windows were open during the runs and I did not control them. In one busy stretch every number was 2 to 3 times higher, but the ratios were close: 33.5% to 5.9% GPU at work.
- **The overlay idea** (lines in a clear window over Ghostty's). I wrote it and did not run it, because it would have drawn over other windows. It is not in the branch.

## 6. Windows and processes

I opened 11 Ghostty windows, one at a time, all in the background, between 10:07 and 10:53. Two of them drew nothing because of a mistake in my script.

No window of mine was in front when it opened.

All windows and test daemons I started are closed, and no socket of mine is left.

## Files

- `lean.glsl`, `calm.patch`: the two results. `lean.py` made the first from today's shader.
- `bench.swift`, `msl.sh`, `scenes.py`: time a picture as Ghostty draws it. `same.py`: whether two shaders draw the same.
- `win.py`, `play.py`, `record.py`, `count.py`, `live.py`, `focus.py`, `power.swift`, `winid.swift`: the test window and its costs. `cost.jsonl`: every row measured in a window.
