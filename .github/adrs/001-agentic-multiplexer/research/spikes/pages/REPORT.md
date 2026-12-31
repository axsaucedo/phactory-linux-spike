# Spike: pages written as content only

Worker: claude-opus-5-6, 23 December 2026. Branch `spike/pages`. Nothing in `docs/` was changed.

## Verdict

Take the small Python build: one tested `pages.js` and `pages.css`, plus Markdown with five tags. Don't take Astro.

1. What makes a page safe to change is the one shared script and its one browser test. All three candidates use the same script, so the framework adds nothing to that part.
2. Astro does work, but it costs 143 MB and 186 packages, builds more slowly, and stops on a plain `{name}` in the text. The Python build is 39 lines with one direct dependency.
3. The no-build page works too and is the lightest. But it isn't one file, and it can't quote our source code, so it doesn't fit the walkthrough.

**The premise is only half right.** The content of the review page is already apart from its code. It had 12 changes after the first version (merges not counted), and 9 of them left `page.html` alone. The three that changed it changed how the page itself works or looks, for example "keep my answers as boxes I can't edit". No tool makes a new behaviour free. What was missing is a kept test: each of those needed its proof made again by hand. That test now exists and takes about 5 seconds.

So a content change needs a build and no proof in a browser. One gap is left to close first: a few typing slips show only as a red box on the page, and the build should stop for them too (see Risks). A new behaviour is one edit in `pages.js` and one run of the test.

## Measures

| | Python build | No build | Astro 7.5.3 with MDX |
|---|---|---|---|
| Own code beside the shared part | 39 lines, 1 file | 6 lines, 1 file, plus 1 line at the top of each page | 40 lines, 5 files |
| Shared part | `pages.js` 267 lines, `pages.css` 56 lines | the same | the same |
| Dependencies | markdown-it-py (and its one dependency), fetched by `uv` | `marked`, 67 KB, copied in | 186 packages |
| Install | about 1 MB | none | 143 MB, 18 s |
| Build | 0.3 s for all 30 cards; 0.5 to 1.3 s the first time | none | 2.5 s for the two small pages |
| One self-contained file | yes, 37 KB for the slice | no: the page and four files next to it | yes, 37 KB |
| Opens from `file://` | yes | yes | yes |
| Code quoted from the source | yes, and the build stops if a noted line is gone | no, the agent pastes it and it goes stale | yes, and the build stops |
| A mistake in the content | the build stops, or a red box at the top of the page | red box only | the build stops, or the red box |
| Browser checks passed | 43 | 45 | 40 |

The counts differ because some mistakes stop the build in one candidate and show on the page in another. The four checks for typing slips were not run for Astro.

## Can a content change break his saved answers?

Not in any case we tried. `test.py` was written once and runs against all three. It starts on the page of today, ticks, picks and writes there, puts the new page in its place, and then changes the content.

- **Reorder, add a card, reword the amber line:** nothing moves.
- **Reword a card:** only that card loses its tick. It says "changed since you reviewed", and its pick and comment stay.
- **Delete a card:** what he wrote still comes along in "Copy my review", under "NO LONGER ON THE PAGE".
- **Next round:** what he wrote becomes a read-only box, once, with an empty box under it.
- **Two tabs:** both answers are kept.

One rule remains for the agent: never change an `id` or the page's `key`. With a changed id the words survive in the copy, but they leave the card. With a changed key the page starts empty.

We also broke `pages.js` on purpose in six ways. The test failed for five. The sixth removed the re-read before a save. The page still behaved, because the browser's storage event does the same job, and with both gone the test failed.

**His present answers carry over.** The key and the shape stay the same. Ticks hang on a hash of the text, and that hash is now computed differently, so the move writes `was="old:new"` on each card once. The test proves this for the four open cards of the slice.

The hash is the same in all three candidates, so a later change of tool would not cost him his ticks.

## What an agent writes

Python and no build, the same text (`python/review.md`):

```md
<review-card id="try-sidebar">

### 7. The sidebar

> Use both for a few days, then pick one.

The same list as the overview, always in view at the left.

#### How to try it

1. Press [[C-a g]] to open it and go into it.
2. Make it wider or narrower:
   ```sh
   ph look width=40
   ```

#### Your pick

- [both] Keep both
- [popup] Only the overview, [[C-a w]] (recommended)

</review-card>
```

Astro (`astro/src/pages/review.mdx`): the body is the same, the head becomes attributes:

```mdx
<Card id="try-sidebar" n="7" title="The sidebar" ask="Use both for a few days, then pick one.">

The same list as the overview, always in view at the left.

...

</Card>
```

To change a card, edit its words. To settle one, move it to the closed section as a `<review-row>` with the same id. Text in a quote (`>`) can change without costing him the tick. Any other text can't.

Code with notes. The build puts the code in:

```md
<code-notes src="src/core/saved.rs" item="Core::save">

- `if self.cfg.state_path` During a shutdown the panes are closing. Saving now would forget them.
- `let tmp = format!(` Write to a temporary file, then rename it over the old one.

</code-notes>
```

## Moving over

**Review page: do it.** We estimate 15 to 20 minutes of agent time. `convert.py` already turns today's `items.toml` into this form: all 30 cards arrive in the same order with the same words, and the page reports no mistakes. Still to do:

- the "Start here" box, which the converter leaves out
- the `was` hashes for all 30 cards
- `make review`
- `REVIEW.md`: the Markdown source is readable as it is, so it could replace the generated file

**Walkthrough: leave it for now.** It already has this split. Its `app.js` changed in 3 commits while its chapters changed in 54. Its build does much more than the slice: 265 code excerpts, diffs, captured screens, a glossary and a module graph. Moving it would rewrite about 2,600 lines of chapters for little gain. What it lacks is a kept browser test like this one, and that is worth adding by itself.

## Other projects

Yes, unchanged. `pages.js` and `pages.css` don't name this project. Name, key, round and the words on the ticks are attributes, and a page for an invented second project built and opened with no mistakes. The colours are phactory's, and another project would change the variables at the top of the stylesheet.

Start in this repository, for example in `tools/pages/`. Move it to a small repository of its own when a second project really uses it. A built page holds its own copy of the script, so a later change can't break an old page.

## Risks

- **Same key, same answers.** In the Firefox we tested, two files in different folders shared one storage. So each page needs a key of its own, and a test copy opened in his browser could write into his real answers. We did not check his everyday browser.
- **Typing slips the build lets through.** `<name>` outside backticks is read as a tag and its text would vanish. A tag not closed, a missing empty line after a tag and a pick without an id also pass the build. The page shows a red box for all four. The build should stop for them, which is a few more lines.
- **The Python build needs `uv`,** and the network the first time.
- **"Decisions" now shows every card with a pick,** not only those in the Decisions section. That is a small change from today.

## Not tried

- Chrome and Safari, and stock Firefox with his profile.
- A browser update, or storage that is full or blocked.
- Eleventy, Starlight, a Rust generator.
- Code colouring, the walkthrough's search, steppers and glossary cards.
- `make test` and `make lint`: no Rust was touched.

Node was used only for `npm install` and `astro build`. The browser was driven only from Python.

## Run it

```sh
cd .github/adrs/001-agentic-multiplexer/research/spikes/pages
mkdir -p tmp && sed 's/phactory-review/demo-review/g' python/review.md > tmp/demo.md
uv run --script python/build.py tmp/demo.md tmp/demo.html && open tmp/demo.html
python3 test.py python nobuild
(cd astro && npm ci) && python3 test.py astro
```

The `sed` gives the demo a key of its own. Don't open a page built straight from `python/review.md` in the everyday browser: it uses the real key and could change the real answers.
