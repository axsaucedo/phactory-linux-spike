# The rich view spike: four ways to show a rendered page in a popup

**Not taken as a branch; its winner was rebuilt as `ph view`.** The owner asked on 2026-12-24 whether rendered Markdown and HTML could be shown in a ph popup, and whether a picture of a page could still have text selection and links. This spike built and measured four routes on `adrs/features.md`.

| | Text reader (Neovim) | Our own renderer | System WebKit | Headless Firefox |
|---|---|---|---|---|
| First picture | 0.2 to 0.6 s | 0.08 s | 0.4 to 0.5 s | 5 s |
| Select, links, search | yes | yes, by letter | yes | no |
| Notes | on a line | on a block, with its source line | quotes the text only | no |
| Our code | 140 lines and a plugin | 506 lines | 180 lines and 93 of JavaScript | about 80 lines |
| Risk | low | low | middle: runs the page's scripts | high |

## What was decided

The owner chose our own renderer and asked for it in ph ("i like the idea of the renderer ... let's productionise and integrate"). It was rebuilt cleanly on `feat/view` and merged as `ph view`, with the pictures pass-through. So the code in this record is the spike's, not what runs.

## What was not taken, and why it is kept

- **The WebKit route for HTML.** It worked, and his review page could be ticked and typed into in a popup, but each key took about 0.12 s, there is no cursor or hover, and his saved answers are not there. It runs the page's JavaScript without a window, dozens of starts in a quarter of an hour, which is too much for a popup. It waits. `ph view` hands HTML to the browser.
- **Quick Look over ph.** Apple's header describes an ordinary panel with a delegate, so an app of ours should be able to place it over ph. Not tried.

## What the test windows need

`open` passes `PH_SOCK` on, so a test window can attach to the real ph. The test runner now drops those variables; a window opened by hand still inherits them.

The full write-up and captures are in `research/spikes/rich-view/` (`REPORT.md`).

## Its commits

Branch `spike/rich-view`, from `f80fb60`. They are in main's history through the merge of this folder.

- `d3f75a4` feat: pictures that programs in panes send reach the terminal
- `b2a9a3b` feat: ph view --rich shows Markdown or HTML as a page in a popup
- `13b58d4` build: make dev-reinstall puts ph-view beside the staging copy, and a page to try it on
- `27880db` feat: ph-view takes clicks and typing in a page, notes on a block, and lets go of its pictures
- `0d53593` fix: a table of our own renderer leaves room for code at the end of a cell
- `9677174` docs: report on pages as pictures in a popup, with captures and what surprised us
- `5fe6575` docs: the report says which numbers are from before the last fix

## The code

`code.patch` is everything the branch changed outside its own spike folder, against `f80fb60`: 3123 lines. Read it, or try `git apply --3way code.patch` on a branch from that commit.
