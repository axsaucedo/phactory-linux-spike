# Spike: a file as a real page, in a popup

Written by Opus 5.6 (claude-opus-5-6), 24 December 2026. The owner asked for a demo of pages shown as pictures, for alternatives to a browser, whether we can build a small renderer ourselves, and whether he can still select text and click links.

**Yes to all of it.** `ph view --rich FILE` shows Markdown or HTML as a page in a popup. He can drag to copy, click links, search and leave notes. Our own renderer for Markdown is ready in 0.08 s and looks like a browser. HTML goes through the WebKit that macOS already has, in about 0.5 s, with no browser to start and no window.

## The verdict

All on `adrs/features.md`, in a popup of 133 by 38 cells on a Retina display. `6-side-by-side.png` has the same part of it in all four.

| | Text reader (Neovim, today) | Our own renderer | The system's WebKit | Headless Firefox (first spike) |
|---|---|---|---|---|
| Looks | One font, one size; tables with lines | A page: real type, tables that fit their columns | The same, and any CSS | The same |
| First picture | 0.2 to 0.6 s | 0.08 s, or 0.17 s from the command | 0.4 to 0.5 s, or 0.5 to 0.8 s from the command | 5 s |
| Memory of the reader | not measured | 55 MB | 64 MB, and 38 to 74 MB in 3 processes of WebKit that end with it | not measured |
| More in Ghostty | nothing | 40 MB open, 110 MB after paging far, 60 to 90 MB just after closing | the same | 366 MB |
| Select and copy | yes | yes, by the letter | yes, by the letter | no |
| Links | yes, with Enter | click, and Backspace goes back | the same | no |
| Search | yes | yes, also over the end of a line | yes | no |
| Notes | yes, on a line | yes, on a block, with its line in the file | yes, but it only quotes the text | no |
| Cannot show | type sizes, pictures | HTML, formulas, syntax colours, Mermaid, SVG | nothing much; no video or motion | the same |
| Our code | 140 lines and a Neovim plugin | 506 lines | 180 lines, and 93 of JavaScript | 80 lines |
| Needs | Neovim | `pulldown-cmark`, and Core Text of macOS | WebKit of macOS | pandoc, Playwright, Firefox |
| Risk | low | low: it can only draw what we taught it | middle: runs the page's scripts; using it with no window is not a promise of Apple's | high |

Both renderers share a pager of 676 lines and a map of the text of 120. Lines are counted without blanks and comments. `ph` itself changed by about 320 lines, comments included. The reader is a program of its own, `ph-view`, of 0.9 MB, so ph and its daemon gain no dependency.

## What we recommend

- **Markdown:** our own renderer, as what `ph view` does. It is as fast as the text reader, looks far better, and has all the reader's functions. Keep the Neovim reader for code and diffs, where lines and syntax colours matter.
- **HTML:** WebKit, for reading. It cost little once the pager was there.
- **Pictures through ph:** worth having for its own sake. Plots, image previews and file managers in a pane need it. The change is contained, and costs next to nothing for a pane that sends none.
- **His review page: leave it in the browser.** We tried it, and it does work here: a tick, a pick and a comment went in (`4-review-page.png`), and the page counted 1 of 10 done. But each key takes about 0.12 s to show, there is no cursor in the box, no hover and no dialogs, and his answers are in his browser and not here. To do it well is to build a browser. Its memory could be kept in a folder of ours; we did not build that.

## Try it

In this worktree, which only he does:

```sh
cd .github/worktrees/richview
make dev-reinstall     # puts this build beside the real ph, as ph-dev. It stops the staging copy, not the real one
ph --dev               # opens its window
```

In that window:

```sh
cd .github/worktrees/richview
.github/adrs/001-agentic-multiplexer/research/spikes/rich-view/demo.sh
```

It opens three pages, one after the other: `adrs/features.md`, his review page, and a page with a diagram and things to try. For any other file: `ph view --rich FILE`, and with `--wait` it prints his notes when he closes it.

Keys: `j` `k` or the wheel, `space` and `b` for a page, `d` and `u` for half, `g` and `G`, `]` and `[` for headings, `/` then `n` and `N`, drag to copy, two clicks for a word and three for a line, `c` for a note on what is selected or was clicked last, `Backspace` after a link, `q`. In a page of HTML a click on a box lets him type in it until Escape.

Running `make dev-reinstall` in another checkout puts the staging copy back.

## Look at these first

1. `6-side-by-side.png`: the four ways, same part of the same file.
2. `2-selected.png`: a selection over a table.
3. `4-review-page.png`: his review page, ticked and typed in.

Then `1-features.png` and `3-note.png`. All but the two halves from the first spike are a real Ghostty window on a sandboxed staging copy.

## How it works

**Pictures.** `src/pictures.rs` looks for picture commands in what a pane prints. It keeps them, gives each picture a number of ph's own, and sends it before the first frame that can show it. So two programs with the same number do not meet, a window that attaches later gets them too, and a closed pane takes its pictures away. Only pictures shown by placeholder characters pass, since any other would land at the cursor of the whole window. Two workflows prove this, `i01-pictures` and `i02-mouse-pixels`.

**Only what is near.** The page is cut into strips of 8 rows. The reader makes those in view, then a page above and below while he reads, and drops what is over two pages away. So a long file costs Ghostty no more than a short one, and opening five files in a row did not add up.

**Our renderer.** It reads Markdown with `pulldown-cmark` and makes a list of things to draw with Core Text, which is what WebKit uses for text. All of `adrs/features.md` is laid out in about 65 ms, and a strip takes 1 to 2 ms. We also measured the Rust route the question named, `cosmic-text` with `tiny-skia`: it works, lays out as fast, and adds 2.3 MB and 65 crates. It must be told which 3 font files to load, or it spends 0.2 s on reading all 947 faces, and we did not try how it does bold in Apple's variable font. ph is macOS only, so Core Text wins.

**WebKit.** A web view with no window, asked for one strip at a time (about 20 ms each). It took no focus and showed nothing on the screen. Where text and links are takes it another 0.2 to 0.3 s, which we ask for after the first picture, so links and search work a moment later.

**Selecting.** Whoever drew the page knows where each letter is. The pager keeps that map, tints the strips under a selection and sends those again. A step of a drag took the reader 3 to 8 ms. ph then waits at most 8 ms for its next frame. We did not measure the time to the screen, or judge the feel with a hand on the mouse.

**The mouse.** Ghostty can give its place in pixels (mode 1016), and ph now passes that on, only while a program in front asks for it. Without that a click is right to half a cell, about one letter.

**Notes.** A note goes on a block: a paragraph, a list item, a cell or a line of code. `pulldown-cmark` says where each starts in the file, so the agent gets `adrs/features.md:23: say which file` and the quoted text. For HTML there is no such line, only the quote.

## What is not right yet

- Scrolling goes by rows, as all in a terminal does, not by pixels.
- A selection follows the order of reading. Over a table it takes whole rows and not a column.
- A program that asks whether pictures work gets no answer from ph, so some will not try. Before this branch the library said yes, and then nobody saw the picture.
- A picture that comes in a temporary file or in shared memory reaches only the first of two windows.
- Something that floats over part of a picture may shift the rest of that row. The reader is a popup itself, so it does not meet this.
- `ph read` on such a popup gives placeholder characters, so an agent can't read what he sees.
- A page of HTML runs its scripts and may load from the network, as in a browser. For files we did not write we would switch both off.
- `adrs/`, `docs/protocol.md` and `kb/` do not have any of this, since it is a spike. They have to, if we adopt it.

## Quick Look

An app can place and size a Quick Look panel over ph and close it with a key, since `QLPreviewPanel` is an ordinary panel with a delegate (from Apple's header, not tried). It needs an app of ours behind it, and has to take the keys away from Ghostty.

## Not checked

- A real mouse. We sent mouse events to the reader directly, and to ph in a workflow. How Ghostty counts pixels is from its source.
- The wheel, and scrolling by touch, by hand.
- Two windows with a page open, other than in the workflow. A change of font size or window size while a page is open.
- `make bench` and `make battery`. Looking for pictures is one more pass over all that a pane prints, so the bench must run before a merge.
- Light themes. Our colours are for a dark ground, with the three colours of the theme.
- The size and speed in the table were measured before the last fix, to the width of table columns. The captures too, so a column can be a few pixels wider now. That fix was only looked at with `drive.py`.

## Files

| Where | What |
|---|---|
| `demo.sh`, `demo/` | The demo. |
| `drive.py` | Runs `ph-view` with no window, does steps, and makes a picture of what the terminal would show. |
| `view/` at the top of the branch | The reader: `md.rs` our renderer, `web.rs` WebKit, `page.rs` the map, `main.rs` the pager. |
| `src/pictures.rs`, `src/view.rs` | The pass-through, and `ph view`. |
