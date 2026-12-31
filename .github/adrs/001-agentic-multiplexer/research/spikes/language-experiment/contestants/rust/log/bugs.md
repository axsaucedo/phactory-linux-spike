# Bugs found by the Rust contestant

One entry per bug: what it was, how it was found, the commit that fixed it, and minutes from finding to fix.

## Phase 0

- **Clippy: six nested `if let` blocks that could be one let-chain, a request message 256 bytes larger than the other channel messages, and one unused function.** How found: linter (`cargo clippy -- -D warnings`). None was a behaviour bug; the large message was boxed so every pty chunk on the channel does not carry 256 bytes of padding. Fixed in the phase 0 commit. Minutes: 3.

## Feature 5

- **Text sent right after a pane opens was echoed twice.** f5b's `say` reached the pane before `phfake sh` had put its tty in raw mode, so the tty's cooked-mode echo printed the line first (`echo abc...` with no prompt), the workflow's `expect A.text~="0123"` matched that echo, and copy mode then worked on a screen the program had not drawn yet. A real shell or agent opened and typed into at once shows the same garbage. Fix: each pane's writer thread holds input until the program's first output, or 500 ms. How found: workflow (f5b), then a by-hand repro (`newtab` and `send` with no pause). Commit: the feature 5 commit. Minutes: 8.

## Battery, after the features

- **An unterminated paste start still swallowed typing.** I had written a 500 ms paste timeout in phase 0, counted from the paste start. Typing that arrived before it fired was folded into the abandoned paste, so it reached the pane wrapped in paste brackets with the fuzz garbage, not as keys. Fix: a terminal sends a paste in one burst, so a paste with no new input for 200 ms is taken as abandoned when the next input arrives (or on the timer), and the new bytes are decoded as typing. The lone-ESC timeout now uses the same last-input time. How found: battery (inputfuzz, scale 0.5). Commit: "fix: end an abandoned paste on a gap in input". Minutes: 6.
- **The window size was not saved, so a restart brought the layout back at 120x40.** The state file held tabs, splits, focus and panes but not `cols` and `rows`; after a crash every pane came back at the default window's sizes until a client sent `ui-size` again. The release build passed the battery's restart loop (the battery's own `ui-size` presumably arrives in time), but under ThreadSanitizer the daemon is slow enough that restart 2 of 5 compared a 160x50 layout with a 120x40 one. Fix: save the window size with the layout and restore it. How found: battery (restart part) run against the TSan build; the sanitizer itself reported nothing. Commit: "fix: save the window size with the layout". Minutes: 7.

## Sanitizers

- **AddressSanitizer** (`RUSTFLAGS=-Zsanitizer=address cargo +nightly build`, nightly 2026-12-20 added with rustup as an extra toolchain): all workflows and a scale 0.1 battery ran with no reports. The libghostty-vt static library is prebuilt and not instrumented, so ASan sees only our side of the boundary. Leak detection is not supported on macOS arm64. Under ASan the churn part's RSS grows from 17 to 66 MB, which is ASan's quarantine of freed memory, not a leak: the release build stays at 3 to 5 MB in the same part.
- **ThreadSanitizer** (`-Zsanitizer=thread -Zbuild-std`): all workflows and a scale 0.1 battery ran with no reports. It found the bug above indirectly, by being slow.
