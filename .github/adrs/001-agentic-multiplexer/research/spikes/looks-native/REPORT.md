# Looks spike: the ceiling, if we stop being only a program inside a stock terminal

Date: 2026-12-22. Machine: a Mac (M1 Max, built-in 120 Hz display, macOS 27.2, Ghostty 1.4.0). Branch `spike/looks-native`. Other work ran the whole time (load 20 to 75), so read the costs as rough.

Grades: **measured** (a number from a run here), **seen** (I looked at the recording or a still), **read** (source or docs), **reasoned** (my judgement).

## Verdict

1. **The native window is a clear step up in motion.** Every pane is its own layer, so panes, the focus line, tabs, the sidebar and the finder all spring at once, text never smears, and a finder row can fly out and become the focus line. A shader or cells cannot do that.
2. **It is one language and small.** 1,389 lines of Rust, using phactory's own `src/vt.rs` and `src/proto.rs` unchanged. No Swift, no Ghostty fork, no change to the daemon.
3. **Motion costs our process almost nothing.** The system plays the animations. The window used 0.0 to 0.6% of a core at rest and while things moved, and 1.2 ms median from key to drawn letter.
4. **For glow and colour alone it is not worth it.** Rung 1 gives almost the same still picture in stock Ghostty.
5. **Recommendation: do the looks in the terminal first, keep this window as a second client, and decide on it after you have used `./show.sh live` for ten minutes.** It coexists with the terminal client: both talk to the same daemon.

## Run them

From this folder. Each opens its own window on its own test daemon and closes both at the end. Nothing touches `~/.ph`.

| Command | What you see | Recording |
|---|---|---|
| `./show.sh live` | **Yours to use.** `C-a s` and `C-a i` split, `C-a x` closes, `C-a z` zooms, `C-h/j/k/l` move, `C-a c` new tab, Cmd-B sidebar, Cmd-K finder. Try the trackpad and dragging to copy. | none |
| `./show.sh tabs` | Tabs switching, the pill and thin line sliding, a tab that needs you | `media/tabs.mp4`, `media/strip-tabs.jpg` |
| `./show.sh focus` | The focus line travelling with a tail | `media/focus.mp4` |
| `./show.sh panes` | Panes opening and closing, two at once | `media/panes.mp4`, `media/strip-panes.jpg` |
| `./show.sh zoom` | Zoom and unzoom, then a pane moving to its own tab | `media/zoom.mp4`, `media/strip-zoom.jpg` |
| `./show.sh states` | An agent working (a light runs round the edge), blocked (two amber beats, then holds), done (one green sweep) | `media/states.mp4` |
| `./show.sh sidebar` | Sidebar sliding in, a blocked agent climbing the list, the blurred finder, the picked row flying to its pane | `media/sidebar.mp4`, `media/strip-pick.jpg` |
| `./show.sh scroll` | Scrolling by the pixel with a coast (the flick is scripted) | `media/scroll.mp4` |
| `ghostty/show.sh` | Rung 1: ph panes in real Ghostty splits, one shader per split | `media/ghostty-splits.mp4` |

The strips are frames 33 ms apart. I looked at sampled frames from every recording; they show only my own windows and invented text.

## Rung 1: Ghostty as it is, set up and driven by us

**What it is.** Each `ph` pane sits in a real Ghostty split running `ph attach <pane>`. Ghostty draws, selects and scrolls.

**What we gain** (seen, in our own window):

- **Better glow for less work.** Each split is its own surface, so the shader knows the pane's edge without looking for colours. No reserved colours, no colour matching, no false matches.
- **Each split can be signalled alone.** Every surface has its own palette. We sent "focused" and "blocked" to one split with two palette entries and a cursor colour nudge.
- **Ghostty's own selection, find, scrollback, input methods and fonts.** (read)

**What we lose:**

- **No motion between panes.** Splits, zoom and close happen in one frame. Ghostty's Mac app has no animation for splits (read, `macos/Sources/Features/Splits`; seen in the recording). A shader sees one split, so nothing can travel from one to the next.
- **The layout is Ghostty's, not ours.** Our daemon would have to follow it. An earlier spike (`term-native`) found no event stream to follow it with.
- **No sidebar, finder or tab bar of ours** except as another split.
- **Scrolling is not smooth either.** Ghostty adds up trackpad pixels and moves whole rows (read, `src/Surface.zig` 3635 to 3650, still so on main). Upstream requests for pixel scrolling have 148 and 115 votes (discussions 2355 and 3206). So moving to Ghostty's scroll would probably fix our bounce, but it would not make scrolling glide.
- **Driving it is not safe with two Ghosttys open.** See "Something you should know".

**What else Ghostty offers** (read): window blur, opacity, background image, titlebar styles and split dimming are settings for the whole app. A new surface can be given only a font size, folder, command, first input and environment, so a shader or background per pane is not possible. The quick terminal slides in and could hold a finder. No key binding can run a command. No escape code can change the configuration.

**Cost.** About 30 lines of shader and the scripting glue. With the shader always animating, 3 splits cost about 10% of a core and 15 points of GPU (range 2 to 21) (measured).

## Rung 2: a patched Ghostty

Read in the source at v1.4.0, not built. The shader path is the same on main as of 2026-12-21.

**What exists.** The terminal is drawn to a texture, then each custom shader runs over the whole surface in turn (`src/renderer/generic.zig` 1905 to 2045). A shader gets that one image and a fixed block of numbers (`src/renderer/shadertoy.zig` 14 to 42): time, cursor, focus, 256 palette colours. While animating it redraws every 8 ms (`generic.zig` 1109). There is no per-cell data, no memory of the last frame, and three of the four image inputs are commented out.

| Patch | What it unlocks | Where it goes | Size (reasoned) |
|---|---|---|---|
| Numbers from an escape code | Replaces the palette trick: pane rects, states, clocks | New parser beside `src/terminal/osc/parsers/`, handling in `src/termio/stream_handler.zig`, fields in `shadertoy.zig` and `shaders/shadertoy_prefix.glsl`, copied in `generic.zig` 2340 | 150 to 250 lines |
| Animate for N ms, then stop | Motion with no idle cost and no redraw poking | `animationWake`, `generic.zig` 1136 | 30 lines on top of the first |
| The last frame as a second image | Real trails, and closing panes that fade with their content | The unused `iChannel1`, plus one more texture per frame in `generic.zig` 2013 | 80 to 120 lines |
| Reload when a shader file changes | Live editing. Today a reload compares file paths, not contents (`generic.zig` 2217, `config/path.zig` 399) | The same two places | 20 to 40 lines |
| Pixel scrolling | Smooth scroll | One person's public branch does it: about 1,070 added lines in 14 files, now 1,557 commits behind | Large |
| Bytes from our daemon instead of a pty | Ghostty's own renderer inside our window | `src/termio/backend.zig` line 15 allows only `exec`. cmux carries this in its fork | Hundreds of lines |

**Even fully patched, a shader still works on one flat picture.** Two panes cannot move independently with sharp text. That needs layers, which is rung 3.

**Upstream.** Ghostty has accepted small shader inputs before (cursor, focus, palette). But first-time contributors must be vouched for, all AI use must be disclosed, a person must fully understand the change, and its agent guide says agents must never open issues or pull requests. So this would be your own contribution, not a worker's. I opened nothing.

**Judgement.** A private fork means rebuilding with Zig 0.17, signing it, and rebasing for good, to improve something rung 1 and the palette channel already mostly do. Not worth it.

## Rung 3: our own window

**What I built.** `phwin/`, a Mac window in Rust. It follows each pane's stream, parses it with libghostty-vt through our own binding, draws each row with CoreText into a small bitmap, and gives every movement to Core Animation as a spring.

**This is not Ghostty's renderer.** The parser is Ghostty's; the text drawing is ours, about 200 lines. It has no ligatures, no images, no composed emoji, and it cannot run shaders. The glow is rebuilt with layers instead.

**What the terminal cannot match:**

- Panes keep sharp text while they move, because they are clipped and never scaled (seen, `strip-zoom.jpg`).
- Several panes, the focus line, its tail and the tab pill all move on their own clocks (seen).
- Things fade out with their content still there (seen).
- Interrupting an animation starts the next one from where things are on screen. It does not carry the speed over (read in my own code).
- Scrolling stops anywhere, stretches a little at the ends and springs back. Selecting copies on release and never enters a mode. **I tested the drawing with a scripted flick, not with fingers or a real mouse.** Please judge both in `live`.

**What Ghostty's library allows on macOS today** (read):

- `libghostty-vt`: public, documented, what we use. Parser, state, key encoding. No drawing.
- `ghostty.h`: the full one, with renderer and shaders. Its own header says it is internal and not for outside use. It insists on starting the program itself, so a daemon-owned pane needs a relay process per pane or a fork. No official prebuilt exists.
- A third party publishes a patched prebuilt that accepts bytes (Lakr233/libghostty-spm, last release 2026-12-14). An earlier spike built against it and was not allowed to run it. I did not try.
- Ghostty's surface is itself a Core Animation layer, so all the motion here would work around it later. The renderer is a separate choice from the window.

**What others do** (read): cmux is Swift on its own Ghostty fork with about 50 patch sections, and roughly 55,000 lines of terminal embedding. herdr's desktop app is Rust on GPUI (Zed's toolkit) with vendored copies of it, over libghostty-vt. Both keep a daemon underneath, as we do.

## Measurements

All of the native window unless marked.

| What | 1 pane | 22 panes |
|---|---|---|
| Key to letter handed to the screen, median / 90th (200 keys) | 1.20 / 3.01 ms | 2.23 / 5.49 ms |
| Window process CPU at rest | 0.0% | 0.3% |
| Window process CPU, focus moving 4 times a second | not run | 0.6% |
| GPU added by the window at rest | 0 points | 0 points |
| GPU added, focus moving 4 times a second | not run | +8 (range -6 to +10) |
| GPU added, 6 agents working (light running round the edge) | not run | +3 (range -24 to +7), WindowServer +13% of a core |
| GPU added, colours always turning | +9 (4 to 11) | +7 (-12 to 19) |
| Daemon CPU, my window asking for the state 10 times a second | 0.3% | 1.6% |

- **Frame rate:** 109 to 113 frames a second for the final recordings of tabs, panes, focus, zoom and sidebar (median gap 9 ms, 95th 13 to 22 ms), measured while recording and under heavy load, so the real rate is likely closer to 120.
- **Latency** stops when the frame is handed to the system, not when light leaves the display. The engine's own echo to a terminal client is about 1 ms by earlier measurements, which also stop before the terminal draws.
- **A 60 MB print** took 1.3 s with the window attached; it drew the end correctly, used 1.3 s of CPU, and the daemon dropped nothing. The window then held 102 MB of memory. With 22 idle panes it held 64 MB.
- **Bytes:** the window receives each pane's raw output, not composed frames. Animations send nothing at all.
- **Costs are medians of 8 pairs** (off, then on, 3 s each) because the machine was busy. Where the range crosses zero, treat the number as "small", not as exact.

## Limits, exactly

- **It is a Mac app.** No ssh, no iTerm2, no Linux, no tmux in between, no use from your phone. The terminal client must stay the main one for those.
- **Not built:** input methods and dead keys, mouse reporting to programs (so the wheel does nothing in Neovim or full-screen Claude), copy mode, search, links, images, ligatures, composed emoji, light theme, font size changes, display scaling other than 2x, accessibility, settings, reconnecting after the daemon drops it or restarts.
- **Fixed in code:** one font and the 16 colours of one dark theme. It does not read your Ghostty configuration.
- **Resizing the window** goes through the daemon and works by code; I did not record or measure a live drag.
- **Two emulators can disagree for a moment.** The stream does not say when a pane was resized, so output on either side of a resize can wrap wrongly until the program redraws.
- **A slow window:** the daemon drops a pane stream that is 8 MB behind. Mine would then show a frozen pane. I did not force this.

## What it would cost for real

Reasoned, not measured.

- **Daemon: about 60 to 100 lines.** An event when layout, focus or a state changes (I ask 10 times a second instead), and a resize mark inside the pane stream. No timing or animation state in the daemon: it stays in the window.
- **Window: 1,389 lines now, 4,000 to 6,000 to live in.** Most of the rest is text input, mouse reporting, a proper text renderer, search and reconnecting. Earlier spikes counted hundreds of cmux and Ghostty issues in exactly these areas. That is steady upkeep for one person.
- **Signing.** A local build runs because it carries no quarantine mark. Daily use needs a Developer ID and notarisation (read in the earlier `native-client` spike).
- **Testing.** Workflows can check what the window is told, not how it looks. It needs a logged-in screen to run at all.

## Recommendation

- **Adopt now, in the terminal:** the motion language, not the window. Springs of about 0.22 s with a small overshoot; a focus line that travels and leaves a short tail; blocked beats twice and then holds; done sweeps once; everything rests afterwards. The two in-terminal spikes can say how much of it they can carry.
- **Keep the window as a second client**, on this branch, and do not merge it. If you use `live` and miss it afterwards, that is the reason to build it. If the difference is only "nice", the in-terminal version is enough.
- **Do not build on real Ghostty splits**, and **do not fork Ghostty.** The first gives up all motion, the sidebar and the finder. The second buys little for a permanent cost.
- **For the scroll you called jolty:** fix it in our own code first. Stock Ghostty would not give you a smooth glide.
- **Worth doing whichever way you go:** the "something changed" event from the daemon. Any second client needs it.

**Is the gap small?** For stills, yes. For motion, no. This is the only way to get everything moving together with sharp text at the display's full rate. Whether that is worth a second program to look after is your call, and ten minutes with `live` should answer it.

## Something you should know

- **`osascript` by process id reached another Ghostty** than the one it named, so that script was dropped. Keys posted to the process itself are used instead.
- **The showpieces start `zsh -f`,** since the rc of a full shell can attach to tmux.
- **The window shows itself in front of others.** The scripted runs never take the keyboard. `live` does.
