# Looks spike: light behind the panes that knows nothing of your picture

You said: the smoke goes, leave the picture as it is, and look for motion that works over any picture or none, like the waves at the top right, rising from the bottom towards the tabs. This is that. 2026-12-23, M1 Max, over a picture at low opacity. "Measured" means a script here printed it. "Seen" means we looked at stills. "Reasoned" means not tested.

- [Verdict](#verdict)
- [See it](#see-it)
- [What each state looks like](#what-each-state-looks-like)
- [The ideas, ranked](#the-ideas-ranked)
- [Contrast](#contrast)
- [Text, jumps and cost](#text-jumps-and-cost)
- [What it takes to build it into ph](#what-it-takes-to-build-it-into-ph)
- [What is weaker than the picture-aware versions](#what-is-weaker-than-the-picture-aware-versions)
- [What we did not try, and what is open](#what-we-did-not-try-and-what-is-open)

## Verdict

1. **We would build `rise`.** The strings of the top row come down into the window. They run along its foot and climb to the right, up to where the waves are. Each agent at work lights one more. A pane that has news gets light that climbs its own sides from its foot.
2. **It needs nothing from the picture.** No masks, no places, no opacity to know. The same shader ran over a dark picture, a loud picture and no picture.
3. **The contrast is close to the third iteration:** 1.4, 1.9 and 2.1 times the picture on low, medium and high in the worst spots. The third iteration had 1.3, 1.6 and 2.0, so medium is a little stronger now. `low` is the safe one if it is too much.
4. **It is far smaller:** about 90 lines of shader and 6 of Rust, against 215 lines plus a tool that reads the picture. All 20 panes stay.
5. **At rest nothing is sent.** 0 bytes in 20 s, measured on battery and with `motion=off`.

## See it

```sh
.github/adrs/001-agentic-multiplexer/research/spikes/looks-background-4/play.sh
```

It builds a copy of `ph` in `tmp/` and opens one window. Your `ph`, your config and your windows are not touched. Keys: `1` to `7` for the ideas, `0` for none, `l` for the level, `g` for what is behind it, `w` `b` `a` `y` `f` `x` `s` for the agents, `e` for the whole story by itself. They are listed when it starts, and switching is instant.

Start with `e`, then press `g` twice.

Without a window: `media/overview-plain.jpg` (every idea in every state), `media/overview-busy.jpg`, `media/sheet-rise-plain.jpg`, and the stories `media/rise-plain.mp4` and `media/tide-plain.mp4` (42 s each: quiet, 1 works, 3 work, one waits, it is answered, one is done, one fails, one waits in another tab). What `film.py` draws over the dark picture goes to `tmp/bg4/out/` and is not committed.

The clips are drawn off screen from what a real daemon sent. The `window-*.png` stills are from a real Ghostty window.

## What each state looks like

| State | In `rise` |
|---|---|
| Quiet | One faint string along the foot of the window, nearly still |
| Working | One string for each agent, up to five. They climb higher and swing more: 1 agent about two thirds up the right side, 3 agents to the tab line |
| Waiting | Amber climbs the sides of that pane to 60% in about a second, breathes for 6 s with the line, then holds |
| Done | Green goes up the pane once and drains in 1.6 s. A low green stays at its foot until you go there |
| Failed | Red fills the pane at once and sinks to a quarter in a second. It stays, also after you have looked, since `ph` does not remember that you did |
| News in another tab | The same light hangs down from that tab |

The colours are the theme's, the same amber, green and red as the lines, on the same clock as the waves. When the colours rest, it stands still and dims with the rest of the look.

## The ideas, ranked

| | Idea | Why there |
|---|---|---|
| 1 | `rise`: strings for the work, tide for the news | One motion for the whole window and one place for each piece of news. It is the only one where the two do not compete |
| 2 | `tide`: light climbs the sides of each pane | Clearest of all for where something happens, and it stays off the text. But work in other tabs does not show, and the window never moves as one |
| 3 | `strings`: strings for the news too | The nicest link to the waves. News as a string is too thin over a picture |
| 4 | `swell`: three slow surfaces rise from the foot | Best sense of how much goes on. The edge of a wave crosses the picture as a line, and amber turns to a dull rose on blue |
| 5 | `aurora`: curtains with fine rays | Pretty without a picture. Over one it only makes it look washed |
| 6 | `dots`: points on the corners of the cells | Very crisp and never on a letter. At a contrast you would accept one hardly sees it |
| 7 | `contours`: the lines of a map that drift | The rings round a waiting pane are good. The rest is busy, and lost over a picture with lines of its own |

One trick helps all of them: a wide soft light under the shape. It has no edge, so it adds almost no contrast, and the eye reads the state from it.

## Contrast

Measured as for the third iteration: how far lightness spreads within 1.5 cells, against the same spot without the light, for the 1% of spots that grew most, the worst of 11 moments of the story. `check.py tone` prints it. It leaves out spots near letters and lines, so the brightest part of the tide, right at the line, is not in these numbers.

| Times the picture's contrast: low / medium / high | The dark picture | The loud picture | Brightest over the dark picture, medium |
|---|---|---|---|
| Third iteration, for comparison | 1.3 / 1.6 / 2.0 | | 47 |
| **`rise`** | 1.4 / 1.9 / 2.1 | 1.5 / 2.1 / 2.4 | 51 |
| `tide` | 1.3 / 1.6 / 1.9 | 1.4 / 1.8 / 2.1 | 44 |
| `strings` | 1.4 / 1.9 / 2.3 | 1.6 / 2.3 / 2.8 | 53 |
| `swell` | 1.4 / 2.0 / 2.2 | 1.6 / 2.2 / 2.5 | 54 |
| `aurora` | 1.5 / 1.9 / 2.1 | 1.6 / 2.0 / 2.2 | 54 |
| `dots` | 1.4 / 1.9 / 2.2 | 1.3 / 1.8 / 2.0 | 48 |
| `contours` | 1.3 / 1.8 / 2.0 | 1.3 / 1.7 / 1.9 | 48 |

Over no picture that ratio means nothing, so there the number to read is the brightest: `rise` reaches 17, 29 and 35 of 255 on low, medium and high, where the dark picture has 36.

## Text, jumps and cost

**Text.** Letters are not touched: light is only added where there is none, and it drops by three quarters round them. The median contrast of letters over the dark picture goes from 9.24 to 9.17 on medium, over black from 10.78 to 10.60. The worst 1% does not change. This was measured before two last small changes to the brightness of one string and to how news fades in.

**Jumps.** The most a spot of 4 x 4 pixels changes in 33 ms, of 255: `rise` has 2 when all is quiet, 11 to 18 when agents start or ask, and up to 29 when one is answered or done. The third iteration had 9 at most, so ours is quicker. Done is meant to be: it goes up a pane in half a second. Part of ours is the light that runs round a working pane, which was there before and is counted where it crosses this one. The first try had 43, when news in another tab came in at once; now it takes a third of a second.

**GPU, off screen,** one picture at full speed: 0.13 ms for `phactory.glsl` today, 0.24 with `rise`, 0.19 to 0.25 for the others (3 agents at work, one waiting).

**In a real window,** share of the clock, 6 s each. Other agents were building on this machine, and the same row without the light gave 6.5% once and 27.7% once, so the GPU column is rough.

| | CPU | GPU without | GPU with `rise` |
|---|---|---|---|
| At rest | 0.5% | 1.5% | 2.1% |
| You are active, all quiet | 8.3% | 6.5 to 27.7% | 11.8 to 16.8% |
| 3 agents work | 15 to 16% | 31.8 to 41.2% | 41.8 to 42.6% |

So: no CPU that we can see, and up to about 10 points of GPU while something moves, like the third iteration. It never makes the window draw more often than it does today, because it has no clock of its own.

`make bench` was not run. The idle check here is our own (`cost.py rest`): 0 bytes and 0.00 s of CPU in the daemon over 20 s, with and without the light.

## What it takes to build it into ph

- **Setting:** one, `ph look ground=off|low|medium|high`, off by default. The other ideas go.
- **Numbers:** no new entry. Everything it needs is already sent: the boxes and states of the panes and tabs with their times, how many work, the clock of the waves. The level fits in the 4 bits of entry 15 that are still 0. In this spike it sits in entry 7, because we switch between seven ideas.
- **Layout number:** 8 becomes 9, since those 4 bits get a meaning. `docs/protocol.md` section 10 changes by one line.
- **Shader:** about 90 lines in `shader/phactory.glsl` (`gStrings`, `gTide`, `stand`, `lettersAt`, `ground`) and one line in `mainImage`. It has to be in ours and not a shader before it, because ours paints the cells of the border black.
- **Daemon:** about 6 lines in `src/fx.rs`. Counts and states take 1.2 s to ease and not 0.35 and 0.2, or half a window would jump. The waves at the top right ease slower with it.
- **Workflows:** in the patched copy 138 of 149 pass. One of the 11, `l14`, passes with a window 4 rows taller, because `ph look` prints more lines. The other 10 (`a02` to `a06`, `s02` to `s06`, banners and setup) fail in the same way in an unpatched copy of `main` made the same way, so they come from running outside a checkout and not from this change. Clippy is clean. `l01` will want layout 9, and the change needs one workflow of its own for the setting and its 4 bits.
- We guess two to three hours of agent work with its workflow and docs.

## What is weaker than the picture-aware versions

- **The light lies over the picture and is not in it.** The third iteration lit the lines of the picture itself. That looked as if it belonged there, and this does not.
- **Work is quieter over the dark picture.** The strings are easy to see on black. Over the picture, one or three agents is hard to tell at medium within a second. The marks on the tabs still count.
- **Amber mixes with what is behind it.** Near the line it is amber. Further in, over blue, it goes towards rose, since we only add light.
- **Behind a pane full of text there is little of it,** only at the sides and in empty rows.

## What we did not try, and what is open

- **Nobody has sat in front of it.** We looked at stills and frames of clips, never at the motion for minutes.
- `play.sh` was built and its window code ran through `cost.py`, but its keys were not pressed: it only starts from a terminal of yours, and it comes to the front.
- **Not looked at:** the sidebar, the overview, a zoomed pane that floats, panes that move, a tab switch, more than 3 panes, `pad=1` and `2`, the themes `three` and `ice`, and other shaders under it (key `o`).
- When you visit a tab with news, the light under it goes at once and does not fade.
- Currents that drift towards the waiting pane are not here as an idea of their own. The rings of `contours` come nearest.
- Light in the gaps between panes: there is one cell at most, so all of this lives inside the panes.

**Decision for you:** `rise` at medium, or another idea or level after you have tried it.

## Files

`ground.glsl` (all seven ideas), `patch.py` (puts them into a copy of ph), `play.sh` and `play.py`, `film.py` (log, sheets, clips), `check.py` (tone, text, steps, gpu), `cost.py` (window, rest), `bench.py` and `window.py` (shared).
