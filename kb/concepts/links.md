# Links in a terminal (OSC 8)

Last read: 2026-12-27.

A program makes a link of any text: `ESC ] 8 ; id=ID ; URI ESC \`, the text, and `ESC ] 8 ; ; ESC \`. The terminal keeps the address with each cell. `ls --hyperlink`, `gh`, compilers and Claude Code print them. The convention is [this page](https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda).

- **The `id` joins pieces.** Cells with the same id and address light up together when the mouse is over one, also over two rows. It is optional, and each program makes up its own, so a multiplexer has to keep two panes apart. `[study]`
- **An address is printable ASCII.** Everything else is to be written as `%C3%A9`. Emulators do not insist: Ghostty's keeps any byte from 0x7f on, so also 0x9b and 0x9c, which are CSI and the end of a string to a terminal that knows them as single bytes. It takes out what is below 0x20, and an ESC ends the address. Whoever passes one on has to check it. `[run]`
- **Ghostty drops a sequence over 2048 bytes whole.** Then the link that was open before goes on over the text that follows. An address of 2041 bytes without an id is the longest that works. `[run]`
- **libghostty-vt** says of a row whether it may have links and of a cell whether it has one. The address is asked of a grid reference (`ghostty_grid_ref_hyperlink_uri`) and not of the render state. The program's id can't be asked. The VT formatter writes links out again. `[run]`
- A terminal without links ignores the sequence and shows the text. iTerm2 is said to have them as Ghostty does, which we did not try. tmux passes them on since 3.4, if `terminal-features` has `hyperlinks` for the terminal outside. `[study]`

## Which click opens one in Ghostty

Read in the source of 1.4.0 (`src/Surface.zig`, and `UntrustedURL.swift` on macOS), for its default settings. `[src]`

| Click | No program asked for the mouse | A program did (ph, tmux with `mouse on`) |
|---|---|---|
| plain | nothing opens | goes to the program |
| cmd | opens | goes to the program, which can't tell it from a plain one: the mouse protocol has no bit for cmd |
| shift | selects | selects, and the program gets nothing |
| shift+cmd | does not open | **opens**, and the program does not get the release |
| alt, ctrl | nothing opens | goes to the program with its modifier |

- The mouse pointer changes and the address shows at the bottom of the window only with the same keys held.
- `mouse-shift-capture = true` or `always` would send shift to the program, and then no click opens a link while one has the mouse. `link-osc8 = false` turns them off.
- **What then happens depends on the address.** `http`, `https` and `mailto` open. `file:` opens a folder or a plain file with its default app, and is refused for what could run, for another host's name, and with a `#` or `?` part. Any other scheme, such as `vscode:`, asks "Open Link from Terminal Output?" each time, with Cancel as the default. There is no setting for that.

## What Claude Code does with a click

Claude Code 2.1.358, in fullscreen, where it has the mouse.

- **A file is a link in its answers** with the address `file:///whole/path/file.md`, no host. A name that the model gave without a folder can come as that bare name. The folder in its status line is `vscode://file/...`. `[run]`
- **A click on a file or a folder shows it in Finder** (`open -R`), and one on a web address opens the browser (`open`), at the release and in ph also without cmd. `[run]` Its docs say cmd+click, and that a file shows beside the chat if it is in the working directory, in a git repository and the window has 110 columns. ([its docs](https://code.claude.com/docs/en/fullscreen)) `[study]`

What we decided is in [adrs/client.md](../../adrs/client.md).
