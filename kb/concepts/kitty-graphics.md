# The kitty graphics protocol, and pictures through a multiplexer

Last read: 2026-12-24. The specification is at https://sw.kovidgoyal.net/kitty/graphics-protocol/.

A program sends a command as `ESC _ G keys ; data ESC \`. The keys are `k=v` with commas, the data is base64, at most 4096 bytes a command, and `m=1` says that more follows. `[study]`

| Key | What it says |
|---|---|
| `a` | what to do: `t` send, `T` send and show, `p` show, `d` delete, `q` ask, `f` `a` `c` moving pictures |
| `i` | the picture's number, which the program picks |
| `f`, `s`, `v` | 32 is RGBA, 24 RGB, 100 PNG; width and height in pixels, which a PNG has itself |
| `t` | where the data is: `d` here, `f` in a file, `t` in a file that the terminal deletes, `s` in shared memory |
| `U`, `c`, `r` | shown by characters, over so many columns and rows |
| `q` | 1: tell me only of errors, 2: tell me nothing |

## Shown by characters

With `U=1` nothing is drawn where the cursor is. The terminal draws the picture wherever the character U+10EEEE stands. The colour of its letters is the number of the picture, and characters that combine with it say which row and which column of it the cell shows, from a list of 297. A cell without them goes on where its left neighbour ends. A third one holds the highest byte of a number over 24 bits. `[study]`

So a program that knows only cells can move, scroll, cover and clip a picture. That is the way through a multiplexer, and tmux needs it too. What we learned:

- **Every placeholder needs its own row and column** in a multiplexer's memory. What covers the left part of a row otherwise makes the rest start at column 0. On the wire the marks can go again where a cell follows its neighbour. `[run]`
- **Two programs pick the same number.** Many start at 1. The numbers have to become the multiplexer's own. `[run]`
- **Nothing may recolour those cells.** Dimmed, they name another picture. `[run]`
- **Printed on the normal screen a picture is part of the scrollback,** and goes and comes with the text. Making the pane narrower than the picture breaks its rows as it does any long line. `[run]`
- **Send only what is on the screen.** Ghostty keeps 320 MB of pictures for a screen and then drops some without a word. A picture is 4 bytes a pixel there, whatever it was sent as: 8 rows of a wide window are 2 MB. `[study]` `[run]`
- **The library we use for panes has a store of its own** (`GHOSTTY_TERMINAL_OPT_KITTY_IMAGE_STORAGE_LIMIT`), on at 10 MB. It says yes to a program that asks, and nobody sees the picture. `[run]`
- **Redrawing a picture under the same number** clears it first. A new number for the new one, and then deleting the old one, shows no gap. `[run]`

## Above the text

A picture placed at the cursor with `z=1` lies above the letters, and what is clear in it shows them. Placed again under the same number and placement (`i`, `p`) it moves, also by pixels (`X`, `Y`), with no gap and no text sent. It lies on everything that a multiplexer draws, so that has to take it away itself. `[run]`

Programs that place a picture at the cursor (`kitten icat`, `timg` and `chafa` unless told otherwise) can't go through that way. A multiplexer could turn the one into the other by writing the characters itself. We don't.

**In phactory:** `src/pictures.rs`, and [adrs/client.md](../../adrs/client.md) for what we decided.
