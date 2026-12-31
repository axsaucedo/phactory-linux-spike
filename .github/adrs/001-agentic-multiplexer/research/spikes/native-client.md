# Spike: a native Mac window as a client of the daemon (shape c)

Date: 2026-12-20. Machine: a Mac (Apple silicon, macOS 27.2, Swift 6.4.4). Code: `research/spikes/native-client/` (the window), `native-client/daemon/` (a copy of the round 2 Go daemon with two small additions) and `native-client/ghostty-probe/` (a full-libghostty probe).

**Summary for the design**

- **The hypothesis held for the viewer, not yet for the renderer.** A SwiftTerm window that only views daemon-owned panes took about 680 lines of Swift: tabs holding split panes, layout kept in the daemon, a status sidebar sorted by who needs you, notifications that focus the pane, a Cmd-K switcher over panes and past sessions, a web pane, the Ghostty font and theme. Quitting it left all 9 panes running. Reopening showed Neovim and a live Claude Code session with 0 differing rows against the daemon. **measured**
- **The relay costs almost nothing in code and a lot in processes.** Each pane view runs `amux attach <id>` as its local process, so Swift has no protocol code at all. The price is one 6.5 to 8 MB Go process per pane: 9 panes added about 65 MB on top of the app's 100 MB. Keystroke to echo through window, relay, daemon and back was 1.4 ms median. **measured**
- **Input mostly came free, again because of pass-through.** Shift-enter inserted a newline in Claude Code, a three-line paste arrived as one paste, option-as-alt, ctrl chords, escape, wide characters and scrollback all worked. The one serious input bug was mine: a single `?? e` in Swift silently undid the prefix key's swallow, and it took 25 minutes to find. **measured**
- **Full libghostty can now be embedded from a prebuilt, and it can be fed bytes.** A public MIT build (Lakr233/libghostty-spm) ships GhosttyKit with a host-managed IO backend: `ghostty_surface_write_buffer` in, a receive callback out. A 204-line probe compiled and linked against it in 2.8 s, no Zig needed. It was **not run**: auto mode refused to execute a third-party prebuilt on this Mac. That is the honest gate for the Ghostty look. **measured** (build), **read** (header)
- **What native adds is real but narrow.** A proportional sidebar with live status and the agent's own message, notifications that land on the right pane, a web pane, and later shaders. Everything else in this spike a terminal client can do.
- **Recommendation: not in the first version; a second client later, built exactly like this one.** Shape (a) or (b) first. Keep `attach <id>` and the layout blob in the daemon so this window stays a 700 to 2,500 line add-on, not a fork in the design.

## Hypothesis and verdict

Hypothesis: a native window that is only a viewer of daemon-owned panes is small, feels better than a client inside iTerm, and can show things a character grid cannot, at a maintenance cost that is acceptable for one person.

- **Small: held.** About 680 lines for a window with the features above, plus 240 lines of scripted test. **measured**
- **Viewer only: held.** The window owns no pane. Quit and reopen lost nothing. **measured**
- **Shows what a grid cannot: held, narrowly.** Sidebar, notifications, web pane. **measured** (notification banner itself blocked by permission, see below)
- **Feels better than iTerm: not judged.** Nobody has used it for a day. The scripted checks say it is correct, not that it is pleasant.
- **Acceptable upkeep: plausible for a viewer on SwiftTerm, open for full libghostty.** See the cost section.

## What was built

| Part | Swift lines (non-blank, non-comment) | What it does |
|---|---|---|
| `Daemon.swift` | 117 | Shells out to `amux` (list, new, layout, `events -stdin`), the layout tree (tabs of nested splits) and the process folder lookup for "new pane here" |
| `main.swift` | 386 | Window, pane views running the relay, tabs and splits from the layout, keys, sidebar, notifications, web pane |
| `Switcher.swift` | 94 | Cmd-K: panes first, then past Claude sessions from the round 2 index (read-only SQLite) |
| `Theme.swift` | 82 | The Ghostty font, colours and option-as-alt, reused from round 2 |
| `Script.swift` | 242 | Scripted checks: real key events, screenshots, view text compared with the daemon's |
| `ghostty-probe/` | 204 | One full-libghostty surface showing a daemon pane, by relay or by host-managed IO |

The daemon copy gained 22 lines of Go: a `layout` op that stores the client's layout as an opaque JSON blob (so a window that quits and reopens finds its tabs), a private default socket, and `events -stdin`, which exits when its parent goes away. The window keeps one SwiftTerm view per pane and swaps them in and out of split views when the tab changes; hidden tabs keep streaming.

Keys, like tmux where cheap: `C-a s` splits side by side, `C-a i` stacks, `C-a c` opens a tab in the current pane's folder, `C-a C-a` goes to the next pane, `C-a w` opens a web pane beside the current one, `Cmd-1..9` and `M-1..9` jump to tabs, `Cmd-K` opens the switcher. Clicking a sidebar row focuses that pane.

Screenshots (test folders and the spike's own code only; no session titles):

![a reopened tab: two shells and Neovim in a split](native-client/shots/1-reopened-tab-with-split.png)
![Needs me view: Claude blocked on a permission with its command](native-client/shots/2-needs-me-blocked.png)
![Cmd-K switcher, panes only](native-client/shots/3-switcher-panes-only.png)
![CJK and emoji widths](native-client/shots/4-wide-and-emoji.png)
![scrollback with the wheel](native-client/shots/5-scrollback.png)
![a web pane beside a terminal, restored after reopening](native-client/shots/6-web-pane-restored.png)

## Results

All runs on 2026-12-20 against my own daemon on `~/.r3-nc-test.sock`. Each case is `ROOST_OUT=<dir> ROOST_CASE=<case> RoostClient.app/Contents/MacOS/RoostClient`, typing through real `NSEvent`s posted to the app's queue, screenshotting with `screencapture -l<window id>` and reading text back with SwiftTerm's select-all and the daemon's `amux text`.

| Check | Result | Grade |
|---|---|---|
| Build 5 tabs and 9 panes by keys (`C-a s`, `C-a i`, `C-a c`) from 2 panes | `[[1,3,4],[5,6],[7],[8,9],[2]]`, as intended | measured |
| `Cmd-1`, `M-5`, `C-a C-a`, `Cmd-K` then Escape | right tab, right pane, switcher opened and closed | measured |
| Quit with 9 panes, then `amux list` | all 9 alive; 0 relay or event processes left behind | measured |
| Reopen: tabs, active tab and splits | restored from the daemon's layout blob | measured |
| Reopen: Neovim with a vertical split, an idle Claude Code session | 0 differing rows between the window's text and the daemon's, for all 9 panes (text only, colours not compared) | measured |
| Keystroke to echo (`cat` in the pane, key event to output batch parsed) | p50 1.40 ms, p90 3.98 ms, max 30.6 ms; only 29 of 100 keys gave a sample, so treat as indicative. Round 2's daemon-only echo was 0.11 ms | measured |
| Option-b, ctrl-e, escape in a shell (`od -c`) | `033 b`, `005`, `033` | measured |
| Shift-return in a shell | arrives as return, as in round 2: legacy mode cannot tell them apart | measured |
| Shift-enter in Claude Code | newline inserted, prompt not submitted. The daemon's redraw replays Claude's kitty keyboard flags onto SwiftTerm, which then encodes it | measured |
| Three-line paste (SwiftTerm's `pasteText`, the same path as Cmd-V without touching the clipboard) | arrived as one bracketed paste in Claude and in zsh; nothing submitted early | measured |
| Real permission prompt (`echo native-ok > out.txt` on Haiku) | sidebar showed `blocked (permission): approve Bash: echo native-ok > out.txt` within the status event; after approving, `working` then `done`; file written | measured |
| Notification when blocked and not looking | posted (`add` returned no error) but **not shown**: every run reported "Notifications are not allowed for this application" for the new bundle id `dev.roost.native-client-r3`. The first run quit before its permission callback arrived, so a system prompt may have appeared on screen and gone unanswered; I never answered one. | measured |
| Click on a notification focuses the pane | the handler's code path (`focus(pane:)`) switched to tab 5 and focused the pane; the banner click itself not tested | measured (path only) |
| Wheel scrolling and scrollback | 10 wheel events moved the view back to line 56 of 400 | measured |
| Window resize | the daemon's pane went to 96x31 through the relay's own SIGWINCH | measured |
| CJK and emoji width | aligned; the ZWJ family draws as one boxed glyph, same as round 2 | measured |
| Web pane | a local page with JavaScript beside a shell; restored after reopening (it is a layout node) | measured |
| Cmd-K past sessions | past Claude sessions listed, a filter narrowed them; picking one opens a shell tab in its folder with `claude --resume <id>` typed, not run. Not screenshotted | measured |
| Selection and copy | select-all and reading the selection work; copy to a pasteboard skipped, because SwiftTerm only writes the general pasteboard and that is the user's clipboard | measured / skipped |
| Input methods (Japanese, Korean, dead keys), trackpad, mouse selection | not tested | - |

Sizes and times:

| Measure | Value | Grade |
|---|---|---|
| Cold release build (SwiftTerm compiled from source, sources reused from round 2, no fetch) | 92.5 s | measured |
| Incremental build after touching one file | 5.7 s compile, about 8 s with bundling and signing | measured |
| App bundle | 6.2 MB | measured |
| Memory, 5 tabs and 9 panes, one web view not open | app 100 MB RSS; relays 6.5 to 8 MB each, about 65 MB total; event follower 6.4 MB; daemon 15.7 MB | measured (`ps -o rss`) |
| Full-libghostty probe | prebuilt zip 82.7 MB (201 MB unpacked, all Apple platforms), probe binary 7.9 MB, build 2.8 s | measured |

## Relay versus speaking the protocol in Swift

**Relay (built).** Zero protocol code, and every input path is the same as `amux attach` inside iTerm, so the two clients cannot drift. The costs: one process per pane (about 7 MB each), bytes pass through two emulators (the daemon's and SwiftTerm's), and the daemon cannot tell this client's panes from any attach. Two process bugs came with it and were fixed here: an `amux events` child that outlived the app (13 orphans before the fix), and the daemon keeping dead subscriber sockets open until it next writes to them (10 such sockets seen with no app running; not fixed).

**Socket in Swift (assessed, and written once in the probe).** The frame protocol is small: the probe's socket client is about 45 lines (connect, subscribe, read frames, send input and resize). For SwiftTerm it would replace `LocalProcessTerminalView` with a plain `TerminalView`, `feed(byteArray:)` in and the delegate's `send` out. It removes the 9 extra processes and the orphan class of bugs, and lets the window ask the daemon for status and layout on the same connection. It is the right choice for a version he lives in; the relay was the right choice for finding out in an afternoon.

## The Ghostty-renderer question

Answered by reading and by a build; not by running.

- **Upstream publishes no GhosttyKit.** `gh release list --repo ghostty-org/ghostty` shows only `tip`, whose assets are the app, libghostty-vt and source. Ghostty.app links libghostty statically (`otool -L`). `include/ghostty.h` calls itself an internal API "not designed for external use". **read** and **measured** (by a helper agent)
- **cmux** downloads its own prebuilt from its fork's releases (`scripts/download-prebuilt-ghosttykit.sh`, 129 MB, checksum-pinned); its fork needs Zig 0.16. **read**
- **Lakr233/libghostty-spm** (MIT, weekly releases) tracks upstream main, builds with Zig 0.17.1, applies its own patches, and publishes `GhosttyKit.xcframework.zip` as a SwiftPM binary target. Its header has `GHOSTTY_SURFACE_IO_BACKEND_HOST_MANAGED`, `ghostty_surface_write_buffer` and a `receive_buffer` callback: exactly the "feed it bytes" mode that round 2 said upstream lacks. **read** (header in the downloaded archive, checksum matched `a80aeef0...97aa` from its Package.swift)
- **Embedding works from SwiftPM** with `.binaryTarget(path:)` and `-lc++` plus Metal, QuartzCore, IOSurface, UniformTypeIdentifiers, Carbon and CoreText. The probe builds in 2.8 s. It loads the config with `ghostty_config_load_default_files`. **measured** (build only)
- **Not run.** Launching the probe was refused by Claude Code's auto mode as running an unreviewed third-party binary. To run it, the owner would approve this exact command (it opens one window on my test daemon's pane 11 and quits after 4 seconds):

  ```sh
  cd .github/adrs/001-agentic-multiplexer/research/spikes/native-client
  GHOSTTY_RESOURCES_DIR=/Applications/Ghostty.app/Contents/Resources/ghostty AMUX_BIN=$PWD/daemon/bin/amux \
    AMUX_SOCK=$HOME/.r3-native-client.sock PROBE_PANE=1 PROBE_MODE=host ghostty-probe/.build/release/GhosttyProbe
  ```

  `PROBE_MODE=exec` runs the relay instead. Neither has been seen to draw.
- **What it would take to own it.** Either trust a third-party patched build of an internal API (it changes weekly), or build it ourselves: Zig 0.17 is a standalone 54 MB tarball from ziglang.org, no Homebrew needed, plus carrying the host-managed IO patch. The practical stand-in today needs no code: stock Ghostty.app running `amux attach <id>` already gives shaders and GPU look (the sibling term-native spike covers that).

## What this window does that a client inside iTerm cannot, and what it does worse

Can:

- A sidebar in a proportional font with a dot and the agent's own message per pane, sorted by who needs you, without stealing terminal columns.
- Notifications with the pane in them, and a click that lands on that pane, from the same process that draws it. (A helper app can do this for iTerm too, but then it has to drive iTerm to focus the right tab.)
- A web pane beside a terminal, kept in the layout and restored on reopen.
- A Spotlight-style switcher over live panes and past sessions in one list.
- Later: Ghostty shaders and GPU drawing, if the libghostty route is taken.

Worse, or not yet:

- **Input methods, trackpad, mouse selection, focus edge cases**: inherited from iTerm for free; here each is ours (round 2 counted hundreds of such issues in cmux and Ghostty).
- **Memory**: 100 MB app plus about 7 MB per pane with the relay, against an iTerm tab that is paid for already.
- **Signing** (below).
- **Remote use**: nothing over ssh.
- **One view per pane**: the same pane cannot be shown twice.
- **Rough edges seen**: the sidebar widens with a long status message and squeezes the panes; the window title showed "?" when focus was lost; a tab's remembered focus pointing at a dead pane left nothing focused, so splits silently did nothing (fixed); notifications denied for an ad-hoc app.

## What a version he could live in would cost

An estimate, not measured. On SwiftTerm with a socket client instead of relays: about 2,000 to 2,500 lines of Swift. What is missing from this spike: close and resize panes, zoom, kill and restart, copy mode and search, reconnect when the daemon restarts, a settings file for keys, menus, drag to rearrange, a proper notification and attention model, and tests. Two to three weeks to daily use, then steady upkeep for each macOS and SwiftTerm release. Switching the renderer to full libghostty adds the embedding (a few hundred lines, as in the probe, then about 2,000 for correct text input as Ghostty's own view needs) and a dependency on an internal API.

**Signing.** The app is ad hoc (`codesign -dv`: `Signature=adhoc`), and Gatekeeper rejects it (`spctl -a`: rejected). It runs only because a local build has no quarantine flag. Daily use needs a Developer ID certificate (a paid Apple Developer membership) and notarisation. The relay binary needs the same treatment. **measured** (status). The notification denial on first request may be macOS treating an unsigned app this way; not confirmed.

## How a factory would test it without anyone reading the change

What a machine can check, and this spike did: it builds; the layout model is plain Swift and testable headless; the protocol can be tested against a daemon headless; a scripted run with real key events can drive the window, compare every pane's text with the daemon's, and check status flow from a real agent. That catches most regressions in logic, layout, restore and key bindings.

What it cannot check: how it feels, input methods, trackpad and mouse, the notification banner and its permission, focus fights with other apps, and pixel rendering (screenshot diffs break on fonts and scaling). The scripted runs also need a logged-in GUI session and steal focus: during one run a real right-arrow keypress from this machine landed in the test window. A factory would need a dedicated Mac user or machine for GUI runs. Honest summary: a native client can be kept from breaking by machines, but whether it is good to live in needs a person, which a terminal client mostly does not because iTerm or Ghostty carries that part.

## Comparison with the other two shapes

Shapes (a) and (b) were built by sibling workers in this round; this table compares by design and by round 2's measurements, not by their results.

| | (a) our client inside the terminal | (b) the terminal's own tabs, scripted, each running `attach` | (c) this native window |
|---|---|---|---|
| Who draws panes | our composer for splits, pass-through when alone | the terminal (iTerm or Ghostty) | SwiftTerm, or libghostty later |
| Input correctness | needs a re-encoder for splits (round 2's hardest bug) | free: each pane is pass-through | free: each view is pass-through, as measured here |
| Status, notifications | in a status line; notifications via the terminal or a helper | the terminal's tab titles and badges; a helper for notifications | native sidebar and notifications with focus |
| Web pane, shaders | no | Ghostty's shaders yes, no web pane | web pane yes; shaders only via libghostty |
| Works over ssh | yes | yes | no |
| Signing | nothing new | nothing new (scripting permission prompts instead) | Developer ID |
| Code of ours | a composer and re-encoder, roughly 1,000 to 2,000 lines of Go | scripting glue, small, but tied to one terminal's scripting API | 700 here, 2,000 to 2,500 to live in |
| Upkeep risk | terminal escape edge cases | the terminal's scripting API and its quirks | AppKit, IME, focus, signing |

## What this means for the design

- **Do not put native in the first version.** Its unique gains are the sidebar, notification click and web pane, and none is the reason the product exists. Shape (a) or (b) gets him the daemon's value sooner and inherits a terminal's polish.
- **Keep the two hooks that made this spike cheap.** `attach <id>` as a real command, and the layout stored in the daemon as data any client can read. With those, a native client is an add-on of about 700 lines, not a redesign. Store the layout as a real structure the daemon understands (agents will want to read it), not an opaque blob as here.
- **When native comes, speak the socket from Swift.** The relay proved the shape in an afternoon but costs a process and 7 MB per pane, and it brought process-lifetime bugs.
- **Fix the daemon's dead-subscriber leak** regardless of shape: it only notices a dead client when it next writes, so idle panes accumulate dead sockets.
- **The Ghostty look has a concrete path now** that does not need our own fork: a published prebuilt with a host-managed IO mode. Treat it as a decision for later, with two conditions: someone runs the probe, and he accepts depending on a third party's patched build of an internal API, or builds it with Zig 0.17.
- **Budget signing before daily use** of any native piece, including a notification helper for shapes (a) and (b).

## Try it

I left a daemon running for you on `~/.r3-native-client.sock` (pid 19586) with two panes: pane 1 is a `zsh -f` shell, pane 2 is an idle Claude Code on Haiku in a throwaway project, with no prompt pending. The window will show them as two tabs.

```sh
open .github/adrs/001-agentic-multiplexer/research/spikes/native-client/RoostClient.app
```

What to press: `C-a s` and `C-a i` to split, `C-a c` for a tab, `Cmd-1` / `Cmd-2` or `M-1` / `M-2` to jump, `C-a C-a` for the next pane, `Cmd-K` for the switcher (type to filter, Enter, Escape), `C-a w` for a web pane, click sidebar rows, toggle "Tabs / Needs me" at the top of the sidebar.

Ten minutes of things to notice:

1. Quit with Cmd-Q, open it again: same tabs, same splits, same screens.
2. In tab 2 ask Claude to run a shell command, switch to tab 1, and watch the sidebar row turn orange with the command in it.
3. Shift-enter in Claude makes a new line; paste three lines and see that nothing is sent early.
4. Typing feel and scrolling in the shell compared with iTerm.
5. Whether the sidebar earns its width, or you would rather have it in a status line.
6. `Cmd-K` with past sessions: is one list for live and past what you want?
7. A web pane next to a terminal: useful, or a separate browser window is fine?
8. Fonts and colours: it reads your Ghostty config, but it is SwiftTerm drawing, not Ghostty, so no shaders.
9. Notifications: they were denied for this app on its first request. If you want to see one, allow "RoostClient" in System Settings > Notifications, then trigger step 2 with the window in the background, and click the banner.
10. Anything that feels wrong in focus, selection or input methods: that is the upkeep this shape carries.

Stop:

```sh
pkill -f 'MacOS/RoostClient'; kill 19586; rm -f ~/.r3-native-client.sock
```

## Not done / could not read

- The Ghostty probe was built but not run (auto mode refused a third-party prebuilt). Nothing about Ghostty's rendering of a daemon pane was observed.
- The notification banner and its click: permission denied on first request for `dev.roost.native-client-r3`.
- Input methods, trackpad, mouse selection, copy to a pasteboard, SwiftTerm's Metal renderer (left off; `ROOST_METAL=1` turns it on, not tested), a day of use.
- Colour and style comparison on reopen (text only was compared).
- Keystroke latency includes SwiftTerm parsing but not drawing; 29 of 100 keys produced a sample.
- The socket client for SwiftTerm was assessed, not built; the probe's version was compiled, not run.
- Side effects: trust for the throwaway folder `tmp/proj` was written into `~/.claude.json` (accepting the trust dialog), a few test Claude sessions in the Claude store, one Haiku tool call that wrote `tmp/proj/out.txt`, a notification entry for `dev.roost.native-client-r3` in Notification settings (denied), and the downloaded GhosttyKit archive under the worktree's `tmp/` and the probe folder (gitignored).
