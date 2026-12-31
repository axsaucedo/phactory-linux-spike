# Hidden sessions as built

For your review. This is the first slice of `hidden-sessions-walkthrough.md`, on the branch `feat/sessions-can-be-hidden`. It is not merged and not in your ph.

**What is not done or not seen:**

- The phantom hides nothing by itself. That comes after your review.
- **Nobody has seen it in a real Ghostty.** The tab of a visit was drawn once off screen through the shader: it stands out as any tab in front, with a dot for the number.
- **`make shader-check` fails,** at an icon of a heading that the sidebar has not had any more. The checks after it did not run.
- The bench and the battery did not run.
- The overview by project is still there beside the one by tab. The walk-through would drop it. That is a change of its own, and Tab goes between the two as before.
- A visit is always a tab. A popup for it is not built.

**The screens** are captured as text from a ph of its own with stand-in sessions, in a window of 88 columns with a sidebar of 20. Repeated rows are cut. The names, questions and times are made up, and the stand-ins show their own few words where the drawings had a talk.

## Step 1. You start ph

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ +  New           ││>                                                                 │
│ @  Automations   ││                                                                  │
│ #  Projects      ││                                                                  │
│ ──────────────── ││                                                                  │
│                  ││                                                                  │
│ Nothing waits    ││                                                                  │
│ for you.         ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 4 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
```

As drawn. The phantom is not open here, so 3 are idle and not 4.

## Step 2. `C-a w`, the overview

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ + ╭─ overview ──────────────────────────────────────────────────────────────────╮    │
│ @ │ /  search                       │ claude  …tmp/runner/cap-2-qtffbwn/phactory│    │
│ # │                                 │ ✻ idle · now                              │    │
│ ──│ 1 phactory                   ▾  │                                           │    │
│   │▌ ✻ phactory                     │ agent s-guide ready                       │    │
│ No│▌   round 3, ends at the ADRs    │ >                                         │    │
│ fo│                                 │                                           │    │
│   │ 2 shop                       ▾  │                                           │    │
│   │  ✻ shop                         │                                           │    │
│   │    the basket, ends at tests    │                                           │    │
│   │    green                        │                                           │    │
│   │                                 │                                           │    │
│   │ hidden                       ▾  │                                           │    │
│   │  engine-2d                      │                                           │    │
│   │   ✻ 2D engine                   │                                           │    │
│   │     round 3, ends at a          │                                           │    │
│   │     playable level              │                                           │    │
│   │     ✻ sound                     │                                           │    │
│   │       the mixer, ends at tests  │                                           │    │
│   │       green                     │                                           │    │
│ ──│     ✻ water                     │                                           │    │
│ 5 │       water, ends at 60 frames  │                                           │    │
│ 4 │ ↓  2 more below                 │                                           │    │
│ = ╰─────────────────────────────────────────────────────────────────────────────╯    │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
```

Different: under `hidden` stands the project, and each worker under the session that opened it, in place of `← 2D engine`. You asked for some structure. The window here is lower than the drawing, so harness and deps-check are below the edge, and the list says so.

## Step 3. A hidden worker asks

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ +  New           ││>                                                                 │
│ @  Automations   ││                                                                  │
│ #  Projects      ││                                                                  │
│ ──────────────── ││                                                                  │
│ HOLDS UP       1 ││                                                                  │
│ ✻ sound       2m ││                                                                  │
│  Keep the old    ││                                                                  │
│  mixer as a      ││                                                                  │
│  fallback, or d… ││                                                                  │
│                  ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water       3m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 3 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                              ▲ 1 needs you   ● 1 done
```

As drawn. The notifications are not in this capture: the workflow `hd03` checks that the question makes one and the end none. A row that is selected has one line more:

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ +  New           ││>                                                                 │
│ @  Automations   ││                                                                  │
│ #  Projects      ││                                                                  │
│ ──────────────── ││                                                                  │
│ HOLDS UP       1 ││                                                                  │
│▌✻ sound       3m ││                                                                  │
│▌ hidden, of 2D   ││                                                                  │
│▌ engine          ││                                                                  │
│▌ Keep the old    ││                                                                  │
│▌ mixer as a      ││                                                                  │
│▌ fallback, or    ││                                                                  │
│▌ drop it?        ││                                                                  │
│                  ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water       4m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 3 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                              ▲ 1 needs you   ● 1 done
```

The overview at that moment, with the whole heading above your tabs. The order under it stays, so `sound` is selected and not first:

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ + ╭─ overview ──────────────────────────────────────────────────────────────────╮    │
│ @ │ /  search                       │ claude  ~/code/engine-2d                  │    │
│ # │                                 │ ✻ working · 4m                            │    │
│ ──│ hidden                       ▾  │ Keep the old mixer as a fallback, or drop │    │
│ HO│  engine-2d                      │ it?                                       │    │
│ ✻ │   ✻ 2D engine               4m  │                                           │    │
│  K│     round 3, ends at a          │ agent s-sound ready                       │    │
│  m│     playable level              │ > work                                    │    │
│  f│▌    ✻ sound                 4m  │ working...                                │    │
│   │▌      the mixer, ends at tests  │ needs Keep the old mixer as a fallback, or│    │
│ TO│▌      green                     │                                           │    │
│ ✻ │▌      Keep the old mixer as a   │                                           │    │
│  6│▌      fallback, or drop it?     │                                           │    │
│  t│     ✻ water                 4m  │                                           │    │
│   │       water, ends at 60 frames  │                                           │    │
│   │       60 frames on the test     │                                           │    │
│   │       level                     │                                           │    │
│   │  harness                        │                                           │    │
│   │   ✻ harness                 4m  │                                           │    │
│   │     the wrapper, ends at a      │                                           │    │
│ ──│     trial                       │                                           │    │
│ 5 │  deps-check                     │                                           │    │
│ 3 │ ↓  5 more below                 │                                           │    │
│ = ╰─────────────────────────────────────────────────────────────────────────────╯    │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                              ▲ 1 needs you   ● 1 done
```

## Step 4. You press Enter on its row

```
 φactory   1 phactory ✻    2 shop ✻    · sound ✻
╭─ overview ───────╮╭─ (•ᴗ•) ✻ working · claude · Keep the old mixer as a fallback,… ──╮
│ /  search        ││agent s-sound ready                                               │
│ +  New           ││> work                                                            │
│ @  Automations   ││working...                                                        │
│ #  Projects      ││needs Keep the old mixer as a fallback, or drop it?               │
│ ──────────────── ││                                                                  │
│ HOLDS UP       1 ││                                                                  │
│ ✻ sound       3m ││                                                                  │
│  Keep the old    ││                                                                  │
│  mixer as a      ││                                                                  │
│  fallback, or d… ││                                                                  │
│                  ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water       4m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 3 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                              ▲ 1 needs you   ● 1 done
```

As drawn. The tab has the name that the row had, since workers have the folder of their session as the name of their tab.

## Step 5. You leave with `C-a o`

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ +  New           ││>                                                                 │
│ @  Automations   ││                                                                  │
│ #  Projects      ││                                                                  │
│ ──────────────── ││                                                                  │
│ HOLDS UP       1 ││                                                                  │
│ ✻ sound       3m ││                                                                  │
│  Keep the old    ││                                                                  │
│  mixer as a      ││                                                                  │
│  fallback, or d… ││                                                                  │
│                  ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water       4m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 3 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
 sound is hidden again · C-a O goes back to it                ▲ 1 needs you   ● 1 done
```

Different: it says `C-a O`, since you left with `C-a o`, which would lead one further back. If you leave in any other way it says `C-a o`. The question of `sound` is still there, since here nobody answered it.

## Step 6. `C-a f` finds it

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ + ╭─ find ──────────────────────────────────────────────────────────────────────╮    │
│ @ │find> engine                                                             1/1 │    │
│ # │──────────────────────────────────────────────────────────────────────────── │    │
│ ──│  first type @ agents (project=… harness=…) · / files · ! what waited · > ·· │    │
│ HO│  enter tab · ^s right · ^i below · ^o here                                  │    │
│ ✻ │  ^t projects · ^r this project · ^e agents' own too                         │    │
│  K│▌  ✻ 2D engine  engine-2d · hidden · 4m                                      │    │
│  m│                                                                             │    │
│  f│                                                                             │    │
│   │                                                                             │    │
│ TO│                                                                             │    │
│ ✻ │                                                                             │    │
│  6│─────────────────────────────────────────────────────────────────────────────│    │
│  t│2D engine                                                                    │    │
│   │claude working 4m                                                            │    │
│   │                                                                             │    │
│   │agent s-engine ready                                                         │    │
│   │> work                                                                       │    │
│   │working...                                                                   │    │
│   │                                                                             │    │
│ ──│                                                                             │    │
│ 5 │                                                                             │    │
│ 3 │                                                                             │    │
│ = ╰─────────────────────────────────────────────────────────────────────────────╯    │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                              ▲ 1 needs you   ● 1 done
```

As drawn. The stand-ins have no past sessions, so there is one row.

## Step 7. You hide one with `C-a b`

```
 φactory   1 phactory ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ +  New           ││>                                                                 │
│ @  Automations   ││                                                                  │
│ #  Projects      ││                                                                  │
│ ──────────────── ││                                                                  │
│ HOLDS UP       1 ││                                                                  │
│ ✻ sound       3m ││                                                                  │
│  Keep the old    ││                                                                  │
│  mixer as a      ││                                                                  │
│  fallback, or d… ││                                                                  │
│                  ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water       4m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 6 hidden         ││                                                                  │
│ 3 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
 shop is hidden · C-a o goes back to it                       ▲ 1 needs you   ● 1 done
```

As drawn. `C-a b` hides the whole tab. `ph hide` hides the session that you name, and what else is in its tab stays. To keep a hidden one: `C-a !` while you visit it, `m` in the overview, or `ph show`. The last tab cannot be hidden, unless the phantom is open: then you are with it.

## Step 8. `C-a N` and `C-a x`

`C-a N` goes to the question of `sound` first, though `water` has waited longer:

```
 φactory   1 phactory ✻    · sound ✻
╭─ overview ───────╮╭─ (•ᴗ•) ✻ working · claude · Keep the old mixer as a fallback,… ──╮
│ /  search        ││agent s-sound ready                                               │
│ +  New           ││> work                                                            │
│ @  Automations   ││working...                                                        │
│ #  Projects      ││needs Keep the old mixer as a fallback, or drop it?               │
│ ──────────────── ││                                                                  │
│ HOLDS UP       1 ││                                                                  │
│ ✻ sound       3m ││                                                                  │
│  Keep the old    ││                                                                  │
│  mixer as a      ││                                                                  │
│  fallback, or d… ││                                                                  │
│                  ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water       4m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 6 hidden         ││                                                                  │
│ 3 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
 shop is hidden · C-a o goes back to it                       ▲ 1 needs you   ● 1 done
```

Then `C-a x`:

```
 φactory   1 phactory ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││agent s-guide ready                                               │
│ +  New           ││>                                                                 │
│ @  Automations   ││                                                                  │
│ #  Projects      ││                                                                  │
│ ──────────────── ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water       4m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 2 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
 sound has ended, its work was cut · C-a f finds it again                     ● 1 done
```

As drawn. After `C-a x` you are where you were before, and not in the next hidden one. A session in a tab still ends without a word.

## Step 9. After a restart

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││resumed s-guide                                                   │
│ +  New           ││>                                                                 │
│ @  Automations   ││                                                                  │
│ #  Projects      ││                                                                  │
│ ──────────────── ││                                                                  │
│ BROKE OFF      2 ││                                                                  │
│ ✻ 2D engine   1m ││                                                                  │
│  ph stopped or   ││                                                                  │
│  was killed,     ││                                                                  │
│  work was runni… ││                                                                  │
│ ✻ deps-check  1m ││                                                                  │
│  ph stopped or   ││                                                                  │
│  was killed,     ││                                                                  │
│  work was runni… ││                                                                  │
│                  ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water      now ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 4 hidden         ││                                                                  │
│ 0 work, 6 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                                  ✕ 2 error   ● 1 done
, 12 failed in 5.9 s
ine was busy when this began, with 2.0 programs for each processor: its times are not comparable.
```

As drawn, with 2 cut off where the drawing had 3. shop has its tab again and `sound` had ended, so 4 are hidden. If you were visiting one when ph stopped, you are there again.

## What you may want to change

- **A worker in another repository** stands under its session, and so under that one's project.
- **`C-a N` and the first row of `C-a w` have the order of the sidebar for all sessions,** hidden or not: questions, then broken off, then to read.
- **`C-a b` was free in ph,** but a plugin that uses `b` loses it. None of those in this repository does.
- **`ph show`** already meant a past session. It still does with the id of one, and with the name of a pane it gives that a tab.
