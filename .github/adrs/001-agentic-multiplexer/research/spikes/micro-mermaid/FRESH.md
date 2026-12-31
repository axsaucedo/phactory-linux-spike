# Is our Mermaid engine better than the library? A test on 85 diagrams it had not seen

**The answer.**

1. **No, not in general.** Of 85 blocks that other people wrote, ours drew 25 the first time. The library, merman, drew 60.
2. **What ours draws, it draws well.** I judged 22 of the 25 right, 3 readable with a fault, none wrong. Of the same 25 the library has 16 right, and 9 are too small on our page.
3. **What was missing was mostly small.** 25 of the 60 refusals were for settings above the diagram, 8 for backquotes round a label, 13 were kinds that we do not read. With 150 lines more ours draws 71 of the 85. That is the second number, and it flatters again.
4. **So "better" is true for this:** a flowchart, sequence or state diagram that ours reads, on a dark page 760 wide, in a small program. It is not true for "whatever a stranger wrote".
5. **The library is large because it does another job:** 35 kinds, 2 ways to look like Mermaid.js, 5 forms of output. That is 1.3 million lines, of which a third is tests. Ours is 1,807.

The pictures are on [their own page](FRESH-PICTURES.md), and each has [a judgement](out/fresh/CHECK.md).

## Index

- [1. The test](#1-the-test)
- [2. The other kinds, at the least](#2-the-other-kinds-at-the-least)
- [3. Why the library is so large](#3-why-the-library-is-so-large)
- [4. A name](#4-a-name)
- [5. The check that a program does](#5-the-check-that-a-program-does)
- [What was not checked](#what-was-not-checked)

## 1. The test

I chose 12 well-known repositories and a rule for the files, and committed both, before I read a block: Kubernetes, the Model Context Protocol, Backstage, OpenTelemetry, Argo CD, Semantic Kernel, Dagster, Airflow, Electron, the OpenAI agents, Cilium and Pulumi. Files were taken by path until a repository had given 5 blocks. It gave 85 and not 60, since one Dagster file has 19. All were kept. [Where each is from](samples/fresh/SOURCES.md).

**The first number, with the engine as it was.** Committed before anything was changed.

| Kind | Blocks | Ours drew | of these right | The library drew | of these right |
|---|---|---|---|---|---|
| Flowchart | 53 | 14 | 11 | 41 | 16 |
| Sequence | 17 | 10 | 10 | 14 | 7 |
| State | 2 | 1 | 1 | 2 | 2 |
| Git graph | 7 | 0 | | 0 | |
| Gantt | 3 | 0 | | 3 | 2 |
| Class | 2 | 0 | | 0 | |
| Block | 1 | 0 | | 0 | |
| **All** | **85** | **25** | **22** | **60** | **27** |

"Right" is my own judgement, and I made the engine's changes too. Under 65% of its size I called a picture faulty, for both.

**What is unfair in this table, both ways.**

- **To the library.** 20 of its 32 faults are one thing: Dagster's pale grey boxes with our light words on them. The colours of the page were ours. Without that fault it has 47 right.
- **To the library.** It was built as in its trial, for shapes that ph view draws itself. Git graphs were switched off. I built it once more with them on, and it then gives shapes for 67. The other 18 it may well draw as SVG in full, which ph view cannot show. That needs a crate that is not on this machine, so it was not measured.
- **To ours.** 21 blocks are one author at Dagster with the same settings on top. Without Dagster it is 24 of 63 for ours, and 38 of 63 for the library.
- **5 blocks are there twice**, as translations or copies. They were counted, by the rule.

**Why ours refused 60**, by the first thing that stopped each:

| Why | Blocks | Lines to read it | Mended after the test |
|---|---|---|---|
| Settings above the diagram: `%%{init}%%`, or between `---` | 29 | 22 | yes. In 4 of them another kind stood behind it |
| Another kind: git graph 6, Gantt 2, block 1 | 9, and those 4 | see part 2 | no |
| Labels in Markdown, with backquotes and nothing bold | 8 | about 8 | yes. Bold in one is still an error |
| A class at the box, `a:::name` | 4 | about 25 | yes |
| A message that waits for no answer, `-)` | 3 | about 25 | yes, with an open head |
| `<small>` | 2 | 1 | yes. The words are as large as others |
| `accTitle`, for people who hear the page | 1 | 2 | yes |
| A note on a state | 1 | about 22 | yes. It stands under its state |
| A `:` in the name of a box | 1 | 1 | yes |
| A label over more than one line | 1 | about 15 | yes |
| The shapes `[/ /]` and `{{ }}` | 1 | about 35, estimated | no |

Behind these stood others, seen when the first was gone: longer arrows such as `---->`, `a & b`, letters by number, colours by name. They are in the 150 lines as well. The totals are measured, 24, 30, 92 and 4 lines in 4 commits. "About" is my share of those.

**The faults in our first 25 pictures:** 3, all the same. In Cilium's large diagrams a box holds a name and then what it is. We break both into short lines, and they read as one text. To set the first line apart where the author wrote `<br/>` would be about 15 lines, estimated. It was not done.

**The second number: 71 of 85**, all 17 sequences, both states and 52 of 53 flowcharts. I judged 62 right and 9 readable with a fault, none wrong. New faults: where 6 or 7 arrows come to one small box from the side their heads lie over each other (3 pictures), names and small words run together (2), and YAML in a box loses its indent (1).

**What it means.** Your guides went 19 of 19, kaos 19 of 36 at first, and strangers 25 of 85. Each new author brings a few small things. An engine of our own is right if you accept that a block is shown as source now and then, and that we add 10 to 30 lines when it matters.

## 2. The other kinds, at the least

Nothing here is built, and all lines are my estimates. The kinds never appear in your work: 0 in kaos, 0 in the 19 blocks of the guides, 0 in the 60 blocks of all Markdown in this repository.

| Kind | Fresh | kaos and guides | The least that is worth drawing | Lines | What it leaves out |
|---|---|---|---|---|---|
| Git graph | 7 | 0 | A lane for each branch, a dot for each commit, tags, merges, cherry-picks | 140 | Turned words, its own order of lanes, types of commit |
| Gantt | 3 | 0 | A row for each task, a bar by day, sections, `after`, milestones | 170 | Hours, weekends, today, critical paths, other forms of date |
| Class | 2 | 0 | Boxes with 2 parts, members as they are written, the arrows with triangle and diamond | 180 | Namespaces, notes, numbers at the ends |
| ER | 0 | 0 | The boxes of a class, "1" and "many" as words on the line | 80, after class | Crow's feet, keys in their own column |
| Mindmap | 0 | 0 | The indented lines as a tree to the right, by the layout we have | 60 | Branches to both sides, icons, shapes |
| Journey | 0 | 0 | A row of boxes for each section, with the score as a number | 60 | Faces, a curve, colours for people |
| Timeline | 0 | 0 | A column for each date with its boxes under it | 55 | Colours by section, wrapped rows |
| Pie | 0 | 0 | Bars with their share, and no circle | 45 | The circle, which would be 25 more |

**Together about 790 lines, so the engine would grow by nearly half.** My advice is to build none. We can say plainly that these are not drawn.

**What the engine says today:** `line 1: "gantt" is not a kind of diagram that is drawn: flowchart, graph, sequenceDiagram and stateDiagram-v2 are`, with the source under it, and that is clear. In the test it was not clear for 4 blocks with settings on top, where it named `---` as the kind. Now it names the kind.

## 3. Why the library is so large

Counted with [a script](check/count-merman.py) over every `.rs` file of the 28 crates of merman 0.14.0 on this machine, with comments and empty lines. A part was given by the crate and the path of the file, so a file with a misleading name counts in the wrong row. **All: 1,301,179 lines, of which 473,258 are tests, benches and examples.**

| What | Lines without tests | Does a reader of a diagram need it? |
|---|---|---|
| Drawing: each of 35 kinds into SVG and into shapes | 303,071 | For the kinds that they read |
| Reading: the parsers of 35 kinds | 148,099 | The same |
| Placing: Shoal, its own engine | 72,205 | Yes, one engine |
| Placing: joining the engines to each kind | 71,736 | Less, with one engine |
| Placing: dagre, copied from Mermaid.js | 16,456 | No. It is there to put boxes where Mermaid does |
| Text drawings for a terminal | 92,366 | No |
| Themes and styles | 50,781 | Colours, yes. Ours has 100 lines for them |
| Text: sizes, line breaks, HTML, Markdown, formulas | 45,762 | Sizes and breaks |
| Help for editors: finding mistakes and mending them | 16,997 | No |
| The front that joins it all | 10,448 | A little |
| **Sum** | **827,921** | |

**By kind**, without the crates for terminals and editors: flowchart 87,444, class 29,279, state 28,909, sequence 20,312, ER 19,552, the 24 kinds that nobody asked about 198,891, and 294,847 that all kinds share.

**In plain words.**

1. It is not bloat in the sense of waste. It is a program for everybody, and we are one reader.
2. It reads 35 kinds of diagram. We read 3. For our 3 alone it has 136,665 lines of its own.
3. It wants to look like Mermaid.js, in 2 versions. 55,603 lines are in files that say so by name (parity, dagre, ELK, legacy, hand-drawn). The real number is higher.
4. To match, it must make the same choices, odd ones too: the same places, sizes, class names and CSS. Ours only has to be readable, so we choose what is simple.
5. It writes SVG that goes into web pages of strangers. So it checks for harmful content, repairs, and measures text without a browser. About 32,600 lines are for SVG alone. We hand plain shapes to ph view.
6. It has 3 ways to place boxes and several forms of output. We have one of each.
7. A third is tests. That is good, and it does not end up in the program.
8. It brings about 65 crates of others that ph view does not have: for HTML (`html5ever`), CSS (`cssparser`), YAML (`granit-parser`), JSON5, curves (`kurbo`), XML and hashes. We need none, since we read labels and colours by hand and refuse the rest.

**What the size buys** is what part 1 shows: 60 blocks of strangers and not 25.

## 4. A name

Asked on 2026-12-26 at the registries themselves: a name that they do not know counts as free. GitHub was searched for projects of that name. Nothing was registered. Trademarks were not looked into.

| Name | Why | crates.io | npm | What speaks against it |
|---|---|---|---|---|
| **sirenette** | A little siren, the small sister of a mermaid | free | free | Longer than others. Close to the Italian "sirenetta" |
| **mermini** | Mermaid, mini. Says it at once | free | free | One letter from `mermin`, which is taken on both. Leans on Mermaid's name |
| **tinymaid** | Tiny Mermaid, easy to say and to type | free | free | "Maid" alone means a servant |
| merlet | Short, a small mer- | free | free | A French family name. Says little |
| mermite | Mermaid and mite, something very small | free | free | Sounds like Marmite or termite |
| flowling | A small flow | free | free | A translator for Windows has it, 2 stars. Hides the sequences |
| boxarrow | What it draws | free | free | A small GitHub project has it, for just this: box-and-arrow diagrams |
| sketchline | Lines that are sketched | free | free | Some small projects. Sounds hand-drawn, which it is not |
| finlet | A small fin | free | free | 31 projects on GitHub, some for finance |
| drawmaid | Draws Mermaid | free | free | A project with 5 stars does nearly that with your voice |

**I recommend sirenette, then mermini, then tinymaid.** `sirenette` is the only one of the three that keeps clear of Mermaid's own name, and GitHub knows no project with it.

## 5. The check that a program does

Most of it was there: it saw arrows through boxes, through words and through the titles of groups, with the real font. New: words that stick out of their box, and a picture drawn at under 65%. Now it also fails, so it can stand in a script. That took 48 lines in [check.rs](../../../../../../micro-mermaid/draw/src/check.rs) and [main.rs](../../../../../../micro-mermaid/draw/src/main.rs).

- **The 36 of kaos: no fault.** The smallest is at 68%. So nothing was to be mended there, and after all changes the 36 pictures are byte for byte the same.
- **The 25 fresh ones, first time: no fault.**
- **After the mending it found 2 real faults:** 11 loose boxes stood in one row, at 56% and 61%. They stand in rows of 4 now, 4 lines.
- **It was wrong itself once:** it took the free corner of a round box for the box, in 6 blocks. Mended.
- **Can it fail?** I moved words, put titles in the middle and led arrows into boxes, each by hand. It found all three.
- In the older samples it finds 1: the test with 60 boxes is at 58%.

It does not see what I saw by eye: names that run into their text, heads that lie over each other, and colours that are hard to read.

To run it, from this folder: `cargo run --release --manifest-path ../../../../../../micro-mermaid/draw/Cargo.toml -- draw OUT samples/kaos/*.mmd`

## What was not checked

- The pictures were not compared with GitHub's own.
- The library's full SVG was not drawn, so its best number is not known.
- The library's pictures were judged less closely than ours: against the source by eye, without counting each arrow by a program.
- The crate that ph view would use is not changed by this. Nothing here is on main.
