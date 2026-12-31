# Hidden sessions, screen by screen

For your review before anything is built. You said of the map of menus: "let's make sure this is clear for review i want to go through this." 5 choices wait for you in part 4. The rest follows from them.

**The screens:** captured from today's ph with stand-in sessions, in a window of 88 columns with a sidebar of 20, then edited, with empty rows cut. **Nothing in them that concerns hiding exists yet.** Each step says what was drawn in. `✻` is the logo of Claude Code. The questions, times and what the sessions do are made up, and today's ph still calls the phantom `lead`.

**On this page:** [1. What hidden means](#1-what-hidden-means), [2. One morning](#2-one-morning), [3. Every place](#3-every-place), [4. Your 5 choices](#4-your-5-choices), [5. What it takes](#5-what-it-takes).

## 1. What hidden means

- A hidden session **has no tab** in the row and no number. Nothing else about it changes.
- It **still runs**, in ph, at the full size of your window.
- It **still asks.** Its question stands in the sidebar like any other.
- You can always **find it**: `C-a w`, `C-a f`, or its row in the sidebar.
- It **comes back hidden** after a restart, with its talk. Work that was running is cut, as for a session in a tab.

It is not a session in Claude's own background, which would go on without ph.

## 2. One morning

You have 2 sessions in tabs, phactory and shop. 5 are hidden: the 2D engine's main session, its workers `sound` and `water`, deps-check and harness.

### Step 1. You start ph

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││> where does the guide stand?                                     │
│ +  New           ││                                                                  │
│ @  Automations   ││  Part 2 is written. I am checking the 9 commands in it           │
│ #  Projects      ││  against ph, 6 are done.                                         │
│ ──────────────── ││                                                                  │
│                  ││>                                                                 │
│ Nothing waits    ││                                                                  │
│ for you.         ││                                                                  │
│                  ││                                                                  │
│                  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 4 work, 4 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
```

- **In tabs:** only what you put there. **Behind φ:** the phantom.
- **Hidden:** the 5 others, as one line at the bottom of the sidebar, `5 hidden`. Enter on it opens the overview.
- On the first day nothing is hidden. Your tabs stay until you, or the phantom with your word, hide them.

Drawn in: the line `5 hidden`, and the tab that held the 5 is taken out of the row.

### Step 2. `C-a w`, the overview

```
╭─ overview ──────────────────────────────────────────────────────────────────╮
│ /  search                       │ claude  ~/code/phactory                   │
│                                 │ ✻ idle · 3m                               │
│  ✻ phantom                  3m  │                                           │
│                                 │ > where does the guide stand?             │
│ 1 phactory                   ▾  │                                           │
│▌ ✻ phactory                 3m  │   Part 2 is written. I am checking the    │
│▌   round 3, ends at the ADRs    │   9 commands in it against ph, 6 are      │
│                                 │   done.                                   │
│ 2 shop                       ▾  │                                           │
│  ✻ shop                     3m  │ >                                         │
│    the basket, ends at tests    │                                           │
│    green                        │                                           │
│                                 │                                           │
│ hidden                       ▾  │                                           │
│  ✻ 2D engine · branch-clon… 3m  │                                           │
│    round 3, ends at a playable  │                                           │
│    level                        │                                           │
│  ✻ water ← 2D engine · bra… 3m  │                                           │
│    water, ends at 60 frames     │                                           │
│  ✻ harness · harness        3m  │                                           │
│    the wrapper, ends at a       │                                           │
│    trial                        │                                           │
│  ✻ sound ← 2D engine · bra… 3m  │                                           │
│    the mixer, ends at tests     │                                           │
│    green                        │                                           │
│  ✻ deps-check · deps-check  3m  │                                           │
│    the morning scan, ends at a  │                                           │
│    list                         │                                           │
╰─────────────────────────────────────────────────────────────────────────────╯
```

- **Hidden sessions stand under one heading, `hidden`, after your tabs.** The heading is the mark, so the rows need none.
- This is the overview by tab, which it has today beside the one by project (choice 2).
- `← 2D engine` says who started a worker. ph has that today.
- Enter on a row visits that session (step 4). Enter on the heading closes it to one line.
- **When one of them waits for you, the whole heading moves up,** above your tabs. Every heading does that today.

Drawn in: the heading had a tab's number, and the phantom its new name.

### Step 3. A hidden worker asks

`sound` needs a decision. You are typing in phactory, and nothing moves in front of you.

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││> where does the guide stand?                                     │
│ +  New           ││                                                                  │
│ @  Automations   ││  Part 2 is written. I am checking the 9 commands in it           │
│ #  Projects      ││  against ph, 6 are done.                                         │
│ ──────────────── ││                                                                  │
│ HOLDS UP       1 ││>                                                                 │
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
│ 4 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                              ▲ 1 needs you   ● 1 done
```

- **Sidebar:** its row, as for a session in a tab. Selected, the row also says `hidden, of 2D engine`.
- **Status line:** `1 needs you`. A hidden session counts only when it waits or has something to read.
- **Tab row:** nothing.
- **Notification:** after 6 seconds, as today. A click on it visits the session.

```
╭──────────────────────────────────────────────────────────╮
│ φ  sound · claude                                        │
│    (°□°) ▲ blocked                                       │
│    Keep the old mixer as a fallback, or drop it?         │
│                                             [ Go to it ] │
╰──────────────────────────────────────────────────────────╯
```

`water` has finished. It is under TO READ, and there was no banner for it (choice 4).

If your mandate lets the phantom say yes, it does, and the row goes without you.

Drawn in: `5 hidden`, and the notification, from the words that ph logged for it.

### Step 4. You press Enter on its row

```
 φactory   1 phactory ✻    2 shop ✻    · sound ✻
╭─ overview ───────╮╭─ (•ᴗ•) ✻ working · claude · Keep the old mixer as a fallback,… ──╮
│ /  search        ││> go on with the mixer                                            │
│ +  New           ││                                                                  │
│ @  Automations   ││  The new mixer plays all 12 tracks and its tests are green.      │
│ #  Projects      ││  The old one is still there, and nothing uses it.                │
│ ──────────────── ││                                                                  │
│ HOLDS UP       1 ││  Keep the old mixer as a fallback, or drop it?                   │
│ ✻ sound       4m ││                                                                  │
│  Keep the old    ││> drop it                                                         │
│  mixer as a      ││                                                                  │
│  fallback, or d… ││                                                                  │
│                  ││                                                                  │
│ TO READ        1 ││                                                                  │
│ ✻ water       5m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 4 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                              ▲ 1 needs you   ● 1 done
```

- The session **fills the window, as a tab does.** You see its whole talk and answer it there. The row goes when you have answered.
- **The tab row shows it at the end, lit, with a dot and no number.** It is there only while you visit, so you always see where you are.
- What you open beside it with `C-a s` stays with it, and is hidden with it.

Drawn in: the dot in place of a number.

### Step 5. You leave

There is nothing to put away. Go anywhere else: `C-a o` back to where you were, `C-a 1`, φ, or another row.

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││> where does the guide stand?                                     │
│ +  New           ││                                                                  │
│ @  Automations   ││  Part 2 is written. I am checking the 9 commands in it           │
│ #  Projects      ││  against ph, 6 are done.                                         │
│ ──────────────── ││                                                                  │
│ TO READ        1 ││>                                                                 │
│ ✻ water       5m ││                                                                  │
│  60 frames on    ││                                                                  │
│  the test level  ││                                                                  │
│                  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 5 hidden         ││                                                                  │
│ 4 work, 3 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
 sound is hidden again · C-a o goes back to it                                ● 1 done
```

- Its tab is gone from the row, and the sidebar still says `5 hidden`.
- **The status line says it for 3 seconds:** `sound is hidden again`.
- Opening the overview or the palette over it is not leaving.

Drawn in: `5 hidden` and the words at the bottom left.

### Step 6. `C-a f` finds it

You type `engine`.

```
╭─ find ──────────────────────────────────────────────────────────────────────╮
│find> engine                                                             4/4 │
│──────────────────────────────────────────────────────────────────────────── │
│  first type @ agents (project=… harness=…) · / files · ! what waited · > ·· │
│  enter tab · ^s right · ^i below · ^o here                                  │
│  ^t projects · ^r this project · ^e agents' own too                         │
│▌  ✻ 2D engine  engine-2d · hidden · 9m                                      │
│   ✻ engine round 2, the renderer  engine-2d · 2d                            │
│   ✻ deploy the engine docs to the cluster  docs · 3d                        │
│   ✻ compare three 2D engines  engine-2d · 5d                                │
│─────────────────────────────────────────────────────────────────────────────│
│2D engine                                                                    │
│claude working 9m                                                            │
│                                                                             │
│> go on with round 3                                                         │
│                                                                             │
│  sound works on the mixer, water has 60 frames.                             │
│                                                                             │
│                                                                             │
╰─────────────────────────────────────────────────────────────────────────────╯
```

- **The first is hidden and runs.** `hidden` stands where the tab's number would be. Enter visits it. It is never started a second time.
- **The others are stopped.** They have an age in days and no place. Enter resumes one in a new tab, as today.

Drawn in: `hidden` in place of `tab 3`.

### Step 7. You hide one, and keep one

**To hide what is in front of you: `C-a b`,** for "in the back". You are then where you were before. Here shop was in front:

```
 φactory   1 phactory ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││> where does the guide stand?                                     │
│ +  New           ││                                                                  │
│ @  Automations   ││  Part 2 is written. I am checking the 9 commands in it           │
│ #  Projects      ││  against ph, 6 are done.                                         │
│ ──────────────── ││                                                                  │
│                  ││>                                                                 │
│ Nothing waits    ││                                                                  │
│ for you.         ││                                                                  │
│                  ││                                                                  │
│                  ││                                                                  │
│                  ││                                                                  │
│ ──────────────── ││                                                                  │
│ 6 hidden         ││                                                                  │
│ 4 work, 4 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
 shop is hidden · C-a o goes back to it
```

**To keep a hidden one in a tab: visit it and press `C-a !`.** That key moves a pane to a new tab today. In the overview `m` does it too, and lets you pick the tab.

The same as commands, which is how the phantom does it:

```sh
ph hide shop                      # hide a session
ph move-pane sound                # give it a tab again; exists today
ph new --hidden -n sound claude   # start one hidden
```

`C-a b` is free today. `C-a h` makes a pane narrower, and `C-a H` is your home plugin.

Drawn in: the whole of it. Only the frame is captured.

### Step 8. `C-a N`, `C-a o` and `C-a x`

- **`C-a N`** goes round all who wait, hidden ones too, and each stop is a visit. **One thing should change with it.** Today it takes the longest wait first, whatever it is. In my capture that was `water`, which had only finished, before the question of `sound`. With many hidden workers you would go through finished work first. So `C-a N` and the overview's first row should follow the sidebar: what holds up work, what broke off, what is to read.
- **`C-a o`** goes back to a hidden session that you have visited, as to any pane.
- **`C-a x` ends the session.** It does not put it away. Today it ends one that works without a word, and that mistake is easier to make here. So the status line should say what happened:

```
 sound has ended, its work was cut · C-a f finds it again
```

### Step 9. After a restart

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││> where does the guide stand?                                     │
│ +  New           ││                                                                  │
│ @  Automations   ││  Part 2 is written. I am checking the 9 commands in it           │
│ #  Projects      ││  against ph, 6 are done.                                         │
│ ──────────────── ││                                                                  │
│ BROKE OFF      3 ││>                                                                 │
│ ✻ shop       15m ││                                                                  │
│  ph stopped or   ││                                                                  │
│  was killed,     ││                                                                  │
│  work was runni… ││                                                                  │
│ ✻ 2D engine  15m ││                                                                  │
│  ph stopped or   ││                                                                  │
│  was killed,     ││                                                                  │
│  work was runni… ││                                                                  │
│ ✻ deps-check 15m ││                                                                  │
│  ph stopped or   ││                                                                  │
│  was killed,     ││                                                                  │
│  work was runni… ││                                                                  │
│ ──────────────── ││                                                                  │
│ 4 hidden         ││                                                                  │
│ 0 work, 7 idle   ││                                                                  │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                                             ✕ 3 error
```

- Your tabs are where they were. The hidden ones are hidden, with their names and their talks.
- **What was working has stopped,** hidden or not, and stands under BROKE OFF. The phantom is to look once after a restart and have them go on.

Drawn in: `4 hidden`, and the tabs of the 4 are taken out of the row. The words under BROKE OFF are today's.

## 3. Every place

| Place | Today | With hidden sessions | Enter or the key |
|---|---|---|---|
| **Tab row** | All tabs | Not there. While you visit one: at the end, without a number | - |
| **Sidebar** | What waits | The same row. Selected: `hidden, of 2D engine`. At the bottom `5 hidden` | Visits it |
| **`C-a w`, overview** | All panes, by tab or project | A last heading, `hidden`. It moves up when one waits | Visits it |
| **`C-a f`, palette** | Open, then stopped | Among the open ones, `hidden` for the tab's number | Visits it |
| **`C-a p`, projects** | Your projects | As today | A new tab |
| **`C-a N`** | Longest wait first | In the round. Questions first | Visits the next |
| **`C-a o`** | Where you were | A visit is a place | Visits it again |
| **`C-a 1`, `C-Tab`** | Tabs in order | Passed over | - |
| **`C-a x`** | Closes the pane | Ends the session, and says so | - |
| **Status line** | Who waits | Counts it only then | - |
| **φ** | The phantom | As today | The phantom |
| **Notification** | Asks, failed, finished | Asks and failed. Not finished | A click visits it |
| **`ph ls`, `ph waiting`, `ph find`** | All of them | Listed, with `hidden` | - |

**What differs from the map you read:** a visit shows in the tab row. The sidebar says `hidden` only on the selected row, since at 20 columns the word would take a line from the question. The projects have no count of hidden ones, since you can do nothing with it there. `C-a N` has questions first, and `C-a x` says what it did.

## 4. Your 5 choices

### 1. How a hidden session is marked

**Recommended: the word `hidden`,** where the tab's number stands, or as the heading.

```
 ✻ 2D engine  engine-2d · hidden · 9m
 ✻ shop         shop · tab 2 · 9m
```

The other options are a sign, which you would have to learn, or a dimmed row. Dimmed costs no room, but in ph dim already means idle or stopped:

```
 ✻ 2D engine  engine-2d · ◌ · 9m
 ✻ shop         shop · tab 2 · 9m
```

### 2. Where they stand in the overview

**Recommended: under `hidden`, after your tabs,** as in step 2. You see at a glance what is on your screen and what is not. For it, the overview goes by tab only, and the view by project goes.

The other option is by project, with a worker beside its main session. It keeps a project together, but it is the view you called "completely useless":

```
│  ✻ phantom                  9m  │
│                                 │
│ engine-2d                    ▾  │
│▌ ✻ water · hidden ← 2D eng… 5m  │
│▌   water, ends at 60 frames     │
│▌   60 frames on the test level  │
│  ✻ sound · hidden ← 2D eng… 9m  │
│    the mixer, ends at tests     │
│    green                        │
│    Keep the old mixer as a      │
│    fallback, or drop it?        │
│  ✻ 2D engine · hidden       9m  │
│    round 3, ends at a playable  │
│    level                        │
│                                 │
│ phactory                     ▾  │
│  ✻ phactory · tab 1         9m  │
│    round 3, ends at the ADRs    │
```

### 3. What a visit is

**Recommended: a tab that appears and goes,** as in step 4. The session has the same size hidden and visited, so its text is not laid out anew.

The other option is a popup over what you look at:

```
 φactory   1 phactory ✻    2 shop ✻
╭─ overview ───────╮╭─ (-ᴗ-) ✻ idle · claude · phactory ───────────────────────────────╮
│ /  search        ││> where does the guide stand?                                     │
│ +  New ╭─ (•ᴗ•) ✻ working · sound ──────────────────────────────────────────╮        │
│ @  Auto│> go on with the mixer                                              │        │
│ #  Proj│                                                                    │        │
│ ───────│  The new mixer plays all 12 tracks and its tests are green.        │        │
│ HOLDS U│  The old one is still there, and nothing uses it.                  │        │
│ ✻ sound│                                                                    │        │
│  Keep t│  Keep the old mixer as a fallback, or drop it?                     │        │
│  mixer │                                                                    │        │
│  fallba│> drop it                                                           │        │
│        │                                                                    │        │
│ TO READ│                                                                    │        │
│ ✻ water│                                                                    │        │
│  60 fra│                                                                    │        │
│  the te│                                                                    │        │
│ ───────│                                                                    │        │
│ 4 work,╰────────────────────────────────────────────────────────────────────╯        │
│ =  Settings      ││                                                                  │
│ ?  Keys          ││                                                                  │
╰──────────────────╯╰──────────────────────────────────────────────────────────────────╯
                                                              ▲ 1 needs you   ● 1 done
```

You would keep an eye on what is under it. But it has 80% of the window, so the talk is laid out anew at each visit. You can open nothing beside it, and `C-a o` does not lead back to a popup today. And `C-a x` closes a popup today and ends what runs in it, so it is easy to end a session that you only meant to put away.

### 4. Whether "done" makes a banner

**Recommended: no.** It is a row under TO READ and counts at the bottom right. Asks and failed keep their banner. The other option is one at every end, for each of your hidden workers:

```
╭──────────────────────────────────────────────────────────╮
│ φ  water · claude                                        │
│    (^ᴗ^) ● done                                          │
│    finished after 1 min: 60 frames on the test level     │
╰──────────────────────────────────────────────────────────╯
```

**What you give up:** you learn of an end only when you look at ph, or when the phantom tells you.

### 5. Whether the phantom may hide your own sessions without asking

Yours are those that you opened, or gave a tab with `C-a !`. What the phantom or a main session starts is hidden from the beginning.

**Recommended: no.** It asks once, for all of them, and "tidy up" from you is a yes:

```
 Hide shop and harness? Nothing has moved in them since yesterday.
```

This is narrower than what you said ok to in decision 13, where it may also tidy when you come back. With the other option you would find a tab gone, and this at the bottom:

```
 the phantom has hidden shop · C-a o goes back to it
```

## 5. What it takes

About 175 lines and 6 workflows. I counted by reading the source, nothing was tried. The earlier page said 120, without the tab of a visit, the two messages and the order of `C-a N`.

| | Part | Lines |
|---|---|---|
| 1 | **A tab can be hidden:** out of the row, no number, kept over a restart. `ph hide`, `ph new --hidden`. Going there visits it, leaving hides it | 90 |
| 2 | **The word:** the overview's heading, the palette, the sidebar's selected row and count, `ph ls` | 35 |
| 3 | **`C-a b`,** the words when it is hidden again and when `C-a x` ends one | 20 |
| 4 | **Order:** `C-a N` and the overview's first row follow the sidebar | 10 |
| 5 | **No banner** for done | 5 |
| 6 | **The shader:** a tab without a number | 15 |

ph has one such tab already, the phantom's: last, without a number, not in the row. Part 1 makes that possible for many.

**The first slice, to try in `ph --dev`:** parts 1 and 6, with `C-a b` and the heading in the overview. You hide a session, find it in `C-a w`, visit it, leave, and restart. That answers choices 1 to 3 in your hands. Then parts 2 to 5, and only then the phantom starts its sessions hidden.

**Not known:** how the tab of a visit looks in your Ghostty, since the shader draws the tabs there. How many you will have hidden: with 15 the list is longer than the window, and the heading may have to start closed.
