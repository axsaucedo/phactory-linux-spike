# Drawing: how often, and never half a frame

Last read: 2026-12-23.

## A limit on frames

A program can print far faster than anyone can read. Without a limit the daemon draws all of it. Every tool that draws panes has one, and the numbers are on the [comparison page](../projects/comparison.md).

What they learned about it:

- **Only a frame that sent something may start the wait.** A key often makes an empty frame before its echo. If that one counts, typing gets slower. `[study]`
- **Do not use one clock for all panes.** In herdr a busy pane delays the echo in a quiet one to 16 to 19 ms ([#1134](https://github.com/herdrdev/herdr/issues/1134)). `[issue]`
- **Let the answer to a key through early.** Zellij and tuios treat output within 50 ms of a key as its echo. `[src]`
- **Count the wait from the end of a frame,** or slow frames use it up ([tuios #1137](https://github.com/Gaurav-Gosain/tuios/pull/1137)). `[issue]`

**In phactory** the limit is 8 ms from the end of a frame that sent something, since 2026-12-22. Before it, 200,000 lines took 0.26 s with no client and 4.66 s with one; now they take 0.33 to 0.40 s with one. `[run]`

## Synchronised output

A program can say "I am drawing" (`CSI ? 2026 h`) and "done" (`CSI ? 2026 l`). In between, the terminal should keep showing the old frame. Claude Code uses it. The rules:

- **Hold the pane, not the window.** Other panes go on. `[issue]`
- **Anything that causes a draw must respect the hold:** a key, another pane, a zoom ([herdr #2968](https://github.com/herdrdev/herdr/issues/2968), still open). `[issue]`
- **End the hold by a timer.** tmux allows 1 second. `[src]`
- **Draw everything that changed when it ends,** clears and scrolls included. tmux needed several fixes for this. `[issue]`
- **Do not lose what comes right after it,** such as a clipboard write ([tmux #5653](https://github.com/tmux/tmux/issues/5653)). `[issue]`

**In phactory** frames to the client are wrapped in it, and a pane's own hold is kept since 2026-12-22, for at most 1 second. The library reports holds through `GHOSTTY_TERMINAL_OPT_RENDER_HOLD`. Two things to know about it. It says when a hold begins and ends but not when to look, and one read of the pty often has the end of one frame and the start of the next, so we split the output there. And any resize ends a hold, even one that only tells the terminal its cell size. `[run]`

## Empty cells have a colour too

A program that sets a background and erases (`CSI K`, `CSI J`, scrolling) expects the empty cells in that colour. libghostty-vt keeps the colour in the cell itself (`GHOSTTY_CELL_CONTENT_BG_COLOR_PALETTE` and `_RGB` in `screen.h`), and the cell's style says nothing of it. A reader that only asks for the style draws those cells with no background. Ours did until 2026-12-22, and so did the emulator our tests read screens with, so no test could see it. `[run]`

## Work that hides in a frame

- Looking up process names for every pane: tmux does it at most twice a second. `[src]`
- Titles that agents animate: cmux keeps the last one and acts every 50 ms. `[issue]`
- Whole rows for one changed cell: 65 times too much data in tmux with a spinner ([#5755](https://github.com/tmux/tmux/issues/5755)). `[issue]`

- Reading a screen cell by cell. libghostty-vt's grid references walk its history for each one, and its header says that they are too slow for a frame. Its render state (`render.h`) lists the rows that changed and gives a row's cells in one call. It is a copy of the screen, so one for each hidden pane costs memory. `[src]` `[run]`

**In phactory** the echo of a key took 0.57 ms on 2026-12-22, and 0.16 of that was the way between threads and processes. The rest was a frame made for the key itself, then the process lookup, 8,000 cells read and a whole window built and compared for its echo. It takes 0.17 ms now, against 0.10 in tmux. `[run]`

## Pictures in a row of text

The kitty graphics protocol can tie a picture to characters: the terminal is sent the picture once (`a=t`), then a virtual placement (`a=p,U=1`), and draws it wherever U+10EEEE stands. The colour of that character's letters is the picture's number, and two combining characters say which row and column of it the cell is. So a program that only knows cells can move, scroll and cover a picture without knowing it is one.

- **Send it at the exact size.** One made for font size 13 is a little soft at 17, and one 4 times too large is rougher than an exact one. `[run]`
- **The colour of an underline is a number too:** that of the placement. A picture on a coloured line is placed under the number of that colour. `[run]`
- **Each screen has its own pictures,** and erasing the whole screen takes them away in Ghostty. Send them after switching to the alternate screen. `[src]`
- **Nothing may recolour those cells.** A dimmed or selected one names another picture, and the terminal shows a hole. `[run]`
- **Combining characters take no column.** Whatever counts columns by characters is off by four a picture. Our test runner was. `[run]`
- Ghostty and kitty have it. iTerm2 and tmux do not, so ask the terminal for its name. `[study]`
- What a program in a pane sends is another matter: [kitty graphics](kitty-graphics.md).

What we decided is in [adrs/client.md](../../adrs/client.md).
