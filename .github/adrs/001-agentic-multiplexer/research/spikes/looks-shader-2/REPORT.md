# Looks, round 2: the shader, shaped by your review

Date: 2026-12-22. An M1 Max, Ghostty 1.4.0 unmodified, iTerm2 3.7.9. "Measured" means a script here printed it. "Seen" means we looked at a recording or a still. "Read" means source or docs. "Reasoned" means we did not test it.

**Look first:** open `../looks-gallery.html`. Pick one in each section and press "copy my picks".

- [What we would pick](#what-we-would-pick)
- [Your review, point by point](#your-review-point-by-point)
- [Tab styles, ranked](#tab-styles-ranked)
- [State marks, and how work moves](#state-marks-and-how-work-moves)
- [Pane line, status line, popup, glow](#pane-line-status-line-popup-glow)
- [When the colours turn](#when-the-colours-turn)
- [iTerm2](#iterm2)
- [Shader against pictures against both](#shader-against-pictures-against-both)
- [Measurements](#measurements)
- [Round 1's open points](#round-1s-open-points)
- [Still open](#still-open)
- [Files, and how to run it](#files-and-how-to-run-it)

## What we would pick

| Piece | Our pick | Why, in one line |
|---|---|---|
| Tabs | glass | Every state reads at once, and it has an honest twin in iTerm2 |
| Pane line | full line | The only one where blocked and done are visible from across the room |
| Marks | small turning ring | Clearly ongoing, and only 12 pixels of it move |
| Status line | segments | Your usage as a small gauge, keys as keys |
| Popup | lift | The blur makes it clear what has your attention |
| Glow | medium | High washes over letters near the line |
| Name in front | three colours | The full rainbow passes through amber and green, which mean something |
| Colours turn | while you are active, rest after 5 s | Costs nothing when you are away |

These are opinions. The gallery is there so you can disagree.

## Your review, point by point

1. **Light mode.** Gone, with the code for it.
2. **Clips that looked the same.** Each clip shows one thing, is named for it, and has a line saying what to look at (`media/captions.json`). The old `focus-yours`, `focus-stamp` and light clips are out of the gallery. The two extra clock modes behind them are out of the code too.
3. **The border behind the title.** The line now ends in a round point before the title and starts again after it. No light falls in the title's row. (seen)
4. **Name in front, bold and in turning colours.** Done on the pane and on its tab. Today the colour of a pane's name means nothing: white in front, grey behind. The state has its own colour on the face, the mark and the word before the name, and those keep it. On a **tab** the name's colour does mean something today: amber blocked, green done, red error. So the tab in front gives up that colour, and its state stays on the marks beside the name. Every other tab keeps it.
5. **Split animations.** Kept (`split`, `zoom`).
6. **Working.** In round 1 the light ran for 0.9 s and stopped, so your doubt was right: it was not continuous. All 5 new ones go on for as long as the agent works. Each has a 20 s clip with 3 panes working, 1 blocked, 1 done, 1 idle.
7. **Sidebar.** Left out.
8. **Tab styles.** The 3 from the mockup and 8 new ones, in the same scene.
9. **iTerm2.** Real iTerm2, today's ph and the best cells can do.
10. **Round 1's open points.** See [below](#round-1s-open-points).

## Tab styles, ranked

`media/still-all-tabs.jpg` has them all under each other.

1. **Glass.** Tiles with a lit upper edge. Calm, clear where a tab ends, amber and green tiles are easy to find. A glint crosses the tile you arrive on.
2. **Wave.** One thin line under all tabs that rises over the one in front. The closest to what you asked for (a thin line that glows a little, light that moves between tabs), and only a shader can do it well. It comes second because a blocked tab shows as a line close to the letters.
3. **Pill.** From the mockup. Clean. The outline has little air in one row.
4. **Liquid.** The most alive when it moves, and the loudest at rest. The name cannot be in turning colours here, because the tab itself is.
5. **Line.** From the mockup. Quiet, and close to what every other tool has.
6. **Lamp.** Pretty light. The bar at the very top of the window is easy to miss.
7. **Island.** The most air and the nicest shapes, but it needs 2 rows, so you lose one row of every pane.
8. **Slant.** From the mockup. Sharp, but it speaks another language than the round panes.
9. **Neon.** The letters lose their edge. You said content stays crisp.
10. **Aurora.** Vague at this height. It never says where the tab ends.
11. **Pixels.** Fun once. The dots fight with the letters.

## State marks, and how work moves

| Set | Working | Can it be read at a glance? | Does it pull at you? |
|---|---|---|---|
| **Small turning ring** (our pick) | A ring turns beside the word and on the tab | Yes, everybody knows it | Little |
| Badges | A sheen crosses a soft badge | Yes | Some. It puts a tint behind the state word, near what you disliked behind the title |
| Light round the pane | A light runs round the line | Yes | Yes. With 3 panes something always moves at the edge of your eye |
| Dots that breathe | Dot and line swell slowly | It can be taken for "blocked" | Yes, large areas change |
| Tab only | The tab's name shimmers | Only if you look up | No |

- **Blocked** breathes amber for 6 s, then stays bright and still. When you come back to the window it breathes again, so you do not miss it. That last part is new.
- **Done** sends one green light round the pane, then rests green until you have seen it.
- The dots tell states apart by colour alone on tabs. That breaks our rule that every state is a shape too.
- We judged distraction from recordings. Only you can judge it in a real day.

## Pane line, status line, popup, glow

- **Pane line.** Corners and top edge look light, but blocked and done become small. "Title tab" is handsome in the top row and busy with 6 panes. "Hidden until needed" is our second choice: very quiet, though two working panes side by side have nothing between them.
- **Status line.** Usage numbers are invented (5h 42%, week 18%). "Almost hidden" shows the keys only after `C-a`; good once you know the keys.
- **Popup.** "Sheet" is the fastest to read and has no backdrop. "Spot" is the most dramatic. All three take 170 ms.
- **Glow.** Off, low, medium, high in the same scene. Even at high, no light falls in a title.

## When the colours turn

You asked for a toggle, on by default, a battery mode, and colours that rest when you do nothing. All built, and it is easy.

| Mode | What happens |
|---|---|
| `active` (proposed default) | The colours turn while you do things. 5 s after the last key they roll to a stop over 1.5 s and the glow sinks a little. The next key starts them again in 0.3 s, from where they stopped, so nothing jumps |
| `always` | They never stop |
| `off` (battery) | They stand still. Light still flies when focus or tabs change. The working mark turns in 8 steps a second instead of 30 |

- **It is one timestamp and a speed**, as hoped: about 20 lines in the daemon.
- **What counts as doing something:** keys, mouse, and moving focus or tabs. **Output does not count.** An agent that prints would keep the colours awake for ever.
- **A CRT-style shader** does it a little differently: every cursor move lifts the brightness, which sinks again over 1.5 s, while the colours never stop. We took its 1.5 s and the sinking glow, and also stop the colours, because that is what lets the GPU rest.
- **3, 5 or 8 seconds:** 3 feels nervous when you read and type by turns, 8 is long enough to forget. 5 is our guess.
- **Where the setting lives:** a command, `ph colours active|always|off`, which the daemon keeps in its saved state next to the layout. That needs no file and no config system. One setting only; the 5 s is not one. Not built, only the switch behind it.
- **A working agent keeps the window drawing** in every mode, because its mark turns.

## iTerm2

`iterm-today` and `iterm-best` are recordings of real iTerm2. It has no shaders, so:

- **You get:** tiles for tabs, your colours on the name in front and round the pane in front, a working mark that turns in 4 steps, blocked and done on the pane's line, segments in the status line.
- **You do not get:** glow, colours that turn, round shapes, anything that slides, blur.
- It needs no setting. It is also what Ghostty shows when the shader is switched off.

**How we ran it.** We used a copy of the app under another name, "PhTest", in our own folder. The files of the real iTerm2 were compared before and after: unchanged. The copy and its settings file are deleted. **Running it asks two things.** macOS asks whether the copy may find devices on local networks, and the copy may then stay listed under Privacy & Security, Local Network. A launch can also stop at a small window asking to move the app to Applications.

## Shader against pictures against both

The looks-cells spike draws the same kind of thing as pictures. Its numbers are from its own report; we did not run it again.

| Piece | Better look | Lower cost | Would a mix win? |
|---|---|---|---|
| Tabs | Shader for wave, liquid and neon. Equal for glass, pill and line | Pictures while moving; both 0 at rest | Yes for glass: tiles as pictures, the glint and the flight by the shader. Not worth two systems |
| Pane line and title | Shader. The gap at the title, the ripple and the fading ghost are one formula. Pictures need a strip for each strength | Equal at rest. Moving: about the same CPU | No |
| Name in turning colours | Shader. Pictures cannot colour letters; the daemon would send the cells again | Shader | No |
| Marks | Equal. A turning ring is 12 small pictures | Pictures, probably (reasoned) | Possible: the ring as a picture, all else shader |
| Status line | Equal, nothing moves | Equal | No. Pictures would do |
| Popup | Shader: real blur and a true fade | Equal | No |
| Panes that move | Shader is simpler. Pictures can also show what has closed | Shader: no text to paint first | Yes, for a pane that fades out with its text |
| Scrolling by the pixel | Pictures. The shader has no way to do it today | | Yes. The best reason to have pictures at all |

- **Glass, pill, line, island, slant and the segmented status line would look the same as pictures.** If you pick only from those, the picture route is a real choice, and it needs no line in your Ghostty config.
- **Wave, liquid, neon, aurora, blur and the turning name need the shader.**
- **Both limits remain.** Pictures need your font built in and vanish inside tmux. The shader needs one line in your config, and also does nothing inside tmux.
- **Our advice:** the shader for chrome, and pictures later for pixel scrolling only. They run together (seen, in the other spike). Do not draw one piece with both.

## Measurements

CPU is a share of one core. GPU is our Ghostty's own GPU time as a share of the clock. 8 s each, window in the background. Other work was running, so read these as "about". `./measure.py window`, `window big` and `echo`.

**Cost of each colour mode**, no agent working:

| | Window 960 x 534 points | Window 1352 x 849 points |
|---|---|---|
| | CPU / GPU | CPU / GPU |
| **active**, 9 s after the last key | **0.1% / 0%** | **0.1% / 0%** |
| active, typing 8 keys a second | 8.4% / 5.3% | 11.6% / 8.1% |
| always, hands off | 6.3% / 5.0% | 8.6% / 6.3% |
| always, typing | 7.9% / 6.3% | 11.6% / 8.0% |
| off, hands off | 0.2% / 0.1% | 0.1% / 0.1% |
| off, typing | 2.5% / 2.1% | 3.6% / 3.3% |
| ph as today, typing | 1.6% / 1.9% | 1.9% / 2.0% |

**With 3 agents working**, hands off:

| | Small | Large |
|---|---|---|
| active, 30 pictures a second | 6.9% / 5.5% | 8.3% / 8.8% |
| active, 15 a second | 3.6% / 3.4% | 5.5% / 4.8% |
| off, 8 a second | 2.1% / 2.1% | 3.0% / 2.7% |
| always, 30 a second | 6.5% / 5.9% | 9.0% / 8.4% |

- The daemon used 0 to 2% CPU. The numbers for the shader are 0.7 kB a second while the colours turn, 1.1 kB while typing, and 0 at rest.
- Round 1 said 11 to 13% CPU and 18 to 34% GPU. That was 120 pictures a second without a pause. 30 a second is enough for a slow turn.
- **A large window** has 2.2 times the points and costs about 1.3 to 1.6 times as much. That was the largest macOS gave us behind your windows, not a true full screen.

**Typing echo**, from key to frame at the socket, 200 keys each:

| | 1 pane, median (95% under) | 22 panes, median (95% under) |
|---|---|---|
| Today | 0.51 ms (1.0) | 1.41 ms (6.7) |
| off | 0.76 ms (3.8) | 0.81 ms (4.0) |
| active | 0.76 ms (3.9) | 0.68 ms (2.0) |
| always | 0.58 ms (3.0) | 1.88 ms (5.4) |

The machine was busy, and today's ph is both the fastest and nearly the slowest here. So: no slowdown we can show, and no proof of none.

## Round 1's open points

- **The black window.** Not explained, but no longer possible in the way we found. If the numbers for the panes were missing, round 1's shader painted the whole middle black while the title went on working. We made that happen on purpose (`./measure.py guard`). Now the shader shows the plain picture when a pane's numbers are missing or the numbers do not fit the window. We do not know that this was the cause. None of our 11 Ghostty launches this time was black.
- **Off switch.** One knob stops the numbers, hands the colours back and draws the cells-only look. Tried live, both ways.
- **Large window.** Measured above.
- **Dragging the size.** Tested with 40 small steps in each direction, on our own window through the accessibility interface, not with a hand on the mouse. The pictures we took on the way and after are right in both directions (seen). At first, shrinking showed plain cells for a moment; that is fixed.
- **Two clients of different sizes.** Each client now gets the numbers for its own window, and the shader stays in line with the cells. But ph itself is wrong here, with or without a shader: it keeps one size for everybody, so the smaller drawing leaves old cells beside it, and the larger one wraps and scrolls. That needs its own fix.

## Still open

- **Your eyes on the working mark** for a real hour.
- **A real drag** with a hand on the mouse.
- **More than 16 tabs or 24 panes in a tab** get no effects. Round 1 allowed 20 and 30. We needed the room to let tabs slide.
- **A true full screen**, and a Mac on battery.
- **`ph colours`** is a proposal. The styles you do not pick should be deleted before this is built for real: the shader is 630 lines now, and a good part of them are alternatives.
- **Decisions to change if you adopt it:** `adrs/client.md` and `docs/protocol.md` still say the palette is never touched.

## Files, and how to run it

Build once with `./build.sh` (a copy of ph in `./tmp`, nothing installed). Windows open behind what you do.

- `./run.py play "tabs=7 status=2"`: a window with your keys. Click it. The knobs are in `./run.py` without arguments.
- `./run.py tabs-wave`: play one scene. `--record` makes its clip and still again.
- `preview.py`: the shader without any window. `measure.py`: the numbers above. `iterm.py`: the iTerm2 clips; it brings up the question about local networks.
- `phactory.glsl`: the shader. `ph.patch`: the daemon's side, on `e9d884a`. Nothing in `src/` changed on this branch.
