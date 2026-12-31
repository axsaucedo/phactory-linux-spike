# Mermaid in `ph view`: a proposal

Written 2026-12-26. Every web fact was read that day, at the source named. Nothing was downloaded, installed or built, so nothing here was tried. Waits for the owner's yes or no.

**Decided the same day:** not merman but an engine of our own, [micro-mermaid](../../../../micro-mermaid), after [two trials](spikes/micro-mermaid/REPORT.md). It is in `ph view` since then: see `adrs/client.md`.

## 1. The ask

The owner, reading a guide in `ph view`: "why is this a strange ascii diagram and not mermaid diagram?" and "again diagrams in ascii? needs to be mermaid always". So `ph view` must draw a ` ```mermaid ` block as a picture.

What his documents use: every Mermaid block in this repository's Markdown and in the guide he read is a `flowchart` (some with subgraphs) or a `sequenceDiagram` (some with notes). The guides for the leads and for the plugins are among them. State, class, ER and Gantt appear nowhere yet.

## 2. The options

| Option | Alive, licence | What it adds | Kinds, output | Speed, errors | Verdict |
|---|---|---|---|---|---|
| **1a. `merman`**, a Rust library [1] | 0.14.0 of 25 December, 48 releases since February, 1 open issue. Nearly all by 1 person. MIT or Apache-2.0. Zed uses it. | 81 new crates, 11.3 MB to download [2]. Their test program with 9 kinds is 15.9 MiB [3]; `ph-view` is 0.8 MB today. | 35 kinds, all 6 we asked about, subgraphs too. Gives SVG, or **a list of shapes and texts that we draw ourselves**. | About 0.5 ms for 12 nodes in 6 groups [4]. Typed errors, many with the place. | **Yes** |
| 1b. `mermaid-rs-renderer` (`mmdr`), Rust [5] | 0.3.1 of 6 July, 33 open issues. MIT. | 30 new crates, 3.7 MB; 75 and 6.3 MB with its PNG output [2]. | 23 kinds. SVG or PNG. | 1.5 ms a flowchart. **It drops parts without an error:** `A[don't] --> B` draws nothing (issue 177), a chain with a labelled edge loses a node (178). | No: a picture that is wrong and does not say so |
| 1c. Other Rust ones [6] | `selkie-rs`, `sebastian`, `mmdflux`, `fermaid`, Warp's `mermaid-to-svg`: 0 to 83 stars. Warp's is not on crates.io and calls all but flowcharts experimental. | Not counted | SVG | Not read further | No |
| 2. `mermaid-cli` (`mmdc`), the official tool [7] | 12.2.0 of 2 November. MIT. | Node 22 and a Chrome through Puppeteer: 106 MB (headless shell) to 202 MB (Chrome), zipped. | All kinds, as Mermaid draws them. SVG, PNG. | About 2 s a block [5] | **Ruled out.** It is Node driving a browser. |
| 3. JavaScript without a browser [8] | Real since this month: Mermaid 13.0.0 (16 December) has a core that needs no page. `pele` 1.13.0 is a small rewrite. MIT. | A JavaScript engine in `ph-view` (`rquickjs`, C code), 2.4 MB (`pele`) to 16.7 MB (Mermaid) of unpacked JavaScript, and `resvg` for SVG: 69 new crates, 5.6 MB [2]. | All kinds. SVG only. | Nobody seems to have run it in such an engine: not confirmed | No: a second language and an engine, for the same picture |
| 4. Our own, in `view/` | Ours | No crate. About 2,000 to 2,500 lines; the whole of `view/src` is 2,242 today. | Flowchart and sequence only | Fast. Errors as good as we make them | Second choice |
| 5. A service (Kroki, mermaid.ink) | | | | | Out: his documents would leave the machine |
| 6. Not drawn, only coloured as code | | | | | Out: it is not what he asked |

**On `resvg`:** it turns SVG into pixels, is alive (0.51.0 of 7 December, Apache-2.0 or MIT), and is what every option that gives only SVG needs. Option 1a does not need it.

**On option 4:** a sequence diagram is simple, about 400 lines: columns and rows. The flowchart is the hard part. The method is layered layout (Sugiyama): break cycles, give each node a layer, order the layers so that few arrows cross, set positions (Brandes and Köpf), route the arrows. Boxes round groups touch every step. Warp's Rust copy of Dagre, the library Mermaid long used, has 3,769 lines for that alone, and 3,649 more to fit Mermaid to it [6]. Ours would be smaller because it would be worse: arrows through boxes in larger diagrams, 5 or 6 shapes, no `classDef`.

## 3. Recommendation: `merman` as a library, drawn by us

It hands us rectangles, paths and texts with their places, so Core Graphics and Core Text draw a diagram as they draw the page: no SVG, no second set of fonts, and labels that can be selected, searched and given a note like other text. It reads the 2 kinds his guides use and the 4 they may use next, and refuses what it cannot draw where `mmdr` stays silent. It is called in the process, about half a millisecond a block, so no helper program and no cache are needed.

**What speaks against it.** `ph-view` goes from 12 crates of others to 93 and may grow from 0.8 MB to 10 MB or more. One person wrote over 11,000 commits in 10 months, so hardly anyone else has read it, and its interface may move: we would pin the exact version. 0.14.0 is 1 day old. It needs Rust 1.95, which is just what this Mac has. Its small build (35 crates) does not help: it refuses subgraphs [3]. And it is much machinery for 2 kinds of picture. We take it because the simpler way, our own, costs a second `ph-view` of layout code to look after.

**If he says no:** option 4, flowchart and sequence only, nothing to download.

## 4. What he would approve

1. **Download, for a trial in `./tmp`:** the crate `merman` 0.14.0 (0.5 MB) and the 80 crates it needs, from crates.io, 11.3 MB in all. Every one is in the list at the end with its version and size. Yes or no?
2. **After the trial, with its pictures and the real size of `ph-view` in front of him:** the dependency in `view/Cargo.toml`. Yes or no?

No program is installed, and no Node, browser or font. If Cargo asks for a crate that is not in the list, the work stops and he is asked again. The list is for this Mac: plain `cargo fetch`, as in `make setup`, may also take crates for other systems, and the trial will say which.

**What enters the repository:** 1 line in `view/Cargo.toml` (below), `view/Cargo.lock`, and the drawing code. `ph` and its daemon get nothing.

```toml
merman = { version = "=0.14.0", default-features = false, features = ["diagram-flowchart", "diagram-sequence", "diagram-state", "diagram-class", "diagram-er", "diagram-gantt", "layout-shoal", "draw-list"] }
```

**Licences.** All fit an Apache-2.0 project. `NOTICE` says today that every crate is under MIT, Apache-2.0 or Zlib. That stops being true, so it must add: 3 crates under MPL-2.0 (`cssparser`, `cssparser-macros`, `dtoa-short`), used unchanged, with where their source is; and that merman contains translations of other projects, Mermaid among them. Its `THIRD_PARTY_NOTICES.md` names 24 for a build like ours, and their texts go with a binary release. The part under EPL-2.0 (ELK) is off and must stay off.

## 5. The plan

1. **Trial in `./tmp`:** every Mermaid block of his guides through the library, as pictures, and the size of the program. Stop if a block fails or looks bad.
2. **Build:** a new `view/src/mermaid.rs`, about 250 lines: Core Text measures the labels, the colours are the page's, and a diagram that is too wide is first laid out narrower and then made smaller. The release build of `ph-view` must stop using `panic = "abort"`, so that a crash in the library costs one block and not the page he is reading.
3. **Tests:** golden pages like the 3 there are: a flowchart with subgraphs, a sequence with notes, and a page with a broken block and an unknown kind. A workflow opens such a page.
4. **Documents:** `adrs/client.md`, `adrs/features.md`, `NOTICE`, and a page in `kb/`.
5. **How long:** about 45 minutes of an agent's time, most of it builds, tests and looking at pictures.

## 6. When a block is not drawn

He never sees an empty space. He sees the block as code, as today, with 1 line above it in the colour of a warning:

- An error: `This diagram has an error, line 4: ...` with the library's own words. If it gives no line, the message alone.
- A kind that is not built in: `ph view does not draw "mindmap" diagrams. This is the source.`
- Too large, or a crash in the library: the same, and it says which.

## 7. How to write a document for both `ph view` and GitHub

- Use ` ```mermaid ` and only `flowchart` or `sequenceDiagram`, unless another kind says it better.
- Quote labels, `a["like this"]`, and break lines with `<br/>`. No other HTML, no `click`, no Markdown in labels.
- No themes, no `%%{init}%%`, no colours: the page may be light or dark.
- Prefer `flowchart TD`, and about 12 nodes at most. A wide one becomes small in a narrow pane.
- Use old, plain syntax. GitHub draws with a version of its own, which a block with only the word `info` shows [9].
- Say in 1 sentence before the diagram what it shows, for whoever sees only text.

## 8. What is not known

- How merman's pictures look with our fonts and colours, and how near they are to GitHub's. It uses a layout of its own (Shoal), so the same block will not be placed the same.
- The size of `ph-view` with it. 15.9 MiB is their program with 9 kinds and their settings.
- Whether the line in section 4 builds as written: it was read from their `Cargo.toml`, not tried.
- Whether labels measured by Core Text fit every kind of box. The interface for it exists, and their tests use it for SVG.
- Whether every error gives a line. Many carry a place in the text, not all.
- Which Mermaid version GitHub runs today.

## Sources

All read 2026-12-26.

1. [github.com/Latias94/merman](https://github.com/Latias94/merman) at `v0.14.0`: README, `docs/rendering/DRAW_LIST.md`, `docs/FEATURES.md`, `CHANGELOG.md`, `THIRD_PARTY_NOTICES.md`, the crate sources. Releases, issues and commits from GitHub's API. Zed: `Cargo.toml` on its main branch (it pins 0.12.2) and pull request 57644.
2. Our count, from the crates.io index: the crates needed on an Apple Silicon Mac with these features, less those `ph-view` has already. Sizes are of the compressed files. Not checked with Cargo.
3. merman `docs/integrations/SCENARIO_TIERS.md` and its receipt; for the refusal, `crates/merman-render-flow/src/lean.rs`.
4. merman `docs/performance/2026-12-04-shoal.md`, their own measurement on an M4 Pro, to SVG.
5. [github.com/1jehuang/mermaid-rs-renderer](https://github.com/1jehuang/mermaid-rs-renderer): README, issues 177, 178, 179, 181. Speeds, also that of `mmdc`, are its own, on Linux.
6. GitHub's API and crates.io for each. Lines counted in [github.com/warpdotdev/mermaid-to-svg](https://github.com/warpdotdev/mermaid-to-svg), `crates/dagre_rust/src` and `src/layout.rs`.
7. [@mermaid-js/mermaid-cli](https://www.npmjs.com/package/@mermaid-js/mermaid-cli) in the npm registry; sizes from Google's Chrome for Testing downloads, version 159.
8. [Mermaid 13.0.0 release notes](https://github.com/mermaid-js/mermaid/releases/tag/mermaid%4013.0.0), [pele](https://www.npmjs.com/package/pele) in the npm registry, [rquickjs](https://crates.io/crates/rquickjs) and [resvg](https://crates.io/crates/resvg) on crates.io.
9. GitHub's documentation, "Creating diagrams".

## The download, crate by crate

From crates.io, name, version and size in KB.

**merman's own, 18:** `merman` 0.14.0 (497), `merman-core` 0.14.0 (864), `merman-core-flow` 0.14.0 (140), `merman-core-graph` 0.14.0 (213), `merman-core-preprocess` 0.14.0 (100), `merman-core-sequence` 0.14.0 (68), `merman-core-structured` 0.14.0 (209), `merman-layout-shoal` 0.14.0 (871), `merman-markup` 0.14.0 (70), `merman-model` 0.14.0 (321), `merman-render` 0.14.0 (757), `merman-render-core` 0.14.0 (1293), `merman-render-flow` 0.14.0 (640), `merman-render-graph` 0.14.0 (974), `merman-render-sequence` 0.14.0 (264), `merman-render-structured` 0.14.0 (418), `merman-theme-contract` 0.14.0 (88), `merman-unicode-linebreak` 0.14.0 (21).

**Others, 63:** `arrayvec` 0.7.9 (35), `autocfg` 1.5.2 (19), `block-buffer` 0.12.3 (16), `cfg-if` 1.0.5 (10), `const-oid` 0.10.3 (62), `crypto-common` 0.2.2 (15), `cssparser` 0.38.0 (57), `cssparser-macros` 0.7.1 (8), `data-url` 0.3.2 (24), `digest` 0.11.3 (29), `dtoa` 1.0.11 (21), `dtoa-short` 0.3.5 (8), `equivalent` 1.0.3 (7), `euclid` 0.22.14 (88), `fastrand` 2.5.0 (21), `granit-parser` 3.1.1 (333), `hashbrown` 0.17.2 (156), `html5ever` 0.40.1 (86), `hybrid-array` 0.4.16 (37), `imagesize` 0.15.0 (30), `indexmap` 2.15.0 (106), `itoa` 1.0.19 (16), `json5` 1.3.8 (79), `kurbo` 0.13.2 (229), `lock_api` 0.4.14 (29), `log` 0.4.35 (54), `markup5ever` 0.40.0 (19), `new_debug_unreachable` 1.0.6 (3), `num-traits` 0.2.19 (52), `parking_lot` 0.12.5 (47), `parking_lot_core` 0.9.12 (34), `phf` 0.14.0 (27), `phf_codegen` 0.14.0 (17), `phf_generator` 0.14.0 (20), `phf_shared` 0.14.0 (20), `polycool` 0.4.0 (23), `precomputed-hash` 0.1.1 (2), `proc-macro2` 1.0.109 (60), `quick-xml` 0.42.0 (233), `quote` 1.0.47 (32), `rustc-hash` 2.1.5 (16), `ryu-js` 1.0.4 (74), `scopeguard` 1.2.0 (12), `serde` 1.0.230 (83), `serde_core` 1.0.230 (62), `serde_derive` 1.0.230 (60), `serde_json` 1.0.157 (160), `serde_path_to_error` 0.1.20 (18), `sha2` 0.11.3 (34), `siphasher` 1.0.6 (16), `smallvec` 1.16.7 (37), `string_cache` 0.11.0 (18), `string_cache_codegen` 0.11.2 (10), `svgtypes` 0.16.2 (47), `syn` 3.0.10 (314), `tendril` 0.5.1 (46), `thiserror` 2.0.24 (30), `thiserror-impl` 2.0.24 (22), `typenum` 1.20.1 (105), `ucd-trie` 0.1.8 (48), `unicode-ident` 1.0.27 (49), `web_atoms` 0.3.0 (28), `zmij` 1.0.23 (29).
