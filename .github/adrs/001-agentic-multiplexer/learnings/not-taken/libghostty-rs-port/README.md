# Moving ph to the community wrapper (libghostty-rs): measured, and not taken

**Decided by the owner on 2026-12-25: ph keeps its own binding.** His words: "ok fair. then log it, record it as a clear decision for when next time we have it as consideration. As this has kept coming up."

The idea came up four times in a week: as the fallback in the first engine decision, as the reason for three prepared upstream contributions, as "the biggest reduction available" in the codebase, and as the reason to move ph to a newer Rust. This spike did the port to find out what it is really worth.

## What it found

| | Deleted | Added | Net |
|---|---|---|---|
| `src/vt/ffi.rs`, generated | 955 | 0 | -955 |
| `src/vt.rs`, written by hand | 821 | 156 | -665 |
| Call sites, 11 files | 87 | 125 | +38 |
| Build files | 47 | 9 | -38 |
| The repository | 1,910 | 290 | -1,620 |

- "About 1,900 lines" was the size of the two files. The saving is about 1,600, and 955 of that is generated code nobody reads. What a person maintains gets shorter by about 665 lines.
- Nothing ph uses is missing from the wrapper (links, OSC 7501, clipboard, mode 2027, the formatter, keys, selection). So no upstream contribution "unblocks" ph: nothing is blocked. The three contributions prepared on 2026-12-21 are not needed by ph either; the first was fixed by someone else in their pull request 155.
- The port was written and committed but never compiled: the build of the wrapper's code was refused by the agent's safety check, and nobody went round that. So its lint, tests, speed, build time and binary size are unknown. An earlier small daemon had key echo at 0.17 ms with the wrapper against 0.12 ms with our binding, which is only a hint.

## Why not

- ph would trade Ghostty's C header, which has only added things since 1.0, for a git pin on a Rust interface that had 51 commits in a month and had its callbacks rebuilt; two of its open pull requests (151, 152) would change the port again.
- Its published release (0.2.2) always builds with Zig, so ph would need the git pin, not a version.
- It needs Rust 1.96 with a one-line fix, or 1.100 without; ph builds on 1.95 and the owner chose not to move yet.
- 19 crates in place of 13.

## What would change the answer

All three together: a crates.io release that links a prebuilt library; pull requests 151 and 152 settled; and it builds on the Rust ph uses. Then compile this port, run the bench (the wheel through history and echo above all), and decide on the numbers. A slower wheel or echo would settle it against.

Until then, do not raise it again as a way to shrink the codebase.

The report and the port as a patch are in this folder; `research/spikes/libghostty-rs-port/REPORT.md` has the table of all 48 functions.

## Its commits

Branch `spike/libghostty-rs`, from `e0e729b`. They are in main's history through the merge of this folder.

- `5ebe768` refactor: spike, ph on libghostty-rs instead of its own binding (NOT COMPILED)
- `13066ed` docs: what moving ph to libghostty-rs removes, gap by gap

## The code

`code.patch` is everything the branch changed outside its own spike folder, against `e0e729b`: 2811 lines. Read it, or try `git apply --3way code.patch` on a branch from that commit.
