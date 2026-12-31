# A small Mermaid engine of our own beside merman: the trial, 2026-12-26

The question: how good can a small engine of our own be on the owner's real diagrams, at what size, and what does it give up? The other trial is [merman](../merman/REPORT.md), and the proposal is [mermaid-in-ph-view.md](../../mermaid-in-ph-view.md). Nothing in `view/` or in ph changed.

**Later the same day:** [85 blocks of strangers](FRESH.md) that the engine had not seen. It drew 25 the first time and 71 after 150 more lines, and merman 60. The numbers below are from before that.

**The answer.**

1. All 19 Mermaid blocks of his guides are drawn as they are written, with every box, arrow and word. merman draws 18 of them and refuses 1, for the word `actor`.
2. By my own judgement 16 are as readable as merman's and 3 a little worse. None is clearly worse. The 3 have several arrows that come back to one box.
3. The engine is 1,657 lines with no dependencies. It adds 0.25 MB to the program, where merman adds 12 MB, or 8.2 MB when built for size.
4. It is this small because it reads 3 kinds of diagram and little else of Mermaid. What it does not read is an error with its line, never a wrong picture.
5. On the 36 diagrams of kaos, which were written for GitHub, it drew 19 as it was, 31 after 93 more lines, and all 36 after 301 more. merman draws 27. [Each of the 36 was looked at](out/kaos/CHECK.md), and [the page](KAOS.md) shows them.
6. It has been done before, about 20 times. The nearest, `flowmaid`, began in July at 1,402 lines and had 105,951 in November: the risk is not the first version but what is added after it.

## The 36 diagrams of kaos

The owner asked for a harder test: the Mermaid blocks of his public project `axsaucedo/kaos`. They were written by people and agents for GitHub, not for this engine. There are 36 in 23 Markdown files: 33 flowcharts, 2 sequences and 1 state diagram. [Where each is and what it uses](samples/kaos/SOURCES.md).

| | Drawn | Refused |
|---|---|---|
| Our engine, as it was | **19** | 17 |
| Our engine, with 3 features more | **31** | 5 |
| Our engine now | **36** | 0 |
| merman, unchanged | **27** | 9 |

Of the 36, 27 are drawn by both and 9 only by ours. merman's 9 have `<i>` or `<b>` in a label, all but 1. That one, block 12, it refuses with the same code, and why was not looked into.

**The first page of these pictures was wrong to show.** A script had made it and nobody had looked at it: 5 of our pictures were refusals, and others had an arrow through a title. The owner found that. Now every picture is opened and compared with its source, and a test fails if one of the 36 is refused.

### The 5 largest that both draw

By boxes, arrows and groups. Ours is on the left. Blocks 10 and 13 are larger than some of these, and are on [the page](KAOS.md).

**Block 31, 12 boxes and 16 arrows: as readable.** No arrow crosses another in either, and each arrow is there. Ours is shorter, and "Budget Exhausted" is nearer to where it belongs. merman's diamonds are filled and easier to find.

![kaos 31](compare/kaos/31-autonomous.png)

**Block 27, 15 boxes, 10 arrows, 3 groups: as readable.** No arrow crosses another and none goes through a title. The title of the middle group stands in 3 lines between two arrows, of which the author wrote 2. In merman's an arrow touches that title.

![kaos 27](compare/kaos/27-overview.png)

**Block 36, 11 boxes, 10 arrows, 1 group: as readable.** Nearly the same picture. No crossings, all labels whole.

![kaos 36](compare/kaos/36-server-readme.png)

**Block 33, 11 boxes, 6 arrows, 3 groups: ours is more readable.** Ours is larger, and has no crossing. merman leads 2 arrows in odd loops there. Ours breaks more lines in 2.

![kaos 33](compare/kaos/33-overview.png)

**Block 16, 6 boxes, 5 arrows, groups in a group: as readable.** The places and the colours are the same, and ours is larger, 70% against 61%. Ours breaks the words more.

![kaos 16](compare/kaos/16-autonomous-agent.png)

### All 27 that both draw

My judgement, from looking at each pair: **none is clearly worse any more.** Before, 2 were clearly worse and 6 a little worse, all for titles, crossings or missing colours.

- **A little worse: 5, 13 and 20.** Block 5 is at 68%. In block 13, 2 arrows cross once, and the groups stand in steps. Block 20 is at 77%.
- **Better: 2, 10 and 33.** No arrows cross in ours, and grey is dim in block 10, where merman's grey boxes are the brightest thing on the page.
- In no picture is a box over a box, an arrow through a box or a title, or a word cut off. That was checked by a program and by eye.

![kaos 2](compare/kaos/02-readme.png)

### The features

Lines are what each added to the engine, with its comments, less what it took away.

| Feature | Blocks | Drawn after it | Lines |
|---|---|---|---|
| `<i>` and `<b>` round whole lines, drawn as such | 8 | | 38 |
| The shapes `[( )]` and `([ ])`, and more room in a diamond | 4 | **31** | 48 |
| `direction` in a group, `<-->` and `~~~` | 4 | 35 | 17 |
| `stateDiagram-v2`: states, words on arrows, start and end | 1 | **36** | 64 |
| Colours: fill, line, words, dashes and wide lines | 10 | | 132 |
| **Better pictures:** a title has its own band and no arrow through it, and arrows side by side bend at the same height | 13 have groups | | 20 |
| Groups follow the order of the group above or below, signs stay with their words, and parts that nothing joins stand close | 4 | | 68 |

The colours are 12 lines more than the 120 that were set for them. They were kept, since the red dashed lines need the same code as the grey. Of the 132 about 20 are comments and empty lines.

**What was left.** Arrows 0 and 4 of block 13 cross once: to mend it a group would have to try more orders of its inside. A state in a state, notes and forks in a state diagram are errors. An arrow from a box to itself is one too, which state diagrams often have.

**Not once in the 36:** `&`, `RL`, `BT`, `:::`, `((  ))`, `{{  }}`, `>  ]`, `==>`, `click` and comments with `%%`. They were not in his 19 blocks either.

**About the colours.** They are made for a white page. So the engine turns them: what is pale there and stands back is dark here, dark lines are light, and a fill that is dark already stays with its words. merman draws them as they are, and in blocks 10 and 13 "grey, not important" becomes the brightest thing on his dark page. What the engine does not know, such as `rx` or a colour by name, it returns, and the page names it under the picture. In the 36 there is none.

### What it says about his question

**Do we need all of Mermaid? No.** In 55 blocks from 4 projects of his there are 2 kinds and 1 single state diagram. All 46 flowcharts run down or to the right, and they use 4 shapes of box. What stopped the engine was not other kinds. It was small things in a flowchart: 2 HTML marks, 2 shapes, and colours.

**But we need more than his guides showed.** They went 19 of 19, and the first documents that were not written with this in mind went 19 of 36. The next ones will bring something else again. 6 of the 7 rows above are cheap. Groups that look right are the part that is not, and there a large library is ahead.

### The question

**Is a part of Mermaid enough for `ph view`, drawn by our own engine, with the rest shown as source and a line that says why?**

- **Yes, our own:** `ph-view` stays under 1 MB, all 36 kaos blocks and all 19 of his guides are drawn, and now and then a document will bring something that we must add.
- **No, merman:** `ph-view` becomes 8.9 to 12.7 MB with 81 crates of others, 27 of the 36 and 18 of the 19 are drawn, with their colours as for a white page, and what it refuses we cannot add ourselves.

## Index

- [The 36 diagrams of kaos](#the-36-diagrams-of-kaos)
- [How it works](#how-it-works)
- [The 19 blocks, side by side](#the-19-blocks-side-by-side)
- [Beyond his blocks](#beyond-his-blocks)
- [What his documents use, and what the engine reads](#what-his-documents-use-and-what-the-engine-reads)
- [The numbers](#the-numbers)
- [What was cut, and what it would take](#what-was-cut-and-what-it-would-take)
- [Who has done this before](#who-has-done-this-before)
- [What GitHub does](#what-github-does)
- [Could it be a project of its own?](#could-it-be-a-project-of-its-own)
- [What is not known](#what-is-not-known)
- [Where the question is](#where-the-question-is)
- [To run it again](#to-run-it-again)

## How it works

The engine takes the source, a width, and a function that says how large a line of words is. It gives back rectangles, lines, curves and words with their places. It has no font, and of colours only those that the author of a diagram asked for, and knows nothing of ph or of the viewer.

![How the engine works](out/more/report-how.png)

```mermaid
flowchart LR
    source["Mermaid source"]
    subgraph engine["the engine"]
        read["read<br/>boxes, arrows, rows"]
        place["place<br/>layers, or columns"]
    end
    caller["the caller<br/>its fonts and colours"]
    page["the page"]
    source --> read
    read --> place
    caller -->|how large words are| place
    place -->|plain shapes| caller
    caller --> page
```

**A flowchart**, all of it built:

- Each box gets a layer by the longest path to it. Of a loop, the arrow that does not lead away from what is written first is turned.
- Between 2 layers of boxes is one for the words of arrows. An arrow that passes a layer has a point there that keeps its room. It bends only between layers, so it does not go through a box or through words.
- The order in a layer comes from the mean place of the neighbours, up and down 16 times, with swaps, from up to 12 starts. The one with the fewest crossings is kept.
- The places across are as near to the neighbours as the others allow. Then long arrows are made straight.
- A group is laid out by itself and is then one large box. Arrows into it have a gate on its border.
- If the picture is wider than the page, words are broken shorter, in up to 4 steps. After that the caller shrinks it.

**A sequence**, all of it built: a column for each participant, only as far apart as the words need, a row for each message, boxes for notes, `alt`, `opt` and `loop`. The lines down stop where words are.

## The 19 blocks, side by side

On the left this engine, on the right merman, both on a page as wide as the viewer's golden pictures (760), in the viewer's font and colours. The full pictures are in `out/`. merman's for the 13 newer blocks were made for this report with the program of the first trial, unchanged. The 3 of the global session's guide came out byte for byte as they stand in that guide.

The number of boxes, arrows, labels, messages and notes in each drawing was compared with the source by a script: all 19 match. A second check looked for words cut off, words over words, and arrows through boxes or words, and found none. **The judgement is mine, on my own work, from looking at each pair.** The percentages say how much a drawing had to be made smaller to fit. merman was used with the settings of the first trial. With other settings it might also fit better.

### The global session's guide, as it is now

**1. The parts.** 7 boxes, 8 arrows, 8 labels. As readable. No crossings in either.

![The parts](compare/new-002-global-session-1.png)

**2. The loop, a sequence with `alt`.** 9 boxes with the note, 11 messages. As readable, and the words are larger: 100% against 65%. merman's `alt` has a filled tag, which stands out more.

![The loop](compare/new-002-global-session-2.png)

**3. What checks it.** 11 boxes, 8 arrows. As readable. The 3 separate parts stand side by side here and one under the other in merman's. Ours is half as high, and more labels take 3 lines.

![What checks it](compare/new-002-global-session-3.png)

### The plugins guide, as it is now

**4. The parts of a plugin.** 6 boxes, 8 arrows, 8 labels. As readable: 91% against 64%, with more words broken into 3 lines.

![The parts of a plugin](compare/new-003-plugins-1.png)

**5. From a job to an answer.** 9 boxes with the note, 7 messages. As readable: 100% against 80%.

![From a job to an answer](compare/new-003-plugins-2.png)

**6. The loop of an agent.** 5 boxes, 7 arrows, 6 labels. **A little worse.** 3 arrows come back to the first box, all on its lower side and all on the right. merman leads one round the left and one round the right, into the sides of the box, and its boxes stand in 1 straight column.

![The loop of an agent](compare/new-003-plugins-3.png)

**7. What checks the plugins.** 7 boxes, 6 arrows, 6 labels. As readable: 100% against 87%.

![What checks the plugins](compare/new-003-plugins-4.png)

### The 2D engine's guide

**8. The parts.** 5 boxes, 7 arrows, 7 labels. As readable.

![The parts of the 2D engine](compare/engine-2d-1.png)

**9. The loop of an agent.** 9 boxes, 11 arrows, 5 labels. **A little worse.** The boxes drift to the right like stairs, and the long arrow "something is wrong" has 2 small bends. merman's stand under each other with the 2 long arrows outside. merman's words are smaller, 78%.

![The loop of the 2D engine](compare/engine-2d-2.png)

**10. A click.** 12 boxes with the 4 notes, 6 messages. As readable: 100% against 72%.

![A click](compare/engine-2d-3.png)

### The 3D renderer's guide

**11. The parts.** 8 boxes, 11 arrows, 3 labels. As readable, and neither is good: 69% against 43%. Both have 1 crossing, which these arrows cannot avoid. Ours starts with "You", as it is written. The block is too wide for a page as it stands.

![The parts of the 3D renderer](compare/renderer-3d-1.png)

**12. An agent and the renderer.** 5 boxes with the note, 10 messages. As readable.

![An agent and the renderer](compare/renderer-3d-2.png)

**13. What checks it.** 12 boxes, 12 arrows, 1 label. As readable: 100% against 80%, with up to 4 short lines in a box.

![What checks the 3D renderer](compare/renderer-3d-3.png)

### The 6 blocks of the first trial

These are from older versions of the 2 guides, as merman was tried on them.

**14. Who talks to whom.** 7 boxes, 8 arrows, 8 labels. As readable.

![Global session 1](compare/002-global-session-1.png)

**15. One round of the harness.** 6 boxes, 7 arrows, 4 labels. As readable. The column of boxes is not quite straight.

![Global session 2](compare/002-global-session-2.png)

**16. The hooks.** 7 boxes, 10 arrows, 5 labels. **A little worse.** 7 arrows start or end on the lower side of 1 box, close together. merman uses the other sides too. No crossings in either. 100% against 82%.

![Global session 3](compare/002-global-session-3.png)

**17. A yes, step by step.** 11 boxes with the note, 13 messages. Drawn as it is written, at 100%. merman refuses it. On the right is merman's with `participant` in place of `actor`, at 62%. Ours draws an `actor` as a box, not as a figure.

![Global session 4](compare/002-global-session-4.png)

**18. A plugin and ph, with 3 groups.** 9 boxes, 5 arrows. As readable. merman gives the boxes of the left groups 1 width, which looks tidier.

![Plugins 1](compare/003-plugins-1.png)

**19. A feed.** 9 boxes with the note, 7 messages. As readable: 100% against 82%.

![Plugins 2](compare/003-plugins-2.png)

## Beyond his blocks

**Groups in groups, a diamond, thick and dotted arrows.** Right, but loose: the inside of a group does not know where its arrows go next, so boxes stand to one side and there is empty room.

![Groups that run down](out/more/groups-down.png)

**Arrows between groups.** They go round the boxes inside. They cross 3 times, and fewer would do, since each group orders its own gates.

![Arrows between groups](out/more/group-front.png)

**The rest of a sequence:** `loop`, `opt`, a note over 3 columns.

![More of a sequence](out/more/sequence-all.png)

**60 boxes and 78 arrows.** Correct and followed with effort: 32 crossings, drawn at 58%. merman was timed on it but the 2 pictures were not compared.

![60 boxes](out/more/large.png)

**300 random charts** are a test in the crate, a third of them with groups: no box over a box, no arrow through a box, and as many heads as arrows. **Broken sources** are another: each sample with each single character removed or replaced gives a drawing or an error, never a crash.

## What his documents use, and what the engine reads

| | His 19 blocks | The engine |
|---|---|---|
| `flowchart TD` | 10 | yes, also `TB` and `graph` |
| `flowchart LR` | 3 | yes |
| `RL`, `BT` | 0 | error |
| `["words"]`, `<br/>`, a name alone | most | yes |
| `(round)`, `{diamond}` | 0 | yes |
| `([ ])`, `[( )]` | 0 | yes, since kaos |
| `<i>` and `<b>` round whole lines | 0 | yes, since kaos |
| Other shapes: `(( ))`, `{{ }}`, `@{ }` | 0 | error |
| `-->`; `\|words\|` on it | all 13 flowcharts; 11 | yes, also `-- words -->` |
| `-.->` | 2 | yes, also `---`, `-.-`, `==>`, `===` |
| `a --> b --> c` | 1 | yes |
| `<-->`, `~~~` | 0 | yes, since kaos |
| `&`, `--o`, `--x`, `---->` | 0 | error |
| `subgraph` | 1 | yes, also in each other, and arrows to a group |
| `classDef`, `class`, `style`, `linkStyle` | 0 | fill, line, words, dashes and width, since kaos |
| `direction` in a group | 0 | yes, if no arrow goes into the group or out of it, as in Mermaid |
| `:::`, `click` | 0 | error |
| An arrow from a box to itself | 0 | error |
| `sequenceDiagram` with `participant`, `as` | 6 | yes |
| `actor` | 1 | yes, as a box |
| `->>`, `-->>` | all 6 | yes, also `->` and `-->` |
| A message to oneself | 1 | yes |
| `Note over` | all 6 | yes, also `left of` and `right of` |
| `alt`, `else` | 1 | yes, also `opt` and `loop` |
| `activate`, `+`, `autonumber`, `par`, `critical`, `rect`, `box`, `-x`, `-)` | 0 | error |
| `%%{init}%%` and settings between `---` | 0 | error |
| Any other kind of diagram | 0 | error |

So no real block is refused. A refused one, on the page:

![A block that is refused](out/more/error.png)

## The numbers

| | This engine | merman 0.14.0 |
|---|---|---|
| Lines of the engine | **1,657** now, 1,356 with 31 of kaos, 1,263 before kaos | 880,449 in its 18 packages, tests included, as crates.io counts them |
| Lines of the drawing side | 142 | 412, of which about 100 are checks |
| Lines of tests | 308 | its own |
| Crates of others | 0 | 81 |
| Program without it | 0.67 MB | 0.7 MB |
| Program with it | **0.92 MB** | 12.7 MB |
| The same, built for size, before kaos | 0.64 MB, 0.07 MB more than without | 8.9 MB |
| His blocks drawn as written | **19 of 19** | 18 of 19 |
| Blocks of kaos drawn | **36 of 36** | 27 of 36 |
| Time for a block, all of it | 2.2 to 6.4 ms before, kaos now 0.5 to 13.1 ms, half of them under 2.6 ms | 2.9 to 8.1 ms, kaos not measured |
| Kinds of diagram | 3 | 35, 6 of them tried |

- Lines by file: `lib.rs` 303, `flow.rs` 269, `layout.rs` 672, `sequence.rs` 282, `look.rs` 89, `state.rs` 42. The lines are as long as the viewer's, not wrapped at 100.
- The proposal had estimated 2,000 to 2,500 lines for it.
- The times are the median of 10, in the viewer's page, on the same Mac minutes apart, with merman's first run of a process left out. Half of ours is drawing and not the engine: that alone takes 0.7 to 4 ms. On the 60 boxes ours is slower: 30 ms now, 26 ms before, against 10 ms. A chart with arrows into groups is placed 7 times and the best is taken, which is why kaos has some at 13 ms.
- The engine has 1 table that is not strictly needed: it remembers the sizes of words. Without it a diagram took up to 32 ms, nearly all of it Core Text.

## What was cut, and what it would take

The lines are guesses from what the parts there now cost. What kaos needs is [in its own table](#the-features).

| Cut | What it would take |
|---|---|
| Arrows that leave a box at its side and go round the outside. This is what makes blocks 6, 9 and 16 a little worse | About 100 to 150 lines, and the rule "no arrow through a box" must be won again for them |
| Boxes that stay in 1 column (block 9) | A better way to place them, Brandes and Köpf: about 150 lines |
| Separate parts one under the other when the page is narrow | About 30 lines |
| Groups that are ordered together. Now each follows the one above or below it | Not small: the layout of all levels at once is where the large ones are large |
| `RL`, `BT`, `&`, 2 or 3 more shapes, a loop on 1 box | About 80 lines together |
| `activate`, `autonumber`, `par`, `critical`, `-x` | About 80 lines together |
| Another kind: class, ER | Class and ER need boxes with rows and signs at the arrows, about 300 each |
| Words measured by letter for scripts without blanks, such as Japanese | A long label there is not broken. About 20 lines |

## Who has done this before

Many. All read on 2026-12-26: stars, dates, licences and bytes from GitHub's API, lines from crates.io, the rest from each README. Nothing was downloaded or run. "Lines" on crates.io counts all code in the package, tests too.

**Small ones and near relatives**

| Project | What it is | Size | Kinds, layout | Licence, alive | What it teaches |
|---|---|---|---|---|---|
| [flowmaid](https://github.com/go-routine-id/flowmaid) | Rust, no dependencies, SVG and shapes. **The nearest to this trial** | 0.1.0: 1,402 lines. 0.40.2: 105,951 | 12 kinds. Its own layers, after dagre | GPL-3.0, so its code cannot be used here. 8 stars, last release 19 November | How it grows: 3,755 lines on its first day, 8,154 in 3 days, 33,538 in October. Its largest file is the one that repairs arrows |
| [meraid](https://github.com/Binlogo/meraid) | Rust, terminal | 2,733 lines | Always runs left to right, whatever is written | MIT, 4 stars, August | What a small one gives up without saying so |
| [mermaid-ascii](https://github.com/AlexanderGrooff/mermaid-ascii) | Go, terminal | 400 KB of Go | Flowchart, sequence, ER. A grid of its own | MIT, 1,647 stars, December | 2 kinds were enough to be liked for years. Only rectangles, still |
| [termaid](https://github.com/fasouto/termaid) | Python, terminal, no dependencies | 1.5 MB of Python | 16 kinds or more. Layers with mean places on a grid | MIT, 600 stars, December | For a narrow page: less room first, then break words. We only break words |
| [mermaid-text](https://crates.io/crates/mermaid-text) | Rust, terminal | 28,485 lines | A state diagram is read into a flowchart | MIT, November | The cheap way to a third kind |
| [graphs-tui](https://crates.io/crates/graphs-tui) | Rust, terminal, reads D2 too | 6,532 lines | Flowchart, state, pie | AGPL-3.0, February | |
| [pozeiden](https://github.com/sc2in/pozeiden) | Zig, SVG | 670 KB, its layout 38 KB in 1 file | "Simplified Sugiyama" | 6 stars, October. Licence not confirmed | One more layout of about our size |
| [nomnoml](https://github.com/skanaar/nomnoml) | TypeScript, its own syntax | 69 KB of source | Uses `graphre` for the layout | MIT, 2,842 stars, August | Small, since the layout is somebody else's |
| [pikchr](https://pikchr.org) | C, its own syntax, 1 file | 177 KB of source | No layout of a graph seen: the writer says where, from the last thing on | "Zero-clause BSD". Last change January | The model of a tool in 1 file with nothing but the C library |
| [svgbob](https://github.com/ivanceras/svgbob) | Rust, turns drawn ASCII into SVG | 363 KB | None: the writer draws | Apache-2.0, 4,240 stars, April | The way without any layout |

**Large ones**

| Project | What it is | Size | Kinds, layout | Licence, alive | What it teaches |
|---|---|---|---|---|---|
| [pele](https://github.com/obsidianmd/pele) | TypeScript, SVG, by Obsidian | 2.4 MB unpacked | All of Mermaid 12.1, its own layers | MIT, 5,143 stars, October | The same idea as ours, "small", and it fits the layout to the width. But all kinds is 4.3 MB of source |
| [beautiful-mermaid](https://github.com/lukilabs/beautiful-mermaid) | TypeScript, SVG and terminal | 1 MB of source | About 6 kinds, layout by ELK | MIT, 11,319 stars, May | Looks alone made it the most liked of these |
| [mermaid-rs-renderer](https://github.com/1jehuang/mermaid-rs-renderer) (`mmdr`) | Rust, SVG and PNG | 53,783 lines | 23 kinds, its own | MIT, 1,855 stars, 76 open issues | It dropped parts without an error, as the proposal found. So ours refuses |
| [merman](https://github.com/Latias94/merman) | Rust, the first trial | 880,449 lines | 35 kinds | MIT or Apache-2.0, 736 stars, daily | Faithful is what costs |
| [merman](https://github.com/kitlangton/merman), another one | TypeScript, terminal | 540 KB | Not read further | MIT, 48 stars, July | Names collide |
| [mermaider](https://github.com/nullean/mermaider) | .NET, SVG | Its layout package alone 402 KB | 24 kinds. "Each subgraph is laid out on its own and placed as one node of its parent" | MIT, 70 stars, December | The same choice for groups as ours, and their arrows are the largest file |
| [mermaid-go-renderer](https://github.com/bvolpato/mermaid-go-renderer) (`mmdg`) | Go, a port of Mermaid 12.2 | 11 MB of Go | dagre, ELK, all | MIT, 7 stars, December | The far end: the same SVG "byte for byte" |
| [go-mermaid](https://github.com/zkrebbekx/go-mermaid) | Go, SVG | 834 KB | 20 kinds, layers | MIT, 13 stars, December | |
| [merm](https://github.com/alexeygrigorev/merm) | Python, SVG and PNG | 1.4 MB | Not read further | Licence not confirmed, 8 stars, May | |
| [MermaidKit](https://github.com/2389-research/MermaidKit) | Swift, Core Graphics on a Mac | 2.4 MB | 30 kinds, layers, room kept for words | MIT, 18 stars, December | Its CI runs a checker of the geometry, as our random test does |
| [mmdflux](https://crates.io/crates/mmdflux), [selkie-rs](https://crates.io/crates/selkie-rs), [sebastian](https://crates.io/crates/sebastian), [termiflow](https://crates.io/crates/termiflow), [frankenmermaid](https://github.com/Dicklesworthstone/frankenmermaid) | Rust | 111,645, 87,722, 36,006 and 80,949 lines, and 16 MB | Layouts of their own or ports | MIT but the last, whose licence is not confirmed | Nobody in Rust stayed small and useful |

**Not renderers of their own:** [mermaid.go](https://github.com/dreampuf/mermaid.go) runs Chrome, or merman. [mermaid-isomorphic](https://github.com/remcohaszing/mermaid-isomorphic) runs a browser through Playwright. [mermaigo](https://github.com/a-kaibu/mermaigo) is real: pure Go, SVG and text, MIT, no stars, last change in February. Not read further. [D2](https://github.com/d2lang/d2) (Go, 26,312 stars, MPL-2.0) and Graphviz chose their own syntax. Graphviz was not read for this report.

**The 3 that teach most.**

1. **flowmaid:** the same start as ours, and what happens when each wish is granted.
2. **mermaid-ascii:** 1,647 stars with 2 kinds, and later a third. Few kinds are not what holds a small tool back.
3. **mermaider:** groups as 1 box each is a choice others made too, and the routing of arrows is where their code went. That is what our 3 weaker blocks lack.

**What a layered layout costs.** [dagre](https://github.com/dagrejs/dagre), which Mermaid long used: 153 KB of source in 34 files, and its helper `graphlib` beside it. Its line count was not read. The Rust copy that the proposal counted has 3,769 lines. [go-graph-layout](https://github.com/gverger/go-graph-layout) is 60 KB with tests. Pozeiden's is 38 KB in 1 file, and whether it does groups was not read. Ours, with groups, was 534 lines, 27 KB, before kaos.

## What GitHub does

**The owner's guess was that GitHub does not draw everything either. It is nearly the other way round: GitHub runs the full Mermaid.js.**

- GitHub puts each block into a frame from a service of its own, Viewscreen, which gives the source to Mermaid.js in the reader's browser ([GitHub's blog](https://blog.github.com/developer-skills/github/include-diagrams-markdown-files-mermaid/)).
- The version is **12.4.1**, read today from the script that [its page](https://viewscreen.githubusercontent.com/markdown/mermaid) loads. The newest Mermaid is 13.0.0 of 16 December. GitHub's help says only that a block with the word `info` shows the version.
- That script knows the kinds of Mermaid 12.4.1: flowchart, sequence, class, state, ER, Gantt, pie, mindmap, timeline, Git graph, C4, Sankey, kanban, architecture and some 20 more.
- **What it does not draw,** from the same script: kinds newer than 12.4.1; ZenUML, which is a separate plugin and is not named in it; icons from icon packs, since it registers none. Its limits are 50,000 letters a block and 500 arrows. It cleans the picture of most HTML. This was read and not tried.
- Blogs say that clicks and hints do not work there. Not confirmed.

What is true in his guess: his documents use 2 kinds of some 35, and a small part of those 2.

## Could it be a project of its own?

As code, yes: the crate builds alone, has no dependencies, and its interface is 1 function. What it would need:

- **A name.** `micro-mermaid` and `micromermaid` are free on crates.io and npm today (both answer 404). Nothing was registered. "Mermaid" is the name of another project, and whether it may be used so was not checked.
- **A way to see something without a font of one's own:** SVG as output, about 80 lines, and a table of letter widths, about 40. Without them only programs like the viewer can use it.
- **A README** with what it reads, pictures, and the rule that the rest is an error.
- **A decision which kinds, and that it stays so.** With 2 kinds it is not "Mermaid" for a stranger, who will ask for the third.
- **A reason beside the others.** Of the Rust ones found, none is under 2,000 lines, draws real pictures and has a free licence. That is the gap. How many people want it is not known: the nearest has 2,371 downloads and 8 stars.
- **Somebody to answer issues.** `mmdr` has 76 open, `flowmaid` 12.

## What is not known

- What the owner thinks of the 19 pairs. I judged my own work.
- How near either is to GitHub's pictures. They were not compared.
- How it looks in the pager: selecting, searching, a narrow pane, a light page.
- How often his future documents will use something that is an error here. In the 19 blocks it was never, in kaos 17 times of 36 at first.
- Whether his agents write blocks that GitHub draws and this refuses. A label with brackets and no quotes is refused by both, as Mermaid's own rule is understood. That was not tried against Mermaid.
- How it does with right to left scripts.

## Where the question is

It stands [with the diagrams of kaos](#the-question), since they changed what each answer means.

## To run it again

From the root of the worktree. Nothing is downloaded. The crate and the tool that draws are in [micro-mermaid](../../../../../../micro-mermaid) at the top of the repository since 26 December. The samples and pictures stay here, and its tests read them from here.

```sh
export CARGO_TARGET_DIR=$PWD/tmp/target
cargo test --offline --manifest-path micro-mermaid/Cargo.toml
cargo build --release --offline --manifest-path micro-mermaid/draw/Cargo.toml
cd .github/adrs/001-agentic-multiplexer/research/spikes/micro-mermaid
$CARGO_TARGET_DIR/release/micro-mermaid-draw draw out samples/*.mmd
$CARGO_TARGET_DIR/release/micro-mermaid-draw draw out/kaos samples/kaos/*.mmd
$CARGO_TARGET_DIR/release/micro-mermaid-draw time samples/*.mmd
```

`samples/` holds the 19 blocks, those with `new-` from the guides as they are now. `samples/more/` has the harder ones and `samples/errors/` 21 blocks that must be refused, 6 less since the fresh test.
