# Spike: a native Mac window

**Hypothesis:** a native Mac window is worth its cost. A small Swift app can draw terminal panes well enough to live in, and it can do things a TUI inside iTerm cannot.

**Verdict: half held.** The window was cheap to build. On the SwiftTerm route, 291 lines of Swift gave a window with two shell panes in a split, the Ghostty font and theme, a sidebar with a status dot per pane, a browser pane, and notifications posted from agent status. A real Claude Code session turned its dot orange with "trust this folder" and sent a notification, without hooks. That much took under an hour. Being able to live in it is a different matter. The things that make a terminal livable (input methods, focus, fonts, emoji, selection, scrolling) are where cmux and Ghostty carry hundreds of issues, and this spike could not test most of them from a script. A native window also needs a daemon to survive being quit, signing to pass Gatekeeper, and on the libghostty route either a Ghostty fork or a relay process per pane.

What matters for the design:

- **Pass-through is the right client model, and every route supports it.** SwiftTerm and libghostty-vt both accept bytes from anywhere. Full libghostty does not: upstream Ghostty only has a pty-owning backend. Without a fork, a surface can still run a small `roost attach <pane>` relay as its command. **read**
- **The headline features do not need a native terminal.** Clickable notifications need an app bundle, not a terminal renderer. A tiny helper app can post them and focus the right pane in whatever client is in use. **read** + **measured** (the bundle requirement)
- **Quitting a native app kills its ptys.** Measured: when the spike quit, its Claude Code child died with it. A native client must be a client of the daemon from day one, never the pty owner.
- **SwiftTerm already speaks OSC 7501.** It answers Claude's status query, and Claude accepted that reply. So the status path round 1 found through libghostty-vt also works in a second emulator. **measured**
- **Recommendation: not in the first version.** Build the daemon with a TUI client first, keep its pane protocol as raw bytes, and add a native window later as a viewer, if the owner still wants the browser pane and GPU looks after living with the TUI.

## What was built and run

Everything ran on 2026-12-20 on a Mac (Apple silicon, macOS 27.2, Xcode 27.3, Swift 6.4.4: `xcodebuild -version`, `swift --version`). Nothing needed a full Xcode: both apps build with `swift build` from the command line. Code is in `spikes/window/`.

**Route A, SwiftTerm** (`window/Sources/RoostWindow/`, `window/build-app.sh`). One AppKit window holds a split view: a sidebar, two `LocalProcessTerminalView` panes running `/bin/zsh -f` (never the user's rc), and a `WKWebView` pane. A small reader follows the Ghostty config: `config`, its `config-file` includes, `config.ghostty` in Application Support, and the theme. It applies font family and size, foreground, background, cursor, selection, the 16-colour palette and `macos-option-as-alt`. The sidebar lists panes with a coloured dot fed by SwiftTerm's OSC 7501 callback. A status change to blocked or done, or an OSC 777 notify, posts a `UNUserNotification` carrying the pane id; a click on the banner focuses that pane. `build-app.sh` wraps the binary in a minimal `.app` with a bundle id and signs it ad hoc. The notification API needs that bundle.

**Route B, libghostty-vt plus a hand-made renderer** (`window/vt-route/`). About 60 lines of C glue flatten the libghostty-vt 1.1.0 render-state API into one struct per cell, plus `forkpty`. A 160-line Swift `NSView` draws each cell with CoreText. It handles typing, arrow keys and option-as-alt, and resizes through `TIOCSWINSZ`. The prebuilt signed xcframework comes from `fetch-vt.sh`, which checks it against the release SHA256SUMS (measured: match).

**How it was checked.** Setting `ROOST_OUT` runs a scripted check inside the app (`Script.swift`). It types through real `NSEvent` key events sent to the window, so input goes through SwiftTerm's own key handling. It prints styles, colours, wide characters and emoji, fakes agent status with `printf '\e]7501;state=...'`, resizes the window, screenshots it with `screencapture -l<window id>`, and reads each pane back through select-all and `getSelection()`. Then it quits. Each run kept a window on screen for about 10 seconds and took focus once.

| Check | Result | How |
|---|---|---|
| Typing through key events | works: `echo focused-p2` typed into pane 2 after a focus switch, output read back | measured, `c-p2.txt` |
| Resize | works: 56x48 then 40x32 reported by `stty size` and the size callback, long lines rewrap | measured, screenshot 2 |
| Colours, bold, faint, italic, underline, inverse, 256 and truecolor | right | measured, screenshot 1 |
| CJK width | right (`日本語 中文 한국어|` aligned) | measured, screenshot 1 |
| Emoji | thumbs, heart with VS16, flag and atom right; the ZWJ family drew as one glyph in a box (route A) or three faces (route B) | measured, screenshots |
| Ligatures | the arrows of a font with ligatures rendered in route A (only `dlig` was off); none in route B, which draws per cell | measured |
| Font and theme from the Ghostty config | route A: both applied. Route B: hard-coded font, libghostty's default palette | measured, events log |
| Key chords (route A) | option-b gives `ESC b`, ctrl-a 001, escape 033; shift-return and ctrl-shift-a are indistinguishable from return and ctrl-a in legacy mode | measured, `od -c` in a pane |
| Fake status to sidebar dot | none, working, blocked; dot turned orange | measured |
| Real Claude Code status | `claude --setting-sources project,local` in a throwaway git folder: `blocked` with message "trust this folder" arrived through SwiftTerm's `OSC 7501;?` reply; dot and notification fired. The trust dialog was not answered, and Claude was interrupted | measured |
| Notification posted | `UNUserNotificationCenter.add` returned no error | measured |
| Notification shown and click focuses pane | **not verified.** Authorization came back denied ("Notifications are not allowed for this application", status 1) | measured denial; cause below |
| Focus a pane from the sidebar or code | `makeFirstResponder` succeeded | measured |
| Web pane | local HTML with JavaScript rendered next to the terminals | measured, screenshot |
| Quit with a live child | Claude Code died with the app (SIGHUP when the pty closed); no orphan left | measured (`ps` after the run) |

Screenshots (nothing private: neutral prompt, local demo page): ![two panes, sidebar, web pane](window/shots/1-two-panes.png) ![after resize](window/shots/2-resized.png) ![route B](window/shots/3-vt-route.png)

The notification denial: the first run asked for permission and quit 10 seconds later without the callback firing. Every later run reported "denied". The prompt was probably shown and dismissed or declined. That cannot be told apart from macOS refusing an ad-hoc app. To test the click, allow "RoostWindow" in System Settings > Notifications and run `RoostWindow.app` by hand.

## Ways to draw a terminal pane natively

| Route | Lines to a working pane | Free with it | Build here | Feeds from a daemon? | Who uses it |
|---|---|---|---|---|---|
| **Full libghostty** (`ghostty.h`, Metal renderer, surfaces) | A few hundred lines for a window, about 2,000 for correct text input as in Ghostty's view (**read**, cmux page); cmux's terminal embedding is about 55k lines | Everything Ghostty draws: GPU, ligatures, emoji, IME, selection, search, kitty graphics, the user's config through `ghostty_config_load_default_files`, shaders | Needs Zig 0.17 (`build.zig.zon`); 0.15.2 is installed. Upstream publishes no prebuilt GhosttyKit; cmux builds its own from its fork | **No upstream.** The only termio backend is `exec`, which owns the pty (`src/termio/backend.zig`: `Kind = enum { exec }`). Surface config takes a command, env and initial input, no IO callbacks. cmux added "manual mirror IO" and an external Metal presenter in a fork of about 50 patches, 787 commits ahead and 2,551 behind upstream | Ghostty, cmux (fork) |
| **libghostty-vt plus own renderer** | 225 lines here (C glue 60, view 165) for a usable but naive pane; Ghostling, the upstream demo, is 1,618 lines of C with Raylib | Parsing, state, reflow, scrollback, render-state rows with dirty tracking, key and mouse encoders, selection and search internals, kitty graphics data, OSC 7501. **Not** fonts, shaping, ligatures, grapheme drawing, IME, GPU | 15 s build against the prebuilt signed xcframework, no Zig | Yes: it is just bytes in | Ghostling, herdr, Neovim (as engine), round 1's choice for the daemon |
| **SwiftTerm** | 291 lines here for split, sidebar, web pane and notifications | AppKit view with CoreText and optional Metal renderer, selection, find bar, scrollback, mouse, kitty keyboard and graphics, sixel, OSC 7501, OSC 777, OSC 9;4 progress, accessibility | 97 s cold release build, 5 s incremental, `swift build`; first package fetch took 7 min because a dependency (swift-png, 170 MB) is cloned whole | Yes: `TerminalView.feed(byteArray:)`, input comes back through a delegate | Secure ShellFish, La Terminal, CodeEdit, Tecolot (**read**, README). One dominant author (1,266 of about 1,400 commits); main is the 2.0 API, tags are still 1.99.x |
| **Webview with xterm.js** (Tauri, Electron, or WKWebView) | Small page plus a bridge | Mature selection, addons for ligatures, images and search; HTML for everything around it | Electron needs Node; Tauri needs Rust plus a bundled JS file; a WKWebView pane inside a Swift app needs neither | Yes | VS Code, Wave, Tabby, Superset; Hyper archived; OpenCode left Tauri, then Electron (**reported**, engine-options 3.2) |

Grades: the lines, build times and behaviour in the libghostty-vt and SwiftTerm rows are **measured** here. The full libghostty row is **read** (upstream source at `7a40eeb`, 2026-12-20; cmux's fork via `gh api` and the cmux codebase page). The webview row is **reported**.

**Does upstream Ghostty let an embedder feed the bytes?** No. As of upstream main on 2026-12-20, full libghostty always spawns and owns the pty. Searching issues and discussions turned up no plan for an embedder-fed backend. The nearest items are an RFC for in-band multi-client rendering over one pty (discussion #15566) and an open deadlock report when a surface's reader blocks (#14245). So a native window over a daemon-owned pane, drawn by full libghostty, needs one of three things:

1. **A fork with a manual IO mode**, as cmux carries. That means 50 patches to rebase, and a prebuilt to host yourself.
2. **A relay as the surface's command.** The surface runs `roost attach <pane>`, a small process that copies the daemon's bytes to its own stdout and keystrokes back. Ghostty owns a pty as it wants, and stock upstream works. This is Boo's and zmx's attach model, one pane per surface (**read**, engine-options 3.1). The costs are one extra process per pane, and a stream that passes through two emulators: the daemon's, used for reattach and status, and the surface's, used for drawing. Not built here.
3. **Skip full libghostty.** Use SwiftTerm or libghostty-vt with our own renderer, both of which take bytes directly.

## What a native client can show that a TUI client cannot

Each item is marked by whether it matters for what is needed.

| Native-only, or much better native | Matters? | Why |
|---|---|---|
| Clickable OS notifications that focus the right pane | **Yes, headline** | But this does not need a native terminal. A small helper app with a bundle id can post them and tell the daemon or iTerm to focus a pane. iTerm passes OSC 9 today |
| A permanent sidebar of sessions with real status dots, badges and hover previews, beside full-width panes | Yes (session management) | A TUI can draw the list; it cannot keep a proportional-font, pixel-aligned sidebar beside panes without stealing columns. Moderate gain |
| Browser pane: preview an agent's dev server, show an HTML artifact or report it wrote, let an agent drive it | Yes, he asked | Genuinely impossible in a character grid. The demo worked in a few lines. Driving it from an agent needs a control API (the control track), and cmux's heaviest bug is here: a browser pane reaching 70 GB (#2962, **reported**) |
| GPU drawing, Ghostty shaders (cursor effects), smooth fonts, true pixel dividers and smileys | Yes (good looks) | Only full libghostty brings shaders for free. SwiftTerm and route B do not |
| Images inline (kitty graphics) and sixel | Low | Not needed |
| Menu bar icon with a waiting count, Dock badge, global hotkey to summon a session picker | Medium (attention, search) | A helper app does these too, without a terminal renderer |
| Proper search UI, Spotlight-style project and session picker | Medium (search, projects) | A TUI picker covers it. Native is prettier, not more capable |
| Drag panes and tabs, native full screen, window restore | Low | Keyboard and tabs come first |
| Throwaway sessions, promoting a session to a project | No difference | A daemon command; any client can show it |
| Works over ssh, with terminal habits | **TUI wins** | Native needs a remote protocol |

## Sketch: the window as a client of the core daemon

The daemon from the core spike owns every pty and runs libghostty-vt per pane. It talks over a Unix socket: list panes, subscribe to output, send input, full redraw (engine-options 3.4).

**Pass-through (recommended).** Each native pane is its own emulator: a SwiftTerm `TerminalView` with no local process, a libghostty-vt view, or a Ghostty surface running a relay. On attach, the daemon sends one VT-formatted redraw from its libghostty-vt formatter, scrollback and modes included. After that it sends the pty's bytes as they come. Keys go back as bytes from the client's encoder. Resize is a control message, and the daemon applies `TIOCSWINSZ`. Status comes from the daemon's emulator, so the sidebar subscribes to status events rather than parsing them twice. This is the same protocol a TUI client and a web client would use. The client-side code for SwiftTerm is small: `feed(byteArray:)` in, the delegate's `send` out. The risk is two emulators disagreeing on edge cases, VS16 emoji width being the known one. Using libghostty-vt in the client removes that risk at the cost of writing a renderer.

**Daemon sends cells.** The daemon composes and sends cell frames, and the window has no emulator. Zellij's native client does this: `zellij-terminal` takes `RenderFrame` structured frames and errors on old servers that only send ANSI (**read**, `zellij-terminal/src/session/client_loop.rs` via `gh api`). This is simpler for the window and harder for the protocol: every feature (images, hyperlinks, cursor styles, selection) must be carried in the frame format forever, which is the tax round 1 warned about for composing.

**What cmux chose.** Pass-through. Its daemon (`cmux-tui`) parses output once with libghostty-vt, and every frontend keeps its own mirror. The Swift app draws through its Ghostty fork's manual IO mode (**read**, codebases/cmux.md).

Pass-through is simpler for us, because the daemon already needs the formatter for reattach and the bytes stream is the TUI client's protocol too.

## What native costs

**Measured here**

- Lines: route A 291 lines of app plus 87 of test script; route B 225.
- Build: route A 97 s cold release build, 5 s incremental, plus a 7-minute first fetch of dependencies. Route B 15 s.
- Size: route A `.app` 5.8 MB. Route B binary 1.5 MB.
- Memory: route A peaked at 120 MB resident with two shells and a web pane (`/usr/bin/time -l`). WebKit's content process is separate and not counted.
- Quitting the app killed the session inside it. A native client must never own the ptys.
- The notification API refuses to work without an app bundle (guarded in code, not crash-tested), and permission is per bundle id, asked once. A wrong answer sticks until changed in System Settings.
- Signing: the spike is ad-hoc signed (`codesign -dv`: `Signature=adhoc`), and Gatekeeper rejects it (`spctl -a`: rejected). It runs only because a local build carries no quarantine flag. Daily use therefore needs a Developer ID certificate (paid Apple Developer membership) and notarisation. That was not tested.
- Automated testing: the in-app script (synthetic key events, window screenshots, text read back through selection) worked without any permission prompt. It needs a logged-in GUI session and briefly takes focus, so it cannot run headless in CI. XCUITest needs an Xcode project and accessibility permission. The terminal logic can be tested headless (SwiftTerm has a headless terminal; libghostty-vt is the daemon's).

**Could not be tested from the command line:** input methods (Japanese, Korean, dead keys), real mouse selection and copy to the clipboard (avoided on purpose, so as not to touch the clipboard), scroll wheel and trackpad, kitty keyboard disambiguation of shift-return inside Claude Code, focus under real clicks between the web pane and terminals, the notification banner and its click, SwiftTerm's Metal renderer (left at its CoreGraphics default), and how it feels over a day.

**Bug classes native apps carry** (issue titles searched with `gh api search/issues ... in:title`, 2026-12-20):

| Title contains | cmux | Ghostty |
|---|---|---|
| focus | 248 | 53 |
| crash | 285 | 110 |
| scroll | 198 | 55 |
| font | 64 | 108 |
| selection | 101 | 48 |
| option | 112 | 64 |
| IME | 39 | 22 |
| emoji | 10 | 25 |
| browser | 700 | 3 |

cmux's tracker has 13,531 issues, many filed by bots (nightly compile breaks, flaky tests), so treat its counts as volume rather than severity. Its own source dive counts native-only classes the same way: focus 210, blank 104, CJK 65, font 61, freeze 53, IME 37 (**read**, codebases/cmux.md). Ghostty's open IME titles are all Korean, Chinese and Japanese composition bugs on macOS (#15108, #15105, #15104, #14797, #13235). cmux's browser pane alone draws more issues than anything else. One recent cmux issue joins two classes: a terminal pane fails to regain focus after using the browser pane, and voice input is silently lost (#81457).

## The smallest native client he could live in

An estimate, not measured. It would be a pass-through client of the daemon on SwiftTerm, the cheapest route that takes bytes. It would have tabs and splits, the sidebar with status and an inbox, notifications with click to focus, the Ghostty font and theme, the usual keys, a session picker, and a browser pane: roughly 2,000 to 3,000 lines of Swift, two to four weeks to first daily use. Upkeep would be steady. Each macOS and SwiftTerm release brings input, focus and font regressions of the kind in the table above. Ghostty-level polish (shaders, GPU) means full libghostty plus either a fork or the relay. Once restore, remote and browser cases are covered, cmux's 55k lines suggest where that ends. A TUI client inherits iTerm's input methods, fonts, selection and signing for free.

## What this means for the design

- **Native does not belong in the first version.** Build the daemon and a TUI client. The headline (notifications and session management) is served by the daemon plus a tiny signed helper app, or by iTerm's own notifications, not by a terminal renderer.
- **Keep the pane protocol as raw bytes with a VT redraw on attach.** That keeps the native door open for every route: SwiftTerm, libghostty-vt, or a Ghostty surface running `roost attach`. Do not design cell frames.
- **Make `roost attach <pane>` a real command early.** It is the TUI's single-pane mode. It also lets stock Ghostty, iTerm or cmux show a daemon pane, and it is the no-fork path to full libghostty later.
- **If a native client comes, start it as a viewer, never the pty owner.** First prototype on SwiftTerm, 291 lines proved the shape. Switch to full libghostty only if shaders and GPU looks are the reason to go native.
- **The browser pane is the one thing only a window can do.** Decide whether it is worth a second app at all. A browser window opened by the tool beside the terminal may cover the dev-server and artifact cases at none of the cost.
- **Budget signing before daily use:** Developer ID plus notarisation.

## Not done / could not read

- Full libghostty was not built or embedded: no Zig 0.17, no upstream prebuilt. Using cmux's fork prebuilt was skipped on purpose. The relay idea was not built.
- The notification click was not verified (permission denied, see above).
- Input methods, real mouse selection and clipboard, scrolling, SwiftTerm's Metal renderer, Developer ID signing and notarisation, a day of use.
- xterm.js in a webview was not built. That row is from round 1 and secondary sources.
- cmux internals beyond the embedding question were left to the cmux source dive.
- Side effects of a run: a throwaway git folder, a notification permission entry for bundle id `dev.roost.window-spike` and a SwiftPM cache of swift-png. No windows or processes were left running.
