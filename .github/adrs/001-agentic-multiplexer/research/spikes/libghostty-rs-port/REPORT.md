# ph on libghostty-rs instead of its own binding

**The port is written but it was never compiled.** Claude Code's auto mode refused to build the wrapper in this session (it is third-party code, and it suspected planted instructions in something just read). We did not go round that. So the line counts are of a real port, read against the wrapper's source at `2ebb50d`, and nothing here shows that it builds, passes the tests or is as fast. Fixing compile errors may move the counts a little.

Three words for how we know a thing: **measured** today, **read** in source, **earlier** for what the studies of 2026-12-21 measured (`../language-experiment/OWN-BINDING.md`).

## The numbers

Measured with `git diff --numstat origin/main` on `spike/libghostty-rs`.

| | Added | Deleted | Net |
|---|---|---|---|
| `src/vt/ffi.rs` (generated, 955 lines today) | 0 | 955 | -955 |
| `src/vt.rs` (1,001 lines today, 336 after) | 156 | 821 | -665 |
| Call sites, 11 files in `src/`, most of it the callbacks in `src/core/pane.rs` (+84 -51) | 125 | 87 | +38 |
| Build files: `build.rs` and `tools/gen-ffi.sh` go, `.cargo/config.toml` comes, `Cargo.toml`, `Makefile` | 9 | 47 | -38 |
| **Whole repository, without `Cargo.lock`** | **290** | **1,910** | **-1,620** |
| With `Cargo.lock` (+52, generated) | 342 | 1,910 | -1,568 |

So "about 1,900" is right for what is deleted and too high for what is saved. The saving is about 1,600 lines, and 955 of those are generated ones that nobody writes or reads except at a library release. In hand-written code it is about 665 lines. The instructions, `adrs/engine.md` and the walkthrough also describe the binding; those edits are not made or counted.

What is safer afterwards: the port has no `unsafe` that touches Ghostty. Today all of it is in `vt.rs`.

## Which port

A thin layer, not a full replacement. The wrapper's own types are used where the names line up (`Terminal`, `Point`, `Key`, `Mods`, `Mode`, `GridRef`, the callbacks), and `vt.rs` keeps what ph adds. Its largest part is ph's small `Style`: ph draws all its chrome with `Style { .., ..Default::default() }`, and the wrapper's `Style::default()` is a call into C and has fields ph does not draw. The rest is the changed-row reader and one-call helpers. Using the wrapper directly for those too would move the same lines into the callers.

## Function by function

All read, none run. "Same" means the wrapper has the call with the same meaning.

| ph today | The wrapper | In the port |
|---|---|---|
| `Terminal::new`, with mode 2027 on | `Terminal::new`, `set_default_mode(GRAPHEME_CLUSTER)` | 4-line helper |
| `set_effects`: pty write, OSC 7501 status, shell prompt, size, bell, clipboard, render hold | `register_effects` and one trait each | traits on `Fx` in `pane.rs` |
| a panic in a callback is caught | not caught, it ends the process | `vt::caught`, 3 lines, safe |
| `set_scrollback_max_lines`, `_max_bytes` | same | direct |
| `no_pictures` | `set_kitty_image_storage_limit(0)` | direct |
| `set_colors` | four `set_default_*` calls | helper |
| `vt_write`, `resize`, `cols`, `rows`, `cursor_x`, `cursor_y`, `total_rows`, `scrollbar`, `title`, `mode` | same | direct |
| `cursor_visible`, `mouse_tracking` | `is_cursor_visible`, `is_mouse_tracking` | renamed |
| `kitty_flags`, `alt_screen` | `kitty_keyboard_flags`, `active_screen` | 2 helpers |
| `set_mode` | `set_default_mode` | direct |
| `scroll` | `scroll_viewport` | direct |
| `track`, `Tracked::at` | `track_grid_ref`, `TrackedGridRef::point` | direct |
| `grid_ref`, `graphemes` | same | direct |
| `GridRef::wide`, `has_text` | `cell()?.wide()`, `.has_text()` | direct |
| `GridRef::style`, with an erased cell's background | `style`, `content_tag`, `bg_color_palette`, `bg_rgb_color` | helper |
| `GridRef::uri` | `hyperlink_uri` | helper that grows the buffer |
| `Changes::new`, `read` | `RenderState`, `RowIterator::next_dirty`, `CellIterator`, `clean` | 20 lines |
| `RowCells` `len`, `wide`, `repeats`, `style`, `text`, `uri`, the row's link flag | `cells_raw`, `Cell`, `CellIteration`, `Row::has_hyperlink` | kept, over a copy of the row |
| `format` | `fmt::Formatter`, `Selection::new` | 10-line helper |
| `Mods`, `Key` | `key::Mods`, `key::Key` | direct |
| `Key::letter`, `Key::digit` | `Key::try_from(i32)` | 3-line helper |
| `encode_key`, `paste` | `key::Encoder`, `paste::encode` | helpers |
| `clusters`, `columns` | `unicode::grapheme_width` | helpers |

Three things feared missing are not. The hyperlink address and row flag are there. `src/pictures.rs` parses the picture commands itself and reads only cells and styles from the terminal. The "disputed" cells are ph's own rule in `src/draw.rs`, not a flag of the library. ph does not use the library's mouse encoder; `keys.rs` writes those bytes.

## The gaps

**No gap blocks the port, and ph keeps no lines of `unsafe` binding.** Nothing has to land upstream before ph could use the wrapper on Rust 1.100. These are the edges:

| Gap | Behind it | What ph carries | Upstream change |
|---|---|---|---|
| Does not compile on the Rust it declares (1.96 to 1.99) | `error.rs` line 41 | a newer Rust | 1 line, already open as #155 |
| A panic in a callback ends the process | every `effect.rs` trampoline over `ghostty_terminal_set` | 3 safe lines and a rule to remember in each callback | medium: they must choose what each callback answers after a panic |
| A row's raw cells come only one after the other | `ghostty_render_state_row_get`, `CELLS_RAW` | a copy of every changed row | small |
| No way from a safe `Terminal` to the raw pointer | `Terminal::inner` is private to the crate | nothing today | small in code, but a design choice |

The last one matters later. If Ghostty's library adds a call before the safe crate wraps it, ph cannot reach it through the `-sys` crate with a few `unsafe` lines, because it cannot get the pointer. It would need a patched wrapper or a wait. The safe crate still lacks the additions of vt 1.1.0 from 2026-12-10 (earlier).

## Checks

| Check | Result |
|---|---|
| The port: `rustfmt` parses it, `modgraph.py check` | pass |
| The port: `cargo build`, `make lint`, `make test`, `make bench` | **not run** |
| ph unchanged, Rust 1.100.1, `make test` | 250 of 250 workflows pass |
| ph unchanged, Rust 1.100.1, `make lint` | fails on new lints |
| ph unchanged, Rust 1.100.1, `make bench` | 14 of 15; the wheel missed. The runner itself says the times do not count, since the machine was busy (load about 20) |

**New lints: 7**, none on stable 1.95. Five of `Some(x).filter(..)` in ph (`main.rs`, `views.rs`, three in `list.rs`), one in the test tools (`phfake`), one in `ph-view` (`page.rs`). They come with the newer Rust, wrapper or not. Lints caused by the port are unknown.

**Lowest Rust: 1.96 with the one-line fix, 1.100 without it.** Earlier, at this same commit: the wrapper fails on 1.96 and builds on 1.100.1, and with the fix its tests pass on 1.96.1. The probe of the failing line fails on 1.97, 1.98 and 1.99 too. The machine's stable, 1.95, is too old in both cases.

## Other costs

| | Own binding | Wrapper |
|---|---|---|
| Clean release build | 20.9 s on 1.95, 22.1 s on 1.100.1 (measured, busy machine) | not measured; on the small daemon of the 21st the two were equal, about 8 s (earlier) |
| Binary | 5.09 MB on 1.95, 5.07 MB on 1.100.1 (measured) | not measured; equal on the small daemon (earlier) |
| Crates besides ph | 13 | 19: `libghostty-vt`, its `-sys`, `bitflags`, `int-enum`, `proc-macro2-diagnostics`, `pkg-config` (measured, `cargo tree`) |
| Echo of a key, median and p99 | 0.12 and 0.20 ms (earlier, small daemon) | 0.17 and 0.27 ms (earlier, small daemon) |

**Speed is open.** Read: each call checks one atomic, each changed row is copied into a `Vec`, and every style is checked and converted once more. The wheel and the echo are where that would show, and the echo is already near its limit of 2 times tmux. The earlier echo figures are of another program with another load, so they are a hint and not a result.

**Building.** `make setup` stays as it is: the wrapper links the same prebuilt library through `GHOSTTY_DIR`, which `.cargo/config.toml` sets, and no Zig is needed. Only its `vendored` feature needs Zig (0.17). The crates.io release, 0.2.2, always builds with Zig (earlier), so ph would have to pin a git commit.

**How much it moves.** 51 commits without merges since 2026-11-25. In that time every callback changed style (2026-11-25), the replies to clipboard requests changed again (2026-11-29), a lifetime changed in a commit marked breaking (#122, 2026-12-03) and the getters were rebuilt (#144, merged 2026-12-19). Two open pull requests would change this port again: #151 gives every callback a `TerminalView`, which touches all seven of ours, and #152 changes `graphemes`, `encode_to_vec` and `paste::encode` (earlier). In the drill from vt 1.0.2 to 1.1.0 the wrapper cost +34 -17 lines of daemon code and our own binding cost none (earlier).

**Who keeps it.** Two maintainers, active daily. Of 22 closed pull requests from outside, 5 were merged, after 0.4 hours to 14 days (earlier). Fixes are often redone by the maintainers.

## Recommendation

Keep ph's own binding for now. The switch would save about 1,600 lines, but 955 are generated, and it swaps a dependency on a C header that has only added things since 1.0 for a git pin on a Rust interface that changed several times in a month. No missing feature stands in the way, so there is nothing to contribute first apart from #155. What the switch really buys is about 665 hand-written lines and no `unsafe` of ours, which is worth having once it is cheap to keep. We would switch when there is a crates.io release that links a prebuilt library, #151 and #152 have settled, and it builds on the Rust ph uses. Before any switch, this branch has to be compiled, tested and benched on a quiet machine: a slower wheel or echo would settle it the other way.

## Drafts, for the owner to send if he wants

Nothing was sent. The project's AGENTS.md forbids agents to open issues or pull requests, and Ghostty's AI policy wants the tool named and a human who understands the change. Neither draft has been compiled, and neither is needed for the port.

**1. vt/render: reach a raw cell without walking the row.** "`CellsRaw` wraps a slice iterator but only forwards `next` and `next_back`, so `cells.clone().nth(x)` walks x cells where the slice would jump. A renderer that compares a cell with the one before it has to copy the row first. This forwards `nth` and `nth_back` to the inner iterator, with a test that both agree with collecting the row." About 6 lines and a test.

**2. An issue, not a pull request: reaching a new C call before it is wrapped.** "The safe `Terminal` keeps its pointer private, so a call that is in `-sys` but not yet in the safe crate cannot be used on a safe terminal at all, not even with `unsafe`. The additions of vt 1.1.0 are an example. Would you take an `unsafe fn as_raw(&self) -> ffi::Terminal`, or is it closed on purpose?" About 5 lines if they agree.

For panics in callbacks, ask before writing anything: what a size or clipboard callback should answer after a panic is theirs to decide.

## To finish this

From this worktree, with the clone in `tmp/libghostty-rs` at `2ebb50d` and `deps/` in place:

```sh
cargo +1.100.1 build --release
RUSTUP_TOOLCHAIN=1.100.1 make lint     # 7 lints are the newer Rust's, see above
RUSTUP_TOOLCHAIN=1.100.1 make test
RUSTUP_TOOLCHAIN=1.100.1 make bench    # and the same in tmp/base, on a quiet machine
```

This compiles and runs the wrapper's `build.rs` and the `int-enum` macro. We read `build.rs`: without `vendored` it checks paths and prints link instructions, or asks `pkg-config`, and downloads nothing.
