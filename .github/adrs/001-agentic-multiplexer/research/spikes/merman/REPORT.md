# merman draws 5 of the 6 diagrams: the trial, 2026-12-26

The question: can the Rust library `merman` 0.14.0 turn the Mermaid blocks of the owner's guides into pictures that `ph-view` draws itself, and what does it cost? The proposal is [mermaid-in-ph-view.md](../../mermaid-in-ph-view.md). He approved its step 1, a download for a trial. Nothing in `view/` changed.

**The answer.** 5 of the 6 blocks are drawn as they are written, whole and readable. The sixth is refused because of 1 word, `actor`, and is drawn when that word is `participant`. A diagram takes about 5 to 9 ms. `ph-view` would grow from 0.7 MB to 8.9 to 16.5 MB, by how it is built. The part of merman that gives us shapes to draw refuses more of Mermaid than the proposal said.

## Index

- [The 6 diagrams](#the-6-diagrams)
- [What it refuses](#what-it-refuses)
- [What an error looks like](#what-an-error-looks-like)
- [One more kind each](#one-more-kind-each)
- [What it costs](#what-it-costs)
- [How it would sit in ph-view](#how-it-would-sit-in-ph-view)
- [What is still not known](#what-is-still-not-known)
- [The question](#the-question)
- [The crates](#the-crates)

## The 6 diagrams

Each is on a page as wide as the viewer's golden pictures (760), at 2 pixels a point, in the viewer's font and colours. Boxes, arrows and labels were counted in the picture against the source. A small check in the trial also looked for words that are cut off, words over words, and arrows through boxes. It found none in any of them.

**1. The global session, block 1: who talks to whom.** All 7 boxes, all 8 arrows, all 8 labels. No arrow crosses a box or another arrow. Good. The box for the ledger is drawn only since the trial sets how wide a label may be; see the next section.

![Global session 1](out/002-global-session-1.png)

**2. The global session, block 2: one round of the harness.** All 6 boxes, all 7 arrows, all 4 labels. No crossings. Good.

![Global session 2](out/002-global-session-2.png)

**3. The global session, block 3: the hooks.** All 7 boxes, all 10 arrows, all 5 labels. No crossings. It is too wide for the page and drawn at 82%, so its words are smaller than the text around it, and still easy to read. The arrow with the label "ends" is short, so little of its line shows.

![Global session 3](out/002-global-session-3.png)

**4. The global session, block 4: a yes, step by step. Not drawn as it is written.** merman reads it, and then refuses `actor You`, the stick figure. This is what the page would show:

![Global session 4, refused](out/002-global-session-4.png)

With `participant You` in place of `actor You`, and nothing else changed, it is drawn: all 5 participants, all 13 messages, the note. Nothing is cut off. It is drawn at 62%, since a sequence is not laid out narrower to fit a page. Its words are then about 9 points where the page has 15: readable, but small.

![Global session 4, with participant](out/002-global-session-4-participant.png)

**5. The plugins, block 1: a plugin and what ph does with it.** All 3 groups with their titles, all 9 boxes, all 5 arrows. No crossings. Good.

![Plugins 1](out/003-plugins-1.png)

**6. The plugins, block 2: a feed.** All 4 participants, all 7 messages, the note. Drawn at 82%. The dashed answer is dashed. Good.

![Plugins 2](out/003-plugins-2.png)

## What it refuses

merman has 2 ways out: SVG, which covers nearly all of Mermaid, and the list of shapes that we would draw. The list covers less. A block outside it is refused with a short code, never drawn wrong or in part. The proposal did not know this.

It also refuses every flowchart, sequence and class diagram until it is given 3 settings: the look `classic`, plain labels, and the theme `default`. The trial sets them, and a document needs nothing.

Tried with tiny blocks, one thing each:

| | Drawn | Refused |
|---|---|---|
| Flowchart | groups, groups in groups, an arrow to a group, 9 shapes of box, dotted and thick arrows, `<-->`, `<br/>`, accents and Japanese, the colours of `classDef`, `style` and `linkStyle`. `click` is accepted | an arrow from a box to itself, `--x`, `--o`, bold in a label, `<name>` in a label, `&` or `&amp;` in a label |
| Sequence | notes, `loop`, `alt`, `activate`, `autonumber`, a message to oneself, `<br/>` | `actor`, `-x`, `-)`, `box`, `create`, messages that wrap |

**A trap with hyphens.** If a label must break at a hyphen inside a word, the whole block is refused. Block 1 was, for `mandate-ledger.md: every yes it gave`. The trial now allows labels as wide as Mermaid's own setting (200), and it passes. A longer word with a hyphen could still meet it.

## What an error looks like

merman gives a code, the kind of diagram, a message, and for the errors in the text a place, from which the trial makes the line.

| The block | What merman says | Line |
|---|---|---|
| A label that does not end | `Diagram parse error (flowchart-v2): Unterminated node label (missing "]")` | 3, right |
| A group without `end` | `Diagram parse error (flowchart-v2): unexpected end of input; expected "end"` | 6, just after the last line |
| A message to nobody | `Diagram parse error (sequence): unexpected text; expected plus, minus, central, actor` | 4, right |
| A mindmap, not built in | ``Unsupported diagram type: mindmap; enable the `diagram-mindmap` or `all-diagrams` Cargo feature`` | none |
| `flowchat`, a typing error | `no Mermaid diagram detected` | none |
| `actor`, as above | ``SVG output profile `native-compact` is unsupported: actor-kind-or-interaction`` | none |

The first 3 can be shown as they are. The last 3 need words of our own. The page the proposal describes, a line and then the source:

![A label that does not end](out/error-label.png)

![A kind that is not built in](out/error-kind.png)

The others: [no end](out/error-end.png), [a message to nobody](out/error-sequence.png), [a typing error](out/error-word.png).

## One more kind each

**State.** All 3 states, the start, the end and 6 arrows. Good.

![State](out/state.png)

**Class.** All 3 classes with their lines. 1 flaw: "holds" and "many" stand so close that the line between them and the box Pane is not seen.

![Class](out/class.png)

**ER.** All 3 tables, both relations with their signs. Good.

![ER](out/er.png)

**Gantt.** All 4 tasks, 2 sections, the dates. Good.

![Gantt](out/gantt.png)

## What it costs

**The download.** 105 crates, 15.1 MB, all from crates.io, in the trial's own folder (109 MB unpacked, with the index). `~/.cargo` was not touched.

| | Crates | MB |
|---|---|---|
| New for `ph-view` and on the proposal's list | 81 of 81, same versions | 11.3 |
| New and not on the list, used by the build | 2: `base64` 0.23.1, `cpufeatures` 0.3.2 | 0.1 |
| New and not on the list, fetched but not used | 10, all merman's own | 1.7 |
| What `ph-view` has already, fetched again for the separate folder | 12 | 2.0 |

The 2 are small and under MIT or Apache-2.0, so they were within what the trial could fetch. The 10 were not expected: a count from the index, made before the download, said that Cargo would leave them out. They are parts of merman for output as text, for editors and for charts. Cargo writes them into the lock file and fetched them with `cargo tree`. They are small and under the same licence, and none is compiled. The lock file also names 2 for other systems, `windows-link` and `redox_syscall`, which were not fetched.

**Licences.** All as the proposal says: MIT, Apache-2.0, Zlib, Unicode and the like, and 3 under MPL-2.0. No crate comes from git, holds a program, or has a build script that fetches something: the scripts were searched before the first build.

**The size of the program.** The same trial, with and without merman. `ph-view` is about the size of the first column.

| Built | Without | Flowchart and sequence | All 6 kinds |
|---|---|---|---|
| As `ph-view` is built today | 0.7 MB | 12.7 MB | 16.5 MB |
| With link-time optimisation | 0.7 MB | not measured | 14.0 MB |
| The same, and for size (`opt-level = "s"`); blocks 1 to 3 were drawn just as fast | not measured | 8.9 MB | not measured |

**The time to build**, cold: 4 min 30 s, at 2 jobs and low priority, as `heavy` runs it, while other work ran.

**The time to draw**, the median of 10, in ms, on this Mac while other work ran. Block 4 is the one with `participant`.

| Block | Read and lay out | Shapes and labels | Into the page | All |
|---|---|---|---|---|
| Global session 1 | 3.2 | 2.2 | 1.1 | 6.5 |
| Global session 2 | 4.4 | 2.0 | 0.9 | 7.3 |
| Global session 3 | 5.1 | 2.6 | 0.9 | 8.6 |
| Global session 4 | 3.9 | 2.2 | 1.0 | 7.0 |
| Plugins 1 | 2.2 | 2.6 | 0.8 | 5.6 |
| Plugins 2 | 2.1 | 1.9 | 0.8 | 4.9 |

The first diagram of a run takes about 9 ms more, once. Setting up takes 0.6 ms. The proposal's half a millisecond was merman's own number, to SVG, with its own measuring of text.

**Memory**, at its highest, for all 6 one after the other: 52 MB. The same blocks drawn as code, without merman: 42 MB.

## How it would sit in ph-view

- **The shapes and texts are as hoped.** merman gives rectangles, circles, polygons, paths and lines of text with their places and colours. Arrowheads come as plain paths when asked for.
- **Nothing fights Core Text.** There is no font and no text shaper among the crates. merman asks us how wide a line of text is, and the trial answers with the viewer's own code. That is why every label fits its box.
- **The viewer's side is about 330 lines**, where the proposal said 250. That holds the colours, the drawing and the page for an error. The trial includes the viewer's source as it is, so its fonts, lines and drawing are the real ones. Only the 14 lines that write a PNG are a copy.
- **Labels are text of the page.** They are put into the viewer's map as other lines are, so selecting and searching them should work. This was not tried.
- **A crash.** The trial catches one, which needs a release build without `panic = "abort"`, as the proposal says. merman never crashed, so this was not seen to work.

## What is still not known

- How near the pictures are to those on GitHub. They were not compared.
- How it looks in the pager: selecting, searching, notes on a block, a narrow pane, a page with many diagrams.
- A light page. Only the dark one was tried.
- Whether merman's list of shapes will cover `actor` and the others one day.
- How it does with much larger diagrams than these.

## The question

**Does merman become a dependency of `ph-view`?**

- **Yes:** he sees diagrams like these in `ph view`, `ph-view` becomes a program of 8.9 to 16.5 MB, and a block that merman refuses is shown as its source with a line that says so.
- **No:** Mermaid blocks stay as code in `ph view`, and the way left in the proposal is our own drawing of flowcharts and sequences, about 2,000 to 2,500 lines, with nothing downloaded.

## The crates

As Cargo resolved them for this Mac, without the 12 that `ph-view` has already.

| Crate | Version | KB | Licence | On the list | Used by the build |
|---|---|---|---|---|---|
| `arrayvec` | 0.7.9 | 35 | MIT OR Apache-2.0 | yes | yes |
| `autocfg` | 1.5.2 | 19 | Apache-2.0 OR MIT | yes | yes |
| `base64` | 0.23.1 | 94 | MIT OR Apache-2.0 | **no** | yes |
| `block-buffer` | 0.12.3 | 16 | MIT OR Apache-2.0 | yes | yes |
| `cfg-if` | 1.0.5 | 10 | MIT OR Apache-2.0 | yes | yes |
| `const-oid` | 0.10.3 | 62 | Apache-2.0 OR MIT | yes | yes |
| `cpufeatures` | 0.3.2 | 26 | MIT OR Apache-2.0 | **no** | yes |
| `crypto-common` | 0.2.2 | 15 | MIT OR Apache-2.0 | yes | yes |
| `cssparser` | 0.38.0 | 57 | MPL-2.0 | yes | yes |
| `cssparser-macros` | 0.7.1 | 8 | MPL-2.0 | yes | yes |
| `data-url` | 0.3.2 | 24 | MIT OR Apache-2.0 | yes | yes |
| `digest` | 0.11.3 | 29 | MIT OR Apache-2.0 | yes | yes |
| `dtoa` | 1.0.11 | 21 | MIT OR Apache-2.0 | yes | yes |
| `dtoa-short` | 0.3.5 | 8 | MPL-2.0 | yes | yes |
| `dugong` | 0.14.0 | 175 | MIT OR Apache-2.0 | **no** | no |
| `dugong-graphlib` | 0.14.0 | 53 | MIT OR Apache-2.0 | **no** | no |
| `equivalent` | 1.0.3 | 7 | Apache-2.0 OR MIT | yes | yes |
| `euclid` | 0.22.14 | 88 | MIT OR Apache-2.0 | yes | yes |
| `fastrand` | 2.5.0 | 21 | Apache-2.0 OR MIT | yes | yes |
| `granit-parser` | 3.1.1 | 333 | MIT OR Apache-2.0 | yes | yes |
| `hashbrown` | 0.17.2 | 156 | MIT OR Apache-2.0 | yes | yes |
| `html5ever` | 0.40.1 | 86 | MIT OR Apache-2.0 | yes | yes |
| `hybrid-array` | 0.4.16 | 37 | MIT OR Apache-2.0 | yes | yes |
| `imagesize` | 0.15.0 | 30 | MIT | yes | yes |
| `indexmap` | 2.15.0 | 106 | Apache-2.0 OR MIT | yes | yes |
| `itoa` | 1.0.19 | 16 | MIT OR Apache-2.0 | yes | yes |
| `json5` | 1.3.8 | 79 | MIT | yes | yes |
| `kurbo` | 0.13.2 | 229 | Apache-2.0 OR MIT | yes | yes |
| `lock_api` | 0.4.14 | 29 | MIT OR Apache-2.0 | yes | yes |
| `log` | 0.4.35 | 54 | MIT OR Apache-2.0 | yes | yes |
| `markup5ever` | 0.40.0 | 19 | MIT OR Apache-2.0 | yes | yes |
| `merman` | 0.14.0 | 497 | MIT OR Apache-2.0 | yes | yes |
| `merman-analysis` | 0.14.0 | 190 | MIT OR Apache-2.0 | **no** | no |
| `merman-ascii` | 0.14.0 | 118 | MIT OR Apache-2.0 | **no** | no |
| `merman-ascii-core` | 0.14.0 | 140 | MIT OR Apache-2.0 | **no** | no |
| `merman-ascii-graph` | 0.14.0 | 465 | MIT OR Apache-2.0 | **no** | no |
| `merman-ascii-sequence` | 0.14.0 | 94 | MIT OR Apache-2.0 | **no** | no |
| `merman-ascii-structured` | 0.14.0 | 126 | MIT OR Apache-2.0 | **no** | no |
| `merman-core` | 0.14.0 | 864 | MIT OR Apache-2.0 | yes | yes |
| `merman-core-flow` | 0.14.0 | 140 | MIT OR Apache-2.0 | yes | yes |
| `merman-core-graph` | 0.14.0 | 213 | MIT OR Apache-2.0 | yes | yes |
| `merman-core-preprocess` | 0.14.0 | 100 | MIT OR Apache-2.0 | yes | yes |
| `merman-core-sequence` | 0.14.0 | 68 | MIT OR Apache-2.0 | yes | yes |
| `merman-core-structured` | 0.14.0 | 209 | MIT OR Apache-2.0 | yes | yes |
| `merman-editor-core` | 0.14.0 | 82 | MIT OR Apache-2.0 | **no** | no |
| `merman-layout-shoal` | 0.14.0 | 871 | MIT OR Apache-2.0 | yes | yes |
| `merman-markup` | 0.14.0 | 70 | MIT OR Apache-2.0 | yes | yes |
| `merman-model` | 0.14.0 | 321 | MIT OR Apache-2.0 | yes | yes |
| `merman-render` | 0.14.0 | 757 | MIT OR Apache-2.0 | yes | yes |
| `merman-render-charts` | 0.14.0 | 275 | MIT OR Apache-2.0 | **no** | no |
| `merman-render-core` | 0.14.0 | 1293 | MIT OR Apache-2.0 | yes | yes |
| `merman-render-flow` | 0.14.0 | 640 | MIT OR Apache-2.0 | yes | yes |
| `merman-render-graph` | 0.14.0 | 974 | MIT OR Apache-2.0 | yes | yes |
| `merman-render-sequence` | 0.14.0 | 264 | MIT OR Apache-2.0 | yes | yes |
| `merman-render-structured` | 0.14.0 | 418 | MIT OR Apache-2.0 | yes | yes |
| `merman-theme-contract` | 0.14.0 | 88 | MIT OR Apache-2.0 | yes | yes |
| `merman-unicode-linebreak` | 0.14.0 | 21 | Apache-2.0 | yes | yes |
| `new_debug_unreachable` | 1.0.6 | 3 | MIT | yes | yes |
| `num-traits` | 0.2.19 | 52 | MIT OR Apache-2.0 | yes | yes |
| `parking_lot` | 0.12.5 | 47 | MIT OR Apache-2.0 | yes | yes |
| `parking_lot_core` | 0.9.12 | 34 | MIT OR Apache-2.0 | yes | yes |
| `phf` | 0.14.0 | 27 | MIT | yes | yes |
| `phf_codegen` | 0.14.0 | 17 | MIT | yes | yes |
| `phf_generator` | 0.14.0 | 20 | MIT | yes | yes |
| `phf_shared` | 0.14.0 | 20 | MIT | yes | yes |
| `polycool` | 0.4.0 | 23 | MIT OR Apache-2.0 | yes | yes |
| `precomputed-hash` | 0.1.1 | 2 | MIT | yes | yes |
| `proc-macro2` | 1.0.109 | 60 | MIT OR Apache-2.0 | yes | yes |
| `quick-xml` | 0.42.0 | 233 | MIT | yes | yes |
| `quote` | 1.0.47 | 32 | MIT OR Apache-2.0 | yes | yes |
| `rustc-hash` | 2.1.5 | 16 | Apache-2.0 OR MIT | yes | yes |
| `ryu-js` | 1.0.4 | 74 | Apache-2.0 OR BSL-1.0 | yes | yes |
| `scopeguard` | 1.2.0 | 12 | MIT OR Apache-2.0 | yes | yes |
| `serde` | 1.0.230 | 83 | MIT OR Apache-2.0 | yes | yes |
| `serde_core` | 1.0.230 | 62 | MIT OR Apache-2.0 | yes | yes |
| `serde_derive` | 1.0.230 | 60 | MIT OR Apache-2.0 | yes | yes |
| `serde_json` | 1.0.157 | 160 | MIT OR Apache-2.0 | yes | yes |
| `serde_path_to_error` | 0.1.20 | 18 | MIT OR Apache-2.0 | yes | yes |
| `sha2` | 0.11.3 | 34 | MIT OR Apache-2.0 | yes | yes |
| `siphasher` | 1.0.6 | 16 | MIT OR Apache-2.0 | yes | yes |
| `smallvec` | 1.16.7 | 37 | MIT OR Apache-2.0 | yes | yes |
| `string_cache` | 0.11.0 | 18 | MIT OR Apache-2.0 | yes | yes |
| `string_cache_codegen` | 0.11.2 | 10 | MIT OR Apache-2.0 | yes | yes |
| `svgtypes` | 0.16.2 | 47 | Apache-2.0 OR MIT | yes | yes |
| `syn` | 3.0.10 | 314 | MIT OR Apache-2.0 | yes | yes |
| `tendril` | 0.5.1 | 46 | MIT OR Apache-2.0 | yes | yes |
| `thiserror` | 2.0.24 | 30 | MIT OR Apache-2.0 | yes | yes |
| `thiserror-impl` | 2.0.24 | 22 | MIT OR Apache-2.0 | yes | yes |
| `typenum` | 1.20.1 | 105 | MIT OR Apache-2.0 | yes | yes |
| `ucd-trie` | 0.1.8 | 48 | MIT OR Apache-2.0 | yes | yes |
| `unicode-ident` | 1.0.27 | 49 | (MIT OR Apache-2.0) AND Unicode-3.0 | yes | yes |
| `web_atoms` | 0.3.0 | 28 | MIT OR Apache-2.0 | yes | yes |
| `zmij` | 1.0.23 | 29 | MIT | yes | yes |

## To run it again

From the root of the worktree. The download is in its `tmp/`.

```sh
export CARGO_HOME=$PWD/tmp/cargo-home CARGO_TARGET_DIR=$PWD/tmp/target-cold
cd .github/adrs/001-agentic-multiplexer/research/spikes/merman
cargo build --release --locked --offline --target aarch64-apple-darwin
$CARGO_TARGET_DIR/aarch64-apple-darwin/release/merman-spike draw out ../../../../002-global-session/GETTING-STARTED.md ../../../../003-plugins/GETTING-STARTED.md
```
