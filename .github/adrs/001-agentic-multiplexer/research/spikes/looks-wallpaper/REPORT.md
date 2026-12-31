# Looks spike: light and motion in a background picture

Three iterations, on 2026-12-22 and 23. The newest comes first, because it replaces the ones before. M1 Max, Ghostty 1.4.0 unmodified, a large window and a test picture at an opacity of 0.14. "Measured" means a script here printed it. "Seen" means we looked at stills or frames of a clip. "Read" means Ghostty's source. "Reasoned" means not tested.

- [Third iteration: the picture breathes](#third-iteration-the-picture-breathes)
- [Second iteration: the picture's own light](#second-iteration-the-pictures-own-light)
- [First iteration: eyes, records and waves](#first-iteration-eyes-records-and-waves)

# Third iteration: the picture breathes

You said of the second one: even on low the contrast is too high and the original is much smoother, you want to see breath, and you like the colours for waiting, running and done. This is about those three things. 2026-12-23, same machine and window as before.

## Verdict, third iteration

1. **The contrast is back where the picture has it.** Medium is now about 1.3 times the picture's own contrast. The second iteration was 2.2 times on low and 2.9 times on medium.
2. **It breathes.** Mist comes out of both nostrils, drifts, breaks into threads and goes. 12 breaths a minute at rest, 18 with agents at work. It can be switched off.
3. **Every state has its own light in the picture,** and each says where it happened.
4. **We would build this one.** The second iteration can go. What it needs is in [how it would be built into ph](#how-it-would-be-built-into-ph).

## See it, third iteration

```sh
.github/adrs/001-agentic-multiplexer/research/spikes/looks-wallpaper/play.sh
```

One window opens, and the keys are listed in the terminal you started it from. `3`, `2` and `0` switch between this one, the last one and the picture as it is. `l` is the level, `v` the breath, `k` all states at once, `p` one pane or three. Start with `p`: with two panes side by side the line between them covers the nose.

Stills and clips are in `tmp/wallpaper/iter3/` of the main checkout, not committed. Start with `overview.jpg`, then `story.mp4` (46 s: calm, working, waiting, done).

## Why the second one looked too contrasty

It lit the lines and left the ground beside them dark. Every line stood out about three times as much as it does in the picture, and up to seven times in the worst spots. Low was the same recipe with less of it, so it had the same fault. Three smaller things added to it: light was added to values that are not linear, so a bright line gained more than it should; nothing limited it; and the room for letters was a dark hole in a bright place.

Banding was not the cause. We measured it and it is the same in all versions.

| Measured off screen, the worst of three moments | Brightest, of 255 | Contrast in a spot, typical / strongest 1% | Most that a spot grew |
|---|---|---|---|
| The picture as it is | 36 | 1.43 / 3.80 | 1.0 |
| Second iteration, low | 76 | 3.13 / 8.81 | 3.7 |
| Second iteration, medium | 98 | 4.10 / 11.33 | 5.3 |
| **Third iteration, low** | **43** | **1.63 / 4.13** | **1.3** |
| **Third iteration, medium** | **47** | **1.84 / 4.42** | **1.6** |
| **Third iteration, high** | **49** | **1.97 / 4.49** | **2.0** |

Contrast is how far lightness (L*) spreads within about one and a half cells. The table is for a pane without text and without a state's colour. `check.py tone` prints it.

What we changed:

- **A line and its ground rise together,** as if the opacity of the picture went up and down. The light is one smooth field over the whole picture with no mask and no edge.
- **The wave still follows the lines,** but between two lines that are at different places in it, it is calm. Before, there was a step.
- **Sums are in linear light, under a ceiling.** What the picture has itself passes unchanged. Above that the light rolls off and never gets past 52 of 255. Ghostty hands over Display P3, which has the same curve as sRGB, so this holds in both.
- **The last step to 8 bits is dithered,** and the picture is averaged over five close points first, since at this opacity it has only 36 steps.

## The breath

The place of the nostrils is one line in `regions-dj.txt`: `nose 600 257 10`. We picked it by hand on an enlargement. It is the only thing the breath needs.

A breath leaves each nostril as a small jet, slows down, spreads, drifts to one side and rises. It does not fade as a whole: more and more of it is gone until threads are left. After 5 to 7 s nothing is. It takes its colour from the light round it, so it turns warm when the picture does. No two in 32 are alike, and their distance varies by 12%.

| When | What it does |
|---|---|
| Quiet | 12 a minute |
| One agent works, two or more | 14, 18 a minute |
| One starts to wait for you | One long breath. Then it holds its breath for about 8 to 10 s |
| All comes to rest, or the window loses the focus | What is in the air goes on to its end, and no new one comes |

The last row matters on battery: with `colours=auto` everything rests 5 s after your last key, and so does the breath, unless an agent works. On mains power it goes on. `play.sh` keeps it going until you press `t`.

## What each state looks like

| State | In the picture |
|---|---|
| Idle | Light passes slowly through the lines, about 10 s a round |
| Working | Light turns on one record for each agent, up to four. The wave runs up to twice as fast, everything is a little lighter |
| Waiting | Warm amber gathers round the pane that waits, in about 3 s, and swells very slightly. From another tab it comes down from that tab |
| Done, unseen | One green wave crosses the picture from there in 3.4 s. Then a faint green stays at that pane or tab until you go there |
| Failed | One soft red swell of 1.8 s from there. Then a dim red edge stays on that side of the window until you have been to the pane |

**The rule when several happen: red, then amber, then green, and each only where it is.** They have places, so mostly they are seen side by side. Where two meet, the more urgent one has the spot. Work and breath go on under all of them. If two finish close together, the second wave waits for the first.

From blue to amber the short way leads through grey, which was the dull ring you could see in the second iteration. The picture itself goes from blue to orange through pink, so now the light does too.

`ph` does not remember whether you have seen a failure, so the patch counts: a visit to one failed pane counts for all that had failed by then.

## The old list of what was not good enough

| Then | Now |
|---|---|
| A grey ring round the amber | Gone, it goes through pink. A few cyan lines still turn pale there |
| Light gives way to text at once | Still at once, but by half as much: a new line of text changes the strongest spot beside it by 28 of 255 instead of 62, and 1 spot in 100 by 6 instead of 9 |
| Light stops at the edge of a pane, and steps when panes move | It goes on from pane to pane. A split changes the strongest spot by 17 instead of 62, all of it from making room for the letters |
| A new window shows the plain picture first | It still does, but the light now fades in from exactly that picture over 2.5 s, so there is no flash (reasoned from the shader, seen only in stills) |
| Soft wallpapers looked ragged | Three smooth ones that come with macOS look right off screen, without marks |
| The patch had not been through the workflows | It has, see below |
| Nobody has watched it for an hour | Still true |

## Text, third iteration

Contrast of letters against what is behind them, worst 1% and median, higher is better, the worst of three moments with a breath in the air:

| | The picture as it is | Second | Third, medium | Third, high | Third, amber | Third, green wave |
|---|---|---|---|---|---|---|
| Three panes | 2.09 / 9.42 | 2.08 / 9.35 | 2.06 / 9.31 | 2.05 / 9.25 | 2.05 / 9.34 | 2.03 / 9.16 |
| Full of text | 8.53 / 10.06 | 8.36 / 10.02 | 8.49 / 9.98 | 8.43 / 9.95 | 8.69 / 9.97 | 8.36 / 9.89 |

So medium costs about 1% at the median. The green wave costs up to 3%, for about 3 s.

## Nothing jumps, third iteration

The most any spot of 4 x 4 pixels changes in 33 ms, of 255, with the numbers of a real daemon:

| | Quiet | One starts | One asks | It is answered | One finishes | Three finish |
|---|---|---|---|---|---|---|
| Second iteration | 2 | 5 | 10 | 10 | 8 | 5 |
| Third, without breath | 1 | 2 | 3 | 2 | 8 | 9 |
| **Third** | **5** | **7** | **6** | **4** | **9** | **9** |

The breath is the fastest thing in the picture, at the moment it leaves the nose. The first try had 18 there, from a mistake in how the mist grew.

## Cost, third iteration

CPU as a share of one core, GPU as a share of the clock. 6 s each, on a machine where other agents were building, so read them as "about". The rows come from two runs of the same script, the first row from the earlier one.

| CPU / GPU | At rest | You are active | At rest, 2 agents work |
|---|---|---|---|
| ph | 0.8% / 0.9% | 9.5% / 9.4% | 9.0% / 14.7% |
| **ph and the light** | **0.8% / 1.5%** | **8.8% / 20.2%** | **9.2% / 19.4%** |
| Three other shaders and ph | 10.3% / 57% | 18.6% / 60% | 24.4% / 59% |
| Three other shaders, ph and the light | 3.5% / 64% | 5.4% / 65% | 5.6% / 60% |

- **Nothing at rest, and about 5 to 10 points of GPU while it moves.** The second iteration cost the same 10 points when measured beside it today, not the 2 we wrote before.
- With three other shaders on, they are nearly all of the cost, and the difference is about the size of the noise.
- "At rest" is `colours=active`. On mains power with `colours=auto` it never rests, so the middle column is the usual one there.
- One picture off screen at full speed: 0.12 ms, against 0.09 for the second iteration and 0.06 for `phactory.glsl`.
- A reload with this shader took 0.8 and 2.0 s, of which 0.3 to 0.4 s CPU. The finished shader is 68 kB, much of it the numbers of the field.

## How it would be built into ph

**The levels.** `fx.patch` applies to today's `main` (9308b29). It adds about 215 lines in all, nearly all in `src/fx.rs`. All 240 entries were taken, so the shader is told of 18 panes in one tab instead of 20. That frees 12 entries, and the light uses 9 of them (196 to 204). The layout becomes version 7, and `docs/protocol.md` section 10 is part of the patch. A tab with 19 panes draws the last ones in cells, as one with 21 does today.

**The settings.** `ph look wallpaper=off|low|medium|high` and `ph look breath=off|on`. Off is the default for the first, and then nothing is computed and nothing is sent. Both ease. `colours` and `motion` keep their meaning.

**The picture.** `ph setup --wallpaper <picture>` as one more piece beside `--shader`, with `--check` and `--undo` like the others. It would:

1. Read the picture. `sips`, which every Mac has, turns any format into one that needs no decoder of our own.
2. Find the lights and write `~/.ph/wallpaper-<id>.glsl`, where the id comes from the contents. This is `find`, `along` and `field` of `bright.py`, about 150 lines of Rust (a guess).
3. Add the picture, its opacity, `cover` and the shader to `~/.ph/ghostty.conf`, before our own shader. Ghostty reads that file last, so the theme stays untouched and the shader always knows the opacity.

**Marks.** Without them a picture gets the light, the wave and all state colours. Three optional lines in `~/.ph/wallpaper.txt` add the rest: `nose x y half`, `eye`, `disc`. We would give that a flag (`--nose 600,257,10`) and no tool to click on a picture. For the test picture the lines exist.

**Workflows.** With the patch in a scratch copy of `main`: 141 of 141 pass, and `make lint` and `make shader-check` too. Four of them had to follow the change, and the patch has those edits: `l01` and `p05` expect version 7, `l12` expects 18 panes, and `l14` has a window 4 rows taller, because `ph look` prints 4 more lines and its first ones scrolled away. There is no workflow for the levels yet. A real change needs one: the runner has to read entries 196 to 204, and then one file can walk through all states.

We guess a day of agent work, most of it the finder in Rust.

## What is still not good enough, third iteration

- **Nobody has lived with it.** We looked at stills, strips of frames and numbers in a window in the background, never for an hour in front of it.
- **The line between two panes side by side covers the nose.** You then see one half of the breath in each pane, and behind text there is little of it.
- **Amber is flatter than in the second iteration.** That is the price of the smoother light. If you miss the glowing lines there, that one place could have more.
- **Orange and pink parts turn olive while the green wave passes.**
- **Text still makes its room at once.** To ease that, the daemon would have to tell where text is, which is too much for what it brings.
- **The mist rises and thins, but it does not know the head.** It passes in front of the face and never behind an ear.
- **Only inside ph,** and only with the right opacity, as before.

**Decisions we took:** red goes before amber. The eyes keep their small reflection. Embers, characters and dots of the second iteration stay in the code, but not on the keys. The records have to be marked by hand, so in another picture work shows only as a faster wave.

## Files, third iteration

`wallpaper-iter3.glsl` (the shader), `bright.py` (picture into shader, now with `field` for this one), `regions-dj.txt` (the nose is new), `fx.patch`, `play.sh` and `play.py`, `film.py`, `check.py` (`tone` and `steps` are new), `measure.py`, `still.py`, `stage.py`.

# Second iteration: the picture's own light

You liked the idea and found it too contrasty. `play.sh` shows its last round with the key `2`. The other treatments below are no longer on keys, and the patch it needed is now part of the new one.

You said the first one was gimmicky and not polished enough, and that it may be all the brighter parts instead of the eyes. So the light is no longer picked by hand, and no shapes are drawn on top of the picture.

## Verdict

1. **It works, and it no longer looks like a trick.** The lines, lamps, rims and records of the picture glow in their own colours, and a soft light runs slowly along each line. We think it is good enough to live with for a day. Only you can say if it still is after a week.
2. **Our pick is round 3, "light along the lines"** (key `3`).
3. **The eyes earn a place, as a small reflection and nothing more.** There is no iris. They are off for any other picture, because our script cannot find eyes.
4. **Characters look better than we expected, but only in an empty pane.** Behind text they are just different. The picture in dots beats them there, and is a real alternative to the pick.
5. **Text is as good as unchanged.** Median contrast goes from 9.42 to 9.35 with three panes, and from 10.06 to 10.02 in a pane full of text.
6. **It needs one small change in the daemon** (`fx.patch`, about 90 lines) before anything can fade in or out. Without it the light stands still.

## See it

```sh
.github/adrs/001-agentic-multiplexer/research/spikes/looks-wallpaper/play.sh
```

It opens one window in front of you and lists its keys: the three rounds, two other treatments, characters, dots, the first iteration, and nothing. Other keys make the fake agents work, ask and finish. The first start builds a ph of its own in `tmp/`. Your ph and config are not touched.

Clips and stills show the picture, so they are not committed. They are in `tmp/wallpaper/iter2/` of the main checkout. Start with `overview.jpg` and `pass3/story.mp4`.

## What counts as bright

`bright.py` finds it in about a second, from the picture alone. A pixel counts if it is brighter than what is round it, and also bright enough itself. So a thin neon line counts, and a flat bright area does not swamp it. In the test picture that gives 649 separate parts, 17% of the picture.

Three things go into the shader as numbers: how bright the surroundings are, the glow the bright parts throw round them, and for each part how far along it a place is. The last one keeps the light where it belongs. Light travels along a line and stops where the line stops, so no wave runs across the dog or the desk. The detail and the colours still come from the picture on the screen, as in the first iteration.

These numbers are made from the artwork, so the finished shader is built on your machine and never committed.

## Three rounds

| Round | What was not good enough | What we changed next |
|---|---|---|
| 1 | Blotches in the light beside letters. Amber came out khaki, green turned warm parts grey. The picture was brighter, but did not glow | A close glow round each bright part. Room for letters as one soft shape. Amber spreads out from its pane |
| 2 | The light ended too hard above and below a line of text. It pulsed more than it travelled. The amber arrived too fast | Light fades over two rows. A soft head with a long tail runs along each line, 10 s a round. Amber takes about 3 s |
| 3 | See [what is still not good enough](#what-is-still-not-good-enough) | |

Round 3 is the best we could reach, because what is left is not a matter of tuning.

## The treatments side by side

| Treatment | How it looks | Our view |
|---|---|---|
| **Light along the lines** (`3`) | A slow glow travels outward along rings, records and rims. The rest breathes a little | The pick. It is the only one that uses how the picture is drawn |
| **Breath** (`h`) | Slow weather over the whole picture | Safe and dull. You notice it only by comparing |
| **Embers** (`j`) | Every part brightens and dims in its own time | Pretty, but large parts pulse as a whole |
| **Dots** (`d`) | The bright parts as an LED wall on black | Strong and calm. Text is easier to read than today. But it is no longer the painting |
| **Characters** (`c`) | The same in letters | See below |

## The picture in characters

You asked for a version that is more dynamic. We tried it both ways.

**Drawn by the shader** (`c`). Two characters across and three down for each cell of text, in the picture's colours. Characters grow denser as the light passes, bright ones trade places now and then, it is lighter where you type, amber works the same, and a new window develops the picture character by character. Changes fade, so no character snaps into the next.

**Drawn as real cells** (`cells.py`). A pane's cells belong to its program, so this only works where a pane has nothing: an empty pane, or a start screen. ph could also fill blank cells beside text, but then it would have to tell a program's own blanks from empty space, so we advise against it. At one character a cell the dog is hard to see. Braille has eight dots a cell, and the dog is recognisable. Measured in a pane of 167x46: 76 to 79 KiB a second at about 9 pictures a second, and 1.6% CPU in the daemon.

**Better, or just different?** In an empty pane it is lovely, and it suits a terminal. Behind text it loses: small characters beside real ones read as noise, and the detail of the artwork is gone. The shader's version looks better than real cells, since it is finer, and it takes no cells. We would keep it for one place: an empty pane or a start screen.

## The eyes

The iris is gone. Each eye has a small soft reflection, in the colour of the light near it, and a faint trace of light opposite. It moves by up to 5 pixels of the picture towards where you type, and takes about 2 s. In stills it belongs to the picture. With two panes side by side you see one eye in each, and an eye under text goes out. If you never notice it, that is right. If it bothers you, press `e`: nothing else depends on it.

## What the factory says

| What happens | What the light does |
|---|---|
| You are active, or agents work | A little more light, and it moves. More agents, a little more |
| All quiet | It dims slightly and stands still |
| One waits for you | Amber spreads from its pane in about 3 s, and leaves the same way |
| One waits in another tab | Amber comes down from that tab |
| One finished, unseen | One green lift, a few seconds long |

**Does it survive the gimmick test?** We think amber does. It is a room changing its light, and it points at the right place. Green is nice and easy to miss, so the green tab has to stay. The extra light for work is felt at most. An error has no light of its own: red lines and tabs already say it.

## Nothing jumps

The most any spot changes from one picture to the next (33 ms), of 255. Measured off screen with the numbers a real daemon sent:

| | Quiet | One starts | One asks | It is answered | One finishes |
|---|---|---|---|---|---|
| First iteration | 45 | 127 | 113 | 108 | 121 |
| **The pick** | **3** | **4** | **9** | **7** | **4** |
| Characters | 20 | 29 | 16 | 23 | 26 |
| Dots | 4 | 5 | 13 | 10 | 5 |

A spot is 4 x 4 pixels. Where a busy machine left a longer gap, the change is scaled to 33 ms. The first iteration counts its turning records as well. In characters, strokes come and go, so single spots change more.

A shader remembers nothing between two pictures. The daemon does say when a state began, but for most states only for 200 ms, which is too short for a fade. That is why the first one jumped. `fx.patch` lets the daemon keep a few levels that only ever glide, and sends them in the entries 236 to 238. Those were free when we built this. The popup, merged since, uses them now, and no entry is left. So `play.sh` builds its ph from the commit before that (4db08e5).

## Text

Contrast of letters against what is behind them, worst 1% and median, higher is better. "Lit" takes the worst of three moments for each letter.

| | The picture as it is | Lit |
|---|---|---|
| Three panes, the pick | 2.09 / 9.42 | 2.08 / 9.35 |
| Three panes, amber | 2.09 / 9.42 | 2.07 / 9.60 |
| Three panes, no room for letters | 2.09 / 9.42 | 1.49 / 6.38 |
| Full of text, the pick | 8.53 / 10.06 | 8.36 / 10.02 |
| Full of text, green | 8.53 / 10.06 | 8.27 / 9.99 |
| Full of text, dots | 8.53 / 10.06 | 10.42 / 10.74 |

## Cost

CPU is a share of one core, GPU a share of the clock. One run of 6 s each on a busy machine, so read them as "about". Every row uses the ph with `fx.patch`.

| CPU / GPU | At rest | You are active | At rest, 2 agents work |
|---|---|---|---|
| ph | 0.7% / 0.6% | 9.2% / 9.2% | 8.3% / 8.8% |
| **ph and the light** | **0.8% / 0.7%** | **8.7% / 10.9%** | **8.3% / 10.6%** |
| Three other shaders and ph | 11.8% / 36.6% | 17.0% / 37.0% | 16.7% / 37.0% |
| Three other shaders, ph and the light | 3.9% / 39.7% | 5.7% / 36.0% | 5.6% / 37.2% |

- **It costs next to nothing at rest, and about 2 points of GPU while it moves.** Beside three other shaders the difference is within the noise. The lower CPU in the last row is not a saving by us, and we did not find out where it comes from.
- One picture off screen: 0.26 ms, against 0.09 for the first iteration and 0.09 for `phactory.glsl`.
- **A shader this long takes longer to load.** Ghostty spent 0.64 s of CPU on a reload, against 0.36 s with the first iteration. With finer numbers it was 1.3 to 1.6 s, so we cut them to about a third. We expect the same for each new window (reasoned).

## Another picture

```sh
bright.py picture.png out.glsl            # no hand work, about a second
WP_PICTURE=picture.png ./play.sh          # look at it, and press e: the eyes are the test picture's
```

| Knob | Default | What it does |
|---|---|---|
| `share` | 0.18 | How much of the picture counts as bright. Lower keeps only the strongest lines |
| `detail` | 0.025 | How far "round it" reaches, in widths of the picture |
| `bloom` | 0.014 | How far the glow reaches, in widths of the picture |
| `lift` | 1 | How strong the light is |
| `path` | 192 | How finely light follows a line. Higher loads slower |
| `opacity` | 0.14 | Must be the same as in the theme |

We tried three more, off screen (`other-pictures.jpg`). Neon lines on dark, drawn by a script, work at once. A landscape photo is acceptable, but a cloud lights up as one white blob. A smooth wallpaper with soft shades looks bad: at opacity 0.14 the screen has only 36 steps of brightness, and lifting them shows ragged edges. So it is a feature for line art and neon, and ph should say so.

## What is still not good enough

- **We judged stills, frames and numbers.** Nobody has watched it for an hour. Whether the slow light distracts you while you read is your call. `glow=low` and `motion=off` are there for it.
- **Between blue and amber lies grey.** We darken that zone, so there is a dim ring round the amber. You find it if you look for it.
- **The light gives way to text at once.** When a program prints many lines, the dark shape round them moves with them. We did not test fast scrolling.
- **The light stops at the edge of a pane,** and changes in one step when panes move.
- **A new window shows the plain picture first,** until ph has drawn. With characters that is a short flash of the painting.
- **Only inside ph,** and only with the right opacity, as before.
- **The patch has not been through the workflows.** It is a spike, not a finished change.

## Recommendation

Build round 3 as a setting that is off by default. Leave out breath, embers and the first iteration.

- **In the daemon:** the levels of `fx.patch`, with a workflow for the states, and a new place for three entries in `docs/protocol.md`. All 240 are taken. We would tell the shader of 19 panes instead of 20, which frees six.
- **In `ph look install`:** `wallpaper=<picture>` finds the bright parts, writes the shader, and sets the picture and its opacity together, as we proposed after the first iteration. The finder is Python today and would have to become Rust.
- **Later, if you like the clip:** the picture in characters, for an empty pane or a start screen.

**Decisions we took:** the eyes stay, as a reflection. Amber reaches a little beyond its own pane, since a pane's light should not end in a hard line. An error gets no light. The daemon change stays a patch file here, so nothing in `src/` changes before you have chosen.

## Files

`wallpaper.glsl` (round 3, breath, embers, characters, dots), `wallpaper-2.glsl` and `wallpaper-3.glsl` (rounds 1 and 2), `wallpaper-1.glsl` (the first iteration), `bright.py` (picture into shader), `fx.patch` (the daemon's levels), `play.sh` and `play.py` (live), `still.py` (stills with the levels set by hand), `film.py` (clips), `check.py` (contrast, smoothness, time of one picture), `measure.py` (cost and loading in a window), `cells.py` (characters as real cells).

# First iteration: eyes, records and waves

You saw this one and turned it down. Its findings on where the picture lies and how letters are told from it still hold. Its shader is `wallpaper-1.glsl` now, and `play.sh` shows it with the key `i`.

## Verdict, first iteration

1. Yes. Stock Ghostty and one more small shader can make the eyes glow and look around, the records turn, and light run through the lines behind the dog.
2. The shader needs no copy of the picture. It turns up the picture that is already behind the text, so the glow has every detail of the artwork.
3. Letters lose nothing you can see: contrast in a pane full of text goes from 10.10 to 10.09 at the median.
4. Without three other shaders it costs nothing at rest, and no measurable extra while things move. With them it added roughly 3 to 16 points of GPU, because they keep Ghostty drawing all the time.
5. The best version is tied to the factory: a record turns for each working agent, and amber eyes look at the pane that waits for you.

## See it, first iteration

Run this in a terminal. It opens one window in front of you and lists its keys. It refuses to run without a terminal.

```sh
.github/adrs/001-agentic-multiplexer/research/spikes/looks-wallpaper/play.sh
```

It uses its own daemon with fake agents. Your window, config, pictures and `~/.ph` are only read or not touched at all.

The clips show the picture, so they are not committed. They are in `tmp/wallpaper/` of this worktree: `factory.mp4` (agents work, one asks, one fails), `mood.mp4` (everything moves), `mood-sheen.mp4` (records stand, only light turns on them).

## What we lit, and why

| Part | What it does | Why this part |
|---|---|---|
| The two eyes | An iris in the theme's colours that breathes, blinks, and looks towards the cursor or the pane in front | You asked. They are plain black in the picture, so there is room for an iris |
| The four records | They turn, with a sheen | They are made to turn, and there are four, which is enough to count agents |
| The lines behind the dog | Waves of light run outward | They are rings around its head, like sound |
| The small lamps on the desk | They shimmer | Small and bright, far from most text |

## The trick

A shader sees one finished picture: letters over the background at 14%. At 14% nothing of the background can be brighter than 36 of 255 (measured: exactly 36). Anything brighter is a letter. So the shader can tell the two apart, and it gets the original colours back by dividing by 0.14. A region only says *where* to turn it up.

Where the picture lies is the same sum that Ghostty uses for `background-image-fit = cover` (read). We compared real windows with that sum at three sizes: 0 pixels off, match 0.996 (measured). It follows from the window size, so a resize needs nothing (reasoned; we did not drag a window).

## The approaches

| Approach | How it looks | Cost | Limits |
|---|---|---|---|
| **1. Regions as shapes** (`regions-dj.txt`, `wallpaper-1.glsl`) | Best. All the detail comes from the picture | 0.25 ms a frame off screen, see below | Only ovals, rings and boxes |
| **2. Regions by colour** | Good inside a region, useless alone | Nothing extra | The eyes' black: 581 pixels in the eyes, 1849 elsewhere. The yellow of the lid: 466 at the eye, 7448 elsewhere. The lamps' green: about half is elsewhere |
| **3. A mask baked in** (`mask.py`) | Good for a shape like the whole dog. 64x36 points look the same as 640x360, because the picture brings the detail | No difference we could measure up to 640x360 | Text grows from 2 kB to 111 kB. An OpenGL driver took 18 s to load 320x180; Ghostty showed all sizes within 10 s. Stay at 160x90 or less |
| **5. ph draws the picture** (`kitty.py`) | Any animation, real layers | Eyes only: 5% CPU, 10% GPU. The whole picture in 8 strengths: 8% CPU, 9% GPU, 529 MB against 158 MB for the still picture | Every resize sends it again. Nothing in ssh or tmux. It cannot make room round letters, because it does not know where they are |

We use 1 with a bit of 2: the iris only appears where the eye is black, and the lamps only where the desk is bright. Approach 3 is worth adding when a picture needs a shape that ovals cannot make.

**A separate shader, not part of `phactory.glsl`.** It has to run before ours, on the bare picture. It is different for each picture, and whoever has no picture should not pay for it. The order is: any other shaders, this one, `phactory.glsl`.

## The picture says how the factory is doing

All of it comes from numbers the daemon sends already. Nothing in `src/` changed.

| What happens | What you see |
|---|---|
| Quiet | Eyes breathe in the theme's colours and follow you. The records stand |
| Agents work | One record turns for each, up to four. Waves run through the lines |
| One waits for you | Both eyes turn amber and look at its pane. They breathe for 6 s, then stay on |
| One is done, unseen | One green wave runs out from the dog, the eyes flash green (seen off screen only) |
| One failed | Red eyes |

**Useful or a gimmick?** Our opinion, from stills and clips, not from a day of work:

- **Amber eyes are useful.** It is the only sign in the middle of the window, and it points at the pane. It covers agents in other tabs too, but then the eyes have no pane to look at.
- **Records as a count are half useful.** You see "some work" or "all quiet" at once. Nobody will count them.
- **The green wave is short and pretty.** It is the one you miss if you look away. The green tab stays.
- **The lamps are decoration.** We would drop them first.

## Text stays readable

Within about two thirds of a row from any letter the light goes away. So it lives in the gaps, and in a pane full of text you hardly see it. Contrast of letters against what is right behind them, measured off screen in `preview.py` (higher is better; median, and the worst 1%):

| Scene | Plain picture | With light | With light, but no room for letters |
|---|---|---|---|
| A pane full of text, `glow=medium` | 10.10, worst 8.51 | 10.09, worst 8.45 | 9.83, worst 3.37 |
| The same, `glow=high` | 10.10, worst 8.51 | 10.09, worst 8.39 | 9.89, worst 2.13 |
| Three panes, the moment of the green wave | 9.69, worst 2.15 | 9.64, worst 2.14 | 9.16, worst 1.60 |

The 2.15 is there without us too. It is dim or dark coloured text, such as the theme's dark blue. While you select text the light is off, because the selection has to find the letters itself.

## Cost, first iteration

CPU is a share of one core. GPU is our own Ghostty's GPU time as a share of the clock. 6 s each, one run, other work on the machine. GPU shares move by 10 points between runs, so read these as "about".

| | At rest | You are active | At rest, 2 agents work |
|---|---|---|---|
| ph | 0.8% / 0.7% | 10.6% / 9.4% | 10.1% / 9.6% |
| **ph and the picture** | **1.0% / 0.5%** | **9.3% / 8.9%** | **8.8% / 7.8%** |
| Three other shaders and ph | 10.2% / 36.9% | 16.2% / 34.8% | 17.6% / 32.6% |
| Three other shaders, ph and the picture | 4.4% / 40.1% | 12.7% / 51.3% | 15.8% / 46.1% |

- "You are active" was measured with `colours=always`, which draws the same 30 pictures a second.
- **Most of the GPU goes to three other shaders**, with or without this. They need Ghostty's loop, which draws all the time while the window has the focus.
- One frame off screen, chip at full speed: `phactory.glsl` 0.20 ms, this one 0.25 ms. More than half of ours is the room for letters (0.11 ms without it).
- It rests like the rest of the look. `colours=active` settles 5 s after your last key, `glow` sets the strength, `glow=off` switches it off. With `motion=off` the colours stand still (reasoned). A turning record follows the working mark, so it turns while an agent works.

## Another picture, first iteration

1. Open `pick.html` in a browser, choose the picture, drag a box round each part, and save the text it writes. Nothing is sent anywhere. We checked this with an automated browser: five regions came out within a pixel or two, except the ring, which is approximate by design.
2. Run `make-shader.py regions.txt out.glsl opacity=0.14`.
3. Look at it with `WP_PICTURE=... WP_REGIONS=... ./play.sh`.

By hand we would guess 5 to 10 minutes for a picture like this one. We did not time a person. The list for this picture is 12 lines of coordinates.

Not every picture works. It needs dark and bright parts, and bright lines on dark ground work best. A photo will mostly get brighter patches (reasoned).

## Limits

- **A program's own dark ground.** A ground that is coloured and darker than 36 of 255 looks like picture to the shader, and is lit where a region is. A dark green behind a changed line can do that. Greys and anything brighter are safe (reasoned from the test in the shader).
- **It must know the opacity.** With another `background-image-opacity` than the one built in, letters and picture are confused. Above about 0.16, `phactory.glsl` also takes bright parts of the picture for letters in titles and tabs (reasoned; at 0.3 the panes looked right).
- **Only inside ph.** Other windows and plain shells show the picture as today.
- **A divider in the middle covers the nose.** With two panes side by side each has one eye. An eye under text goes out.
- **A record jumps back** when its agent stops, since the daemon does not send how far to fade it. With `t` in `play.sh` only the light turns, and then nothing jumps.
- **The waves cross the dog and the desk** too. A mask would fix it.
- The test picture is somebody's artwork. Lighting it on a screen changes no file. We commit coordinates only, and ph should not ship the picture.

## Recommendation, and what it takes to build

Build eyes, records and waves as a setting that is off by default. Leave the lamps out. Pick between turning records and turning light after you have seen both.

- **The setting:** `ph look wallpaper=<regions file>` and `wallpaper=off`. Strength and rest come from `glow`, `colours` and `motion`, so no more settings.
- **The regions** live in a text file next to the picture, like `regions-dj.txt`, with the path of the picture and the opacity as two more lines.
- **Installing:** `ph look install` already owns `~/.ph/ghostty.conf`, which Ghostty reads last. It would add `background-image`, `background-image-opacity`, `background-image-fit` and one more `custom-shader` line before ours. An opacity set there wins over the theme (seen). So nobody edits a config, the shader always knows the right opacity, and `uninstall` gives back the picture of the theme.
- **Work:** about 60 lines of Rust to read the file and fill in the shader, 150 lines of shader, the check in `tools/shadercheck.py` for it, and workflows for the setting and the install. We guess half a day to a day of agent work. No new numbers from the daemon. Two would be nice later: how long ago an agent stopped, so a record can slow down, and which tab waits, so the eyes can look at it.

**Your calls:** do the eyes and records tell you something, or only please you? And should other shaders stay on beside it, when they are most of the cost?

## Files, first iteration

`wallpaper-1.glsl` (the shader), `make-shader.py` (regions into it), `regions-dj.txt`, `pick.html`, `play.sh` and `play.py` (live), `preview.py` (stills and contrast, no window), `measure.py` (place, cost, masks in a window), `gputime.py` (one frame off screen), `mask.py`, `kitty.py`, `stage.py` (shared).
