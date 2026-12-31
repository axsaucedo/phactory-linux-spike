# Spike: scroll the tab row, as in a browser

## Part three: what is to be merged

2026-12-25, after he tried it. "I also dont like the ellipsis becoming too short, maybe we allow them to be longer", and of 8 letters: "yes this sounds reasonable". This part counts where it differs from the two below.

**The rule:** names get shorter to 8 characters at least, the ellipsis among them, with every tab in view while that fits; from the first tab that would not fit like that, the row scrolls by whole tabs.

One agent in each tab, 169 columns, no name longer than 8, so all are whole:

| Tabs | In view at rest | Mark |
|---|---|---|
| 9 to 11 | all | none |
| 12 | 11 | `1›` |
| 13 | 11 | `2›` |
| 14 | 11 | `3›` |
| 15 | 11 | `4›` |
| 16 | 11 | `5›` |
| 17 | 11 | `6›` |
| 18 | 11 | `7›` |
| 19 | 11 | `8›` |
| 20 | 11 | `9›` |

It replaces what he decided that morning, every tab's number in view. `adrs/client.md` says so. The code is that of part two with one constant changed, so its lines, state and guards hold, but for this: `o31` now checks that a scroll is one picture and that a hidden tab that waits stays lit while the lights rest.

**Checks**, with `origin/main` of 2026-12-25 merged in (62304d0: lights that rest, the leaner shader, the reader's fix):

- `make lint` passes. `make test`: 252 of 252. A run just before, on a busier machine, had `q11-quick-shell` late by its 10 s; it then passed 5 of 5 alone. It has nothing of the tab row in it.
- `make shader-check`: all 188 pass.
- At 169 columns with 20 tabs: one tab further is 1 picture, a swipe of 24 reports in 0.4 s is 4, and at rest it is 0. The mark over a hidden tab that waits has as many amber pixels at rest as awake (169).
- `make bench`: 14 of 15 at a load of 26 to 49. The wheel through a pane's history misses, 0.21 times tmux where 0.18 is allowed, as on main.
- Not seen: his trackpad over the row in a real window as a measurement, and two windows of different widths. Not run: `make battery`.

## Part two: the smaller form, built to be tried

2026-12-25, later. The owner: "yes i'd say (2) is closer to the chrome/firefox behaviour. Let's keep the spike and i want to test in a dev server to see how this would feel / look like. and then i want to see what the overhead complexity of adding it would be." This part is what the branch does now. Part one, below, is the sketch he read. Where they differ (8 letters, the glide, the runner's patch, a click on a mark), this part counts.

### The rule

Names get shorter as today, down to 3 characters, and every tab is in view as long as they fit like that; from the first tab that would not fit, the row scrolls by whole tabs and the names stay at 3.

One agent in each tab, 169 columns, run with the real daemon:

| Tabs | Longest name | In view | Before |
|---|---|---|---|
| 11 | whole | 11 | the same |
| 12 | 7: `phacto…` | 12 | the same |
| 13 | 5: `phac…` | 13 | the same |
| 14 | 4: `pha…` | 14 | the same |
| 15 | 3: `ph…` | 15 | the same |
| 16 | 3 | 15, and `1›` | the 16th cut at the edge |
| 17 | 3 | 15, and `2›` | the 17th not drawn |
| 18 | 3 | 15, and `3›` | 2 not drawn |
| 19 | 3 | 15, and `4›` | 3 not drawn |
| 20 | 3 | 15, and `5›` | 4 not drawn |

Before, nothing said that tabs were missing. The number is one constant, `NAME_LEAST`. At 5 names read as `phac…` and the row scrolls from 14 tabs on. At 8 it is the sketch of part one.

### What he sees with 18 tabs

`row-smaller-form.png`, through the shader, off screen: at rest, the last tab waits, scrolled to the end, the last tab in front, after `C-a`, back at the start, tab 1 in front.

- Swipe sideways or turn the wheel over the row: it goes by whole tabs, and the tab he is in stays. `TAB_TURN` says how far the fingers go for a tab. It is a guess that wants his fingers.
- Click `3›` or `‹3`: a page that way.
- `M-1`, `C-a n`, the sidebar: the tab he goes to comes into view.
- **Tabs 17 and 18 look plainer than the others.** The shader is told of 16 tabs, so cells draw the rest: no line under them, and a filled tile when one is in front. That is so today too, only that at his width they were never drawn. To tell the shader of the 16 that are in the row needs one more number and a new version of the table. Not built. With 16 tabs all of it is the shader's.

### What it costs

| | Added | Removed |
|---|---|---|
| `src/draw.rs`: which tabs are in the row, the marks | 62 | 11 |
| `src/core/keys.rs`: the wheel, the click on a mark | 29 | 2 |
| `src/core.rs`: the state | 18 | 0 |
| `src/core/render.rs` | 14 | 3 |
| `src/fx.rs`: the step | 6 | 1 |
| **`src/` in all** | **129** | **17** |
| `shader/phactory.glsl` | 5 | 3 |
| the runner | 4 | 1 |

**New state:** one struct, `TabRow`, with 6 fields: the first tab in the row, the one after the last, the page he asked for, whether he has just scrolled it, the wheel's reports since the last tab, and what was in front when it was last brought into view. None of it is saved. After a restart the row starts where the tab in front is in view.

**One for the session, not for each window.** ph makes one frame for all windows, in the size of the one that came or changed last, and a smaller window shows its part of it. The row is in that frame. So two windows scroll together, and in a narrower one the right end of the row with its `3›` is cut off, as the panes are. One for each window would need a frame for each.

**What it touches, and what guards it:**

| Behaviour | What could go wrong | Guard |
|---|---|---|
| Click on a tab | another tab than the one under the pointer, after a scroll | `o30`: three clicks after a scroll. A click in the few ms before the new picture is not covered |
| Click on a mark | goes to a tab | `o30` |
| The tab in front | stays out of view after a key, a command, a new or a moved tab | `o30` |
| A tab that waits | is out of view and nothing says so | `o30`, both ends |
| Icons of the numbers | a wrong number over a count | pictures only: 18 tabs at 169 columns, 20 at 60. No check in the suite |
| Numbers lit after `C-a` | the count lights up as if it were a key | pictures only |
| Sparks from a clicked tab | in the wrong place | `tools/shadercheck.py`, but not for a scrolled row |
| Names, the φ, 15 tabs | get shorter otherwise than before | `l19`, all its old lines unchanged |
| Two windows | see above | `o30` has two of one size; of two sizes nothing is checked |
| `C-a 1` to `9`, the sidebar, the status line and its `dev` | not touched | as before |

**The two test rules.** `l19` passed as it was. It keeps every line, and has new ones for 18 tabs that do not fit. The runner's check after each step was: row 0 is the logo and then `1 `. It is: the logo and then `1 `, or `‹N` and then tab N+1. A row that begins anywhere else still fails, and so does a wrong count.

**The merge.** The three lines in `Fx::update_tabs`, one word below them, and the field `Scene::row_from` are all there is in `src/fx.rs`. A trial merge with `perf/fewer-pictures` had no conflict, built, and passed `o30`, `l19` and that branch's `l4*`.

### Is it worth it?

Yes, at this size, but for the smaller reason. The 16th tab and those after it vanish today, and one that waits there is silent. The marks and bringing the tab in front into view fix that, and they are about two thirds of the lines. The wheel is the other third, and it is the part that he may use seldom: it moves the row by 1 to 5 tabs at the numbers he has. If it does not feel right, drop `turn_row` (about 20 lines) and keep the rest. What it does not do is make `ph…` readable. For that `NAME_LEAST` has to go up, and he gives up seeing all 15.

### Checks

- `make lint` passes. `make test`: 246 of 246, with the runner of this branch.
- `tools/shadercheck.py`: 189 of 189.
- One tab further by the wheel is 1 picture, and a swipe of 24 reports in 0.4 s is 3. At rest it is 0.
- `make bench` misses one of 15: the wheel through a pane's history is 0.20 times tmux, where the baseline allows 0.18. The build from before this branch, run right before on the same machine, misses the same one with the same 0.20 (0.62 ms, and 0.60 with this branch). The machine was never quiet: a load of 11 to 18 in these runs. An earlier run at 89 missed one more and says nothing.
- Not run: `make battery`. Not seen: his trackpad over the row, a real Ghostty window, two windows of different widths.

---

## Part one: the sketch

2026-12-25, branch `spike/tab-scroll`, Claude Opus 5.6. The question, in the owner's words: "run a spike to see how doable it would be to make it similar to chrome/firefox on tabs where if i scroll horiz on the tabs i would scroll back and forth."

## Recommendation

Build it as sketched, with one small change of the shader. It is about 105 lines in `src/`, it runs, and Ghostty already sends what it needs. It replaces names of two letters (`ph…`, five times over) with whole names, at the price that 4 of 15 tabs are out of view, counted at the end of the row. It also closes a hole that is there today: from the 16th or 17th tab on, tabs fall off the end without a sign, also one that waits for you. Scroll by whole tabs, for sideways and up and down alike, and let the wheel step and not glide.

It undoes a rule that the owner set today (every tab's number in view), so it is his to say.

## 1. Does ph get what it needs?

Yes. "Read" is Ghostty's source at tag v1.4.0, the version installed. "Seen" is what ran.

- **Read:** sideways movement is sent as button 66 (fingers to the right, with natural scrolling: earlier tabs) and 67 (later tabs), as soon as a program has the mouse. No modifier is needed. On a trackpad it is one report for each column of a cell that the fingers go, at double speed (`scrollCallback` in `src/Surface.zig`, `scrollWheel` in `SurfaceView_AppKit.swift`). Momentum is more of the same.
- **Read:** shift does not stop it. It only adds 4 to the button (70, 71).
- **Read, a trap:** a mouse without a trackpad's precision has its sideways ticks rounded to whole ones and not multiplied by 3 as up and down is. Ghostty's own comment says that a slow click on a Mac is 0.1 tick, so a slow shift+wheel would send nothing. That macOS turns shift+wheel sideways is general knowledge, not checked here.
- **Seen earlier:** our notes of 2026-12-22 have 66 and 67 from a real Ghostty 1.4.0 window, with a scripted swipe (`kb/concepts/input.md`).
- **Seen now:** ph's parser keeps 66 and 67. Today `Core::mouse` drops every wheel report over the tab row. With the sketch the same bytes through the real client scroll the row (`o30-tab-row-scrolls.wf`).
- **Not seen:** his fingers on his trackpad over the row.

### The one-minute check

In any pane of ph, or in a plain Ghostty window. It prints what a program with the mouse is sent. Swipe sideways over it, then up and down. `ctrl+c` ends it.

```sh
sh -c 'trap : INT; s=$(stty -g); stty -icanon -echo; printf "\033[?1000h\033[?1006h"; cat -uv; printf "\033[?1000l\033[?1006l"; stty "$s"; echo'
```

`^[[<66;…M` and `^[[<67;…M` are sideways, `<64` and `<65` are up and down. The row gets the same reports, since ph asks Ghostty for the mouse in the same way. The command was tried in a terminal of our own with made-up reports, and it put the mouse and the terminal back.

## 2. What the row does

At 169 columns with 15 tabs, one agent each (`>` stands for its logo). Copied from a run, blanks shortened.

```
today    φ   1 ga… >   2 la… >   3 sea >   4 fa… >   5 ph… >   6 ph… >   7 ph… >   8 au… > ...   15 ph… >
at rest  φ   1 garden >   2 lantern >   3 sea >   4 factory >   5 phactory > ...   11 notes >           4›
scrolled φ  ‹2    3 sea >   4 factory >   5 phactory > ...   12 phactory >   13 lantern >               2›
blocked  φ   1 garden >   2 lantern >   3 sea > ...   11 notes >                                       [4›]  amber: one of the 4 waits
at its end φ  ‹4    5 phactory >   6 phactory > ...   14 deploy >   15 phactory >
```

`row.png` is the same through the shader, off screen: from the top today, at rest, a blocked tab out of view at the right, scrolled by two, half way through a glide, and at its end. The left and right ends of the row are side by side.

- **Names** get shorter down to 8 letters, and then the row scrolls. 8 is the length of `phactory`, so that name is not cut. Firefox does it like that: tabs shrink to a least width and then scroll.
- **By whole tabs, not by cells.** A click, the icon of a number and the shader all need a tab to be whole. The shader gives up on the whole row if a tab goes past the window, and a place left of 0 cannot be told to it.
- **Six columns of the fingers' way are one tab**, and a row up or down counts as two. So one notch of a wheel, three reports, is one tab. One tab for each report would run through 15 tabs with a flick. Six is a guess to feel and change (`TAB_TURN`).
- **The tab in front stays**, as in a browser. It comes into view whenever another one is in front (key, click, sidebar, `ph focus`), a tab opens or closes, or the window changes.
- **Marks.** `‹3` and `4›` say how many are further on, in the colour of the one there that needs him most. The φ stays. A click on a mark does nothing. It could go one tab further; not built.

Rejected, though simpler: the wheel over the row changes the tab in front, as in tmux. It is five lines and no state, but it is not what he asked for, and a swipe would run through his agents and mark them as seen.

## 3. What else moves

The shader gets, for each of the first 16 tabs, its first column and width now and before, its state and its marks, and the same place for the tab in front.

- **Only other numbers, for most of it.** Tabs in view are sent as today. One out of view is sent with the place of the mark at its side and no logos. Then the line rises over the mark when the tab in front is there, and the mark has its light in the state's colour.
- **One thing needs the shader.** It draws the icon of number N on the Nth tab, so also in the mark. At the left that is right by luck, since the last hidden tab's number is the count, up to 9. With 10 or more hidden at the left, or when one of tabs 1 to 9 is hidden at the right (a narrow window), it draws a wrong number over the count. The fix is a bit that says "this is a mark": bit 7 of a tab's third entry is free. No icon there, and `digit` back to 0 when a later tab covers the cell. About three lines, a new version, and a line in `docs/protocol.md`. Not made here, since another worker is in those files.
- **Prefix and sparks.** The lit numbers go with the tabs, and hidden ones are not lit. Sparks start at the tab he clicked, which is in view.
- **More than 16 tabs.** Those past the 16th are drawn in cells as today, scrolled as well. Not run with the shader.
- **Glide or step.** The sketch glides, because `fx` slides any tab whose place changed. Counted at his width: one tab further is 24 pictures with the glide and 1 without; a swipe of 24 reports in 0.4 s is 69 against 4. At rest it is 0 either way. In the middle of a glide a tab that comes out of a mark shows its number twice (`row.png`, the fifth row). So the wheel should step: the row then follows the fingers, and it costs next to nothing. That needs one more field in `fx::Scene`, as `dragging` has it for a divider.

## 4. Is it the right fix?

One agent in each tab, 169 columns, names of up to 8 letters. From `tab_width`; the rows for 11, 13, 15 and 17 were also run with today's build and with the sketch for 15.

| Tabs | Today | Scrolling |
|---|---|---|
| to 11 | whole names | the same |
| 12 | 7 letters: `phacto…` | 11 in view |
| 13 | 5: `phac…` | 11 |
| 14 | 4: `pha…` | 11 |
| 15 | 3: `ph…`, `ga…` | 11 |
| 16 | does not fit: the last one is cut | 11 |
| 17 | the 17th is not there, and nothing says so, also when it is blocked | 11 |

So names go bad at 13 and are gone at 15. More agents in a tab, or longer names, bring that forward.

- **What scrolling buys:** whole names, a sign for what is out of view, and a click on any tab. Up to 15 tabs today's row has one thing that this one has not: every number at a glance.
- **What it does not buy:** a faster way to tab 12. For that the sidebar (every tab, always), `C-a w` with a number, `C-a /` and ctrl+Tab are there, and better. Someone who has the sidebar open loses little with either row.
- **Up and down too? Yes, both.** It is the same code. Every mouse has it, and shift+wheel may send nothing (above). Over the row a wheel does nothing today, so nothing is taken away.
- **The smaller form**, if he wants all numbers in view: keep names down to 3 letters and scroll only past that. It is the same code with `NAME_LEAST` at 3. It only fixes the 16th tab and up.

## 5. Size and risk

`src/`: 105 lines added and 15 removed in `draw.rs`, `core/render.rs`, `core/keys.rs` and `core.rs`. To finish: about 3 lines of shader, the step in `fx.rs`, `adrs/client.md`, `adrs/features.md`, `docs/protocol.md`.

**Rules that would be restated, all his to say:**

- `l19-logo-flow.wf`: names down to 3 letters at 25 and 23 columns, and with 15 tabs at 160 columns the first and the 15th in view. It fails on this branch and is left as it is.
- The runner checks after every step that row 0 begins with tab 1. Scrolled it begins with `‹3` and tab 4. `runner-invariant.patch` is the stricter form that knows both: after `‹N` has to come tab N+1. It is not applied. **Without it `o30` fails on this branch**, and so would any workflow with a scrolled row.

`d12` and `o10` pass as they are.

**What ran:** all 246 workflows with a runner that has the patch: 244 pass. `l19` fails as above. `g01` failed once and passed 3 of 3 alone; it is the one of card 66 that fails now and then. Clippy and the module graph pass. No battery, no bench.

**What could go wrong:**

- A click on the wrong tab after a scroll. Clicks use the places of the row as it was last drawn, and a tab out of view has none. `o30` scrolls, clicks three tabs by the columns they are drawn in, checks which is in front each time, and clicks both marks to see that nothing happens. A click in the few ms between a report and its picture can still land on the tab that was there before.
- A swipe that ends over the row goes on there with its momentum. It only scrolls the row.
- A very narrow window has room for one tab and its marks.

## Review card, as text

```
<review-card id="dec-tab-scroll">

### 71. Scroll the tabs, as in a browser

> Pick one. First swipe over a pane for a minute, so we know what your trackpad sends.

You asked how hard it is to scroll the tabs sideways. It is not: a sketch runs. At this width names stay whole up to 11 tabs. With 15 they are `ph…` and `ga…` today, and a 17th tab isn't shown at all, even when it waits for you.

With scrolling the names stay whole and 11 tabs are in view. `‹2` and `4›` at the ends say how many are further on, in amber if one of them waits. A swipe sideways or the wheel over the row moves it, and the tab you're in stays. The price: you no longer see all the numbers at once, which you asked for on 25 December.

#### How to check your trackpad

1. In a pane, run this, swipe sideways over it, and end it with ctrl+c:
   ```sh
   sh -c 'trap : INT; s=$(stty -g); stty -icanon -echo; printf "\033[?1000h\033[?1006h"; cat -uv; printf "\033[?1000l\033[?1006l"; stty "$s"; echo'
   ```
2. You should see `<66;` one way and `<67;` the other.

#### Your pick

- [scroll] Names stay whole and the row scrolls (Recommended). Two tests that state today's rule change with it
- [late] Names get as short as today, and the row scrolls only from about 16 tabs on
- [leave] Leave it. The sidebar shows every tab

</review-card>
```

## Files

`row.png`, `row-smaller-form.png` (part two), `shot.py` (makes that one off screen, from the top of the repository, with the packages of `make shader-check`: `python shot.py <ph> <columns> <tabs> <picture>`), and `tests/workflows/o30-tab-row-scrolls.wf`.
