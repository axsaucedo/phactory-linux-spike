# Input: keys, pastes and mouse through a multiplexer

Last read: 2026-12-22.

Input is the largest group of bugs in every tool we read. A multiplexer decodes what the outer terminal sends and encodes it again for the program in the pane. Things go wrong at the seams: a sequence that arrives in two reads, a paste that pauses, a reply that nobody waits for.

## Sequences that arrive in pieces

A lone ESC is the Escape key, and it is also the start of every sequence. So each tool waits a little before deciding. Two rules came out of their bugs:

- **Wait short for a lone ESC and long for a sequence that has clearly started.** herdr uses 10 ms and up to 500 ms. tmux waits 500 ms when it expects a reply. `[src]`
- **Never type the rest of a broken sequence into the pane.** Drop it. `[issue]`

**In phactory** a sequence that has started is held until it completes, and dropped after 5 s without input. Until 2026-12-22 there was one wait of 50 ms and the rest was typed: a mouse report in two parts, 150 ms apart, put `[<35;111;25M` in the pane. A lone ESC is the Escape key after 50 ms, but only from a terminal without kitty keys. With them Escape is `ESC [ 27 u`, so a lone ESC is always the start of something and is held too. Each client has its own decoder, so half a sequence from one never meets the typing of another. `[run]`

## Pastes that pause

A paste arrives between two markers so that a newline inside it does not press Enter. The end marker can get lost, so there must be a way out. tmux gives up after 5 seconds. `[src]`

**In phactory** a paste is held until its end marker, or for 5 s without input, as tmux. Until 2026-12-22 it ended after 200 ms, and the second half of a paste that paused for 350 ms came through as typed keys: in an agent the first newline in it would submit an unfinished prompt. The other way out was size: after 1 MiB the rest was typed. Such a paste now goes on in several bracketed blocks. `[run]`

## The wheel and the trackpad

- **Ghostty has already turned the movement into rows.** On a trackpad it adds up the pixels and sends one report for every row (`scrollCallback` in `src/Surface.zig`, 1.4.0). A wheel notch is multiplied by 3 by default, so it sends about three. `mouse-scroll-multiplier` changes both. `[src]`
- **Scrolling several rows a report multiplies the speed again.** tmux scrolls 5, Zellij 3, herdr 3 (a setting). On a trackpad the text then moves in jumps, and a finger that wobbles back by one row moves it back by 3 or 5. `[src]`
- **A swipe is not straight.** Sideways movement comes as buttons 66 and 67. Reading only the lowest bit of the button takes them for up and down, and the view jumps back in the middle of a swipe. `[run]`
- **Sideways is one report for each column.** On a trackpad, that is. From a mouse without its precision the ticks are rounded and not multiplied, so a slow one can send nothing. Shift adds 4 to the button and stops nothing. `[src]`
- Momentum comes as more of the same reports, and nothing in them marks it. `[src]`

**In phactory** one report is one row, or one arrow key for a full-screen program without mouse support, and sideways reports go only to programs that asked for the mouse. A swipe of 21 rows used to move the view 105. `[run]`

To test scrolling without a window, write to the client's pty what Ghostty would send: one `ESC [ < 64 ; x ; y M` for each row, up to 120 a second, with a few 66 and 67 between them, and a tail of the same as momentum. Do not drive Ghostty by AppleScript on a machine where someone works: with several Ghostty instances a script given a process id was answered by another instance. `[run]`

## Replies that nobody waits for

A program asks for a colour and exits. The answer reaches the next prompt as text. Zellij, herdr, tmux and cmux all had this. `[issue]` The rules:

- One answerer only. In phactory that is the daemon.
- Ask the outer terminal for as little as possible at attach.

## Keys

- **Each program chooses its own encoding,** so keep one encoder per pane and read its current modes. Ghostty's encoder does this for us and for herdr. `[study]`
- **tmux never offers the kitty keyboard protocol** to programs, only modifyOtherKeys. `[study]`
- **Other keyboard layouts and input methods** break a prefix key. With a Chinese or Russian layout the letter after the prefix comes as plain text or as another letter ([herdr #1079](https://github.com/herdrdev/herdr/issues/1079)). We have not tried this. `[issue]`
- **Restore the terminal's key mode on every way out,** or the shell gets codes instead of keys. `[issue]`

## The clipboard

- Copying by OSC 52 works over ssh, but the terminal may ignore it and nothing tells you ([herdr #2399](https://github.com/herdrdev/herdr/issues/2399)). `[issue]`
- **In phactory** our own copy mode uses it. A program in a pane that writes to the clipboard with OSC 52 reaches it too, since 2026-12-22, through the library's callback `GHOSTTY_TERMINAL_OPT_CLIPBOARD_WRITE`, up to 1 MiB. A program that asks what is on the clipboard gets no answer: the library ignores the question when no read callback is set. `[run]`

What we decided is in [adrs/client.md](../../adrs/client.md).
