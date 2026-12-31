# Go or Rust

Written 2026-12-21, round 4. Grades: **measured** (I ran it, command given), **read** (I opened the file or page this session), **reported** (a search summary or secondary source), **opinion** (my judgement, labelled). "The spikes" means the round 2 and 3 code in `research/spikes/`: `core-go` and `core-rust` (the same small daemon in both languages) and the Go extensions `tui-client` and `real-terminal/core-go-fix`.

## Summary

- **The language decides less than it looks.** The emulator (Ghostty's library) is C either way. A native Mac window would be Swift either way. In the spikes both daemons did the same job at the same speed, in about the same number of lines (Go 1,370, Rust 1,069). So this is a choice about how the code is written, checked and read for years, not about what the tool can do.
- **What differs is where mistakes are caught.** In the spikes Rust's compiler stopped 5 mistakes before anything ran (4 on the first build round, 1 on the fourth). Go compiled with 0 errors across 7 builds, and its three real bugs (a signal setting leaking into child programs, a sleep that cut speed a hundredfold, a terminal that had to be freed by hand) only showed up when the program ran. Both kinds of mistake were found within minutes by tests that ran the daemon.
- **The Ghostty binding is the one factor with a clear shape.** The Go binding is written and kept up by Mitchell Hashimoto, who writes Ghostty itself (95 of 103 commits, and it followed the last four library releases within days). The Rust binding is a community project (two main authors, very active, 14 open issues) that needed a one-line patch and a build-script workaround here. Neither is a blocker. The Go one is closer to the source.
- **The agent-built tools in each language look the same.** Go: tuios, 933k lines, builds in about 15 s per change. Rust: herdr 266k, Zellij 607k, cmux's daemon 443k. All are large because agents add features without limit, not because of the language. The one visible difference is the loop time: a small Go change rebuilds in 1 to 15 s, a Rust change in 1 to 40 s (and minutes for a release build with full link-time optimisation, which agents do not need while iterating).
- **Published evidence does not separate them.** The multi-language benchmarks I found disagree with each other about which of the two agents handle better. Practitioners split: Rust's compiler is praised as free feedback, Go is praised as less to get wrong. Nobody has run the same task in both. Graded **reported**.
- **Recommendation (opinion): Go**, mainly for whoever reviews the code and the shorter distance to the Ghostty binding, and because the testing rule (fast multi-step workflow tests) is something Go makes cheap and Rust's compiler does not replace. It is close. Section 9 says what would flip it, and a half-day experiment that would settle the part we cannot read from the spikes.

## 1. The decision, and what does not depend on it

The question (ADR-002 section 2): which language is phactory's code written in. The code is a long-running background program (the daemon) that holds every pane, plus a client that draws tabs and splits in the terminal, plus the short commands (`ph list`, `ph new`) that agents run all day, plus a session index.

**What does not depend on it:**

- **The emulator.** Ghostty's library (libghostty-vt) is written in Zig and exposed as a C library. Both languages call it through a thin layer. The terminal behaves identically; both spikes redrew Neovim and Claude Code with 0 differing cells after reattach (**measured**, round 2 pages).
- **A native Mac window**, if we add one, is Swift in both cases (round 3, `native-client`). It would talk to the daemon over the same socket.
- **Speed.** Echo round trip through the daemon: Go median 0.11 ms (p99 0.35), Rust median 0.17 ms (p99 0.81) in the spikes (**measured**, different machines load, so read this as "equal"). Both are far below what a person can feel. A 37 MB `cat` through the fixed Go daemon took 1.09 s against 3.57 s in tmux.
- **The protocol, the layout idea, the status model, the tests we want.** All are plain design and look the same in either language.

**What does depend on it:** how mistakes are caught, how agents write and repair the code, how fast they loop, how easily a person reads it, what libraries are on hand for drawing, the session index and tests, and a few shipping details.

## 2. The same code in both languages

Three excerpts from the spikes, each a pair. Code is shortened where marked.

### 2a. Owning a pty and reading from it into the emulator

A "pty" is a fake terminal line the daemon holds: the program (say Claude Code) writes into one end, and the daemon reads the other end and feeds those bytes to the emulator, which keeps the screen.

**Go** (`core-go/daemon.go`, `readLoop`, one goroutine per pane):

```go
func (p *Pane) readLoop() {
	b := make([]byte, 256<<10)
	for {
		n, err := p.master.Read(b)
		if n > 0 {
			p.mu.Lock()
			p.bytes += int64(n)
			p.term.VTWrite(b[:n])
			// Broadcast under p.mu so a subscriber that joins sees no gap and no duplicate.
			broadcast(p.id, frame('O', b[:n]), false)
			p.mu.Unlock()
		}
		if err != nil {
			p.mu.Lock()
			if p.killed { // free the terminal and its scrollback
				p.term.Close()
				p.term = nil
			}
			p.mu.Unlock()
			return
		}
	}
}
```

Plain reading: make a 256 KB buffer; loop: read whatever the program printed; take this pane's lock; feed the bytes to the emulator (`VTWrite`); send the same bytes to attached clients; release the lock. When the read fails (the program exited), free the emulator if the pane was killed on purpose. A goroutine is Go's cheap thread: one blocks on each pane's read and costs almost nothing.

**Rust** (`core-rust/src/daemon.rs`, a reader thread per pane plus one owner thread):

```rust
fn pty_reader(pane: u32, mut f: File, tx: Sender<Ev>) {
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match f.read(&mut buf) {
            Ok(0) | Err(_) => { let _ = tx.send(Ev::PtyEof(pane)); return; }
            Ok(n) => { if tx.send(Ev::Pty(pane, buf[..n].to_vec())).is_err() { return; } }
        }
    }
}
// ... on the one main thread that owns every Terminal:
fn flush_output(s: &mut State, out: &mut BTreeMap<u32, Vec<u8>>) {
    for (p, d) in std::mem::take(out) {
        let Some(pane) = s.panes.get_mut(&p) else { continue };
        pane.term.vt_write(&d);
        pane.bytes += d.len() as u64;
        let f = pane_frame(b'O', p, &d);
        for c in s.clients.values() {
            if c.subs.contains(&p) { let _ = c.tx.send(f.clone()); }
        }
    }
}
```

Plain reading: the reader thread only reads and passes bytes down a channel (a queue between threads). One main thread receives them, feeds the emulator, and queues copies for clients. No locks anywhere, because only the main thread ever touches a terminal.

**What is easier to get wrong.**

- *Go:* forgetting the lock, or holding it while calling something that takes it again. The compiler does not check locks. A later change that touches `p.term` from another goroutine compiles and works until it races. The Go tool `go test -race` finds data races when the code runs (**read**, standard Go tooling; not run in the spikes, so it is a gap, see section 9). The explicit `p.term.Close()` is the other trap: forget it and 50 MB per pane leaks (section 4).
- *Rust:* the compiler refuses to let a terminal be used from two threads. `Terminal` is not `Send` (the type cannot cross threads), so the design above is forced, and the lock bug cannot be written. The price is that everything goes through one thread and one channel: herdr, which shares a single main loop between input and drawing, has an open lag issue for exactly that (#1134, **read** in `codebases/herdr.md`). Go can be written the same single-owner way, but nothing makes it.
- Memory: Rust frees the terminal when its owner goes out of scope (dropping it); Go needs the explicit call. Opinion: Rust's version is the one an agent cannot forget.

The pty open itself: Go does three raw system calls with magic numbers (`0x20007454, 0x20007452, 0x40807453`) and `unsafe.Pointer`; Rust calls libc's `openpty` in an `unsafe` block, and 9 of its 10 `unsafe` blocks live in `pty.rs` (**read**). Both are small, once-written, and need care. A crate or package (`creack/pty` in Go, `portable-pty` in Rust) hides it.

### 2b. The callback when an agent reports status

Claude Code and Codex announce "I'm blocked, needs permission" with a special escape sequence (OSC 7501). Ghostty's library parses it and calls our code. This is the status feed the whole attention design hangs on.

**Go** (`core-go/daemon.go`, inside `newPane`, a closure given when the terminal is created):

```go
p.term, err = ghostty.NewTerminal(
	ghostty.WithSize(uint16(cols), uint16(rows)),
	ghostty.WithMaxScrollbackLines(50000),
	ghostty.WithProgramStatus(func(_ *ghostty.Terminal, st ghostty.ProgramStatus) {
		p.status = Status{State: stateNames[st.State], Kind: kindNames[st.Kind], Msg: st.Message, App: st.App}
		emit(p)
	}),
	ghostty.WithTitleChanged(func(t *ghostty.Terminal) { p.title, _ = t.Title() }),
)
```

Plain reading: when status arrives, copy it into the pane and announce it to clients. The closure captures `p`, so it can reach the pane directly. It runs on the goroutine that called `VTWrite`, which already holds the pane lock, so `emit` must not lock again (the comment on `emit` says "caller holds p.mu").

**Rust** (`core-rust/src/daemon.rs`):

```rust
impl effect::OnProgramStatus for Handler {
    fn on_program_status(&mut self, _t: &Terminal<'_>, r: effect::ProgramStatus) {
        let Ok(state) = r.state() else { return };
        let id = String::from_utf8_lossy(r.id()).into_owned();
        let mut st = self.st.borrow_mut();
        if state == ProgramStatusState::Clear {
            st.records.retain(|k, _| !(id.is_empty() || *k == id || k.starts_with(&format!("{id}/"))));
        } else {
            let kind = kind_name(r.kind().unwrap_or(ProgramStatusKind::None)).to_string();
            let msg = String::from_utf8_lossy(r.message()).into_owned();
            st.records.insert(id.clone(), (state_name(state).into(), kind, msg));
        }
        // ... push a JSON event onto st.events
    }
}
```

Plain reading: a `Handler` struct says "I know how to take program status"; the library calls it. It writes into a shared `Status` (`Rc<RefCell<...>>`, a single-thread shared box that checks at run time that nobody else has it open), and the main loop drains the events afterwards.

**What is easier to get wrong.**

- *Go:* the closure can reach anything, so it is tempting (and compiles) to lock, send on a channel that blocks, or write a field another goroutine reads. The lock rule above lives in a comment. A panic inside the callback unwinds through C frames and kills the process.
- *Rust:* the callback cannot reach the pane; it only gets the shared box, so side effects are visible in the types. The library's docs say a panic in a callback aborts the process (**read**, round 2). `RefCell` turns a double borrow into a crash at run time, not a compile error, so it is a smaller class of the same lock mistake. The status strings are only valid inside the callback and must be copied (`into_owned`); the compiler enforces that. In Go the binding already copies them before calling you.
- Opinion: the Rust version is longer but states its rules in types. The Go version reads like pseudocode, which is nicer to review and easier to break.

### 2c. Handling a request such as "list panes"

**Go** (`core-go/daemon.go`, `serve`, one goroutine per client connection):

```go
case "list":
	pmu.Lock()
	all := make([]*Pane, 0, len(panes))
	for _, q := range panes {
		all = append(all, q)
	}
	pmu.Unlock()
	var out []PaneInfo
	for _, q := range all {
		q.mu.Lock()
		out = append(out, q.info())
		q.mu.Unlock()
	}
	reply(Reply{OK: true, Panes: out})
```

Plain reading: copy the pane list under the global lock, release it, then lock each pane in turn to read its info, and reply. The copy-then-release pattern is there to avoid holding two locks at once.

**Rust** (`core-rust/src/daemon.rs`, `request`, runs on the one main thread):

```rust
"list" => json!({"ok":true,"panes": s.panes.iter().map(|(i, p)| {
    let mut v = pane_info(*i, p);
    v["attached"] = json!(s.clients.values().filter(|c| c.subs.contains(i)).count());
    v["title"] = json!(String::from_utf8_lossy(p.term.title().unwrap_or(b"")));
    v
}).collect::<Vec<_>>()}),
```

Plain reading: build a JSON value for every pane straight from the daemon's state. No lock, because this code is the only thing running on the state. The request is parsed from a loosely typed JSON value (`v["pane"].as_u64().unwrap_or(0)`), so a wrong field name is a silent default, not a compile error.

**What is easier to get wrong.**

- *Go:* lock order. If one path locks a pane and then the global lock, and another does the reverse, the daemon freezes. This code avoids it by convention. The round 3 daemon has 59 lock and unlock calls in one file (**measured**, `grep -c "mu.Lock\|mu.Unlock" tui-client/daemon.go`), so the convention gets heavier as features arrive.
- *Rust:* the loosely typed JSON. A typed request enum with serde would make the compiler check every field; the spike did not do this, and Go's spike used a typed `Req` struct with `json.Unmarshal`. So on this one point the Go spike was stricter than the Rust spike, by choice, not by language. Both languages can do either.
- A slow request on the one thread blocks everything behind it (herdr #6122: pane listings block the main thread for seconds). In Go, a slow request only blocks its own goroutine.

## 3. Working with Ghostty's C library

**How the binding works.**

- **Go: `go-libghostty` (cgo).** cgo is Go's way of calling C: the binding includes the C header, and Go code calls `C.something`. The binding wraps every C call in a normal Go method and turns every C callback into a Go closure (the example in 2b). Our spike wrote no C. The binding links the library statically, so the final program has no outside library to install (**read**, its README; **measured**, the binary links only system libraries).
- **Rust: `libghostty-rs`** has two crates: `-sys` (the raw C declarations, generated from the header) and a safe layer (`Terminal`, `RenderState`, key and mouse encoders), which uses traits (`OnProgramStatus`) for callbacks. herdr does not use it: herdr vendors Ghostty's source, builds it with Zig from its build script, generates raw bindings itself and wraps them in 5,079 lines of its own (**read**, `codebases/herdr.md`; 4,076 unit tests and 968 `unsafe` mentions in that tree, 505 of them in the binding crate, **measured** by `grep -rn unsafe`).

**What went wrong in each spike.**

- *Go:* fetching the module through the Go proxy hung for over two minutes in round 2, so the spike pinned a clone with a `replace` line. **I could not reproduce it today:** `go get go.mitchellh.com/libghostty@main` finished in 25 s, including downloading the Go 1.26 toolchain the module demands (**measured**). So treat it as an intermittent network event, not a property of the library. One real nuisance: the module requires a newer Go than the one installed (1.26 vs 1.25.1; tuios already needs 1.27.3), so Go's automatic toolchain download kicks in.
- *Rust:* the published crate (0.2.2) always builds Ghostty from source with Zig, and Zig 0.15.2 here could not do it. The git version links a prebuilt library but declared Rust 1.96 against our 1.95; one line needed a local patch (**measured**, round 2). I rebuilt it today from the patched checkout: clean build 5.0 s once crates were cached (**measured**, `./build.sh`). About 20 minutes of friction the first time against Go's 5.

**Who maintains each, and how active (read via `gh api`, 2026-12-21).**

| | go-libghostty | libghostty-rs |
|---|---|---|
| Main author | Mitchell Hashimoto (Ghostty's author): 95 of 103 commits | Uzaaft 304 and pluiedev 202 commits, community |
| Last 60 days | 11 commits; "update libghostty" on 10-21, 11-05, 11-22; binds new key and mode features within a day of Ghostty adding them | 100+ commits, "release for libghostty-1.0" |
| Releases | none (a pseudo-version of a commit), API explicitly "not stable" | crates.io v0.2.0 (June), v0.2.2 (September) |
| Open issues | 0 | 14 (a soundness report: `to_reader` exposes uninitialised memory) |
| Stars | 171 | 429 |
| Also used by | tuios pins it (commit of 11-23) | cmux's daemon and others wrap their own |

Reading it: both are alive. The Go one has the better author (the person who changes the library also changes the binding) but no version numbers, so we must pin a commit. The Rust one has more contributors and real releases but follows Ghostty a step behind and has an open soundness issue.

**When Ghostty's library gets a new version.** Both bindings track it with a "bump" commit. For us: copy the new prebuilt xcframework, bump the pinned binding commit, rebuild, run the redraw and oracle tests. The same work in both languages; Go's binding moves first. If a binding stalls, the fallback is the C API directly: from Go through cgo (more code, familiar), from Rust through `-sys` (the unsafe layer). The libghostty-vt release ships a signed prebuilt library for Apple, Windows and WebAssembly **but not Linux**, so Linux needs Zig 0.17 to build it, in both languages.

**What cgo costs, in practice (Go).** All **measured** or **read** from round 2 unless noted:

- Building needs a C compiler and `pkg-config`; the build fails with `CGO_ENABLED=0`. Clean build 10.6 s, a one-file change 1.6 s (**measured** today).
- **Cross-compiling is not "set GOOS and go".** You need a C cross-compiler and the library for the target. Since we are macOS first and Linux later, this is a CI matter, not a daily one.
- Debugging across the C boundary is poor (**opinion**): a crash inside the library shows C frames, and the Go debugger does not follow.
- The scheduler: a cgo call occupies an OS thread for its duration. Our calls are microseconds, so it does not matter (**measured**: equal speed to Rust). It would matter only if a C call blocked. The library calls our callbacks on the calling thread, so no thread surprises (**read**).
- The round 3 client added 12 lines of its own C to read a program's working folder (`proc_pidinfo`), so "no cgo of our own" ended on the first extra macOS call (**read**, `tui-client/layout.go`). Rust's `libc` crate would call it with an `unsafe` block instead (opinion: probably available, not checked).

**What Rust FFI costs.**

- `unsafe` blocks for our own system calls (10 in the spike, 9 for the pty); none for the Ghostty binding itself, which hides them.
- `Terminal` is not sendable between threads, which forces the one-owner-thread design. It is the right design, and the compiler makes it the only design.
- The newest-compiler dependency (the Rust 1.96 line). Go has the same shape (needs Go 1.26+), and both auto-install a toolchain: Go does it silently, Rust through `rustup`.
- Building from source needs Zig unless you point at the prebuilt library, which is what the spike does.

## 4. The traps each language set in the spikes

| Trap | Language | How bad | How found | One-time or recurring |
|---|---|---|---|---|
| `signal.Ignore(SIGHUP)` in the daemon is inherited by every child program, so panes survived their own kill and a daemon crash as orphans | Go | Real: orphaned shells and agents | A kill test: SIGKILL the daemon and count survivors (**measured**) | **Recurring class.** A process setting that exec inherits; the compiler cannot see it. Rust's `std` has the same inheritance rules, the Rust spike simply never set the ignore (it used `kill(-pid, SIGHUP)` directly). Either language needs the same test |
| A 1 ms sleep after each read to "batch" cut throughput from 84 MB/s to 0.9 MB/s (about 90x) because macOS pty reads return about 1 KB | Go | Severe for a sleep that looked harmless | Throughput test with a 37 MB `cat` (**measured**) | One-time lesson, and **language-independent**: any language that sleeps there has it. The Rust spike batched through the channel instead |
| The terminal must be freed explicitly or about 50 MB per 50,000-line pane leaks | Go | Medium: memory grows with every closed pane | Memory check after killing panes (**measured**, 168 MB back to 17 MB) | **Recurring class** in Go for any C-held resource (also formatters, encoders). Rust's drop frees them for you. This is the clearest case where Rust's rules remove a whole bug class |
| Compile errors: 4 on the first build round, then 0, 0, 1 | Rust | Cheap: seconds each, all types (`u16` against `u32`, a lifetime count) | The compiler | **Recurring** but cheap, and falling as the code stabilises. One cost: render-state iterators with lifetimes could not be stored next to the terminal and had to be recreated per frame |
| Binding needs a newer compiler than installed, patched locally | Rust | 20 minutes lost | Build failure | One-time per toolchain bump; recurs each time the binding raises its minimum |
| Ten `unsafe` blocks for the pty (9 in one 65-line file) | Rust | Low: written once, worked first time, no crashes | By reading | One-time; hide behind `portable-pty` and it disappears |
| The terminal API is not thread-safe (library rule) | Both | Go: one mutex per pane by hand. Rust: compiler-enforced single owner | Docs | Go: recurring discipline. Rust: solved by the type |
| Callbacks must not re-take the lock held by the caller | Go | A deadlock waiting to happen, kept at bay by comments | Reading | **Recurring class** in Go. In Rust the callback has no access to the pane at all |
| `Rc<RefCell<...>>` double borrow panics | Rust | Low | not hit in the spike | Possible; a smaller form of the lock bug |

**Summary of the pattern (opinion, from the table).** Go's traps were all things the program did at run time that a short test exposes: three bugs, all found by tests of the daemon behaving over time. Rust's traps were mostly told to us by the compiler before running, with cost measured in minutes. The two classes that recur in Go (C resources to free, lock discipline) are exactly what the Rust compiler removes. The two that cross the language line (inherited signals, read pacing) are not removed by either.

## 5. The libraries each would lean on

The daemon is perhaps a third of the tool. The rest is drawing, search, the CLI and tests.

| Need | Go | Rust | Who wins |
|---|---|---|---|
| **Drawing the interface and popup** | Bubble Tea v2 and Lip Gloss v2 (charm.land), the stack behind tuios (**read**, tuios `go.mod`: bubbletea v2.1.1, lipgloss v2.1.1, plus Charm's `ultraviolet` cell buffer and `x/ansi`). The round 3 spike did not use Bubble Tea: it hand-drew from the emulator's cells (`ui.go`, 898 lines). My round 2 note guessed Bubble Tea's string views fit per-cell blitting poorly (**untested**); tuios shows a cell buffer underneath works | ratatui 0.30 with crossterm (**read**, workmux and herdr `Cargo.toml`). Its model is a buffer of cells that is diffed each frame, which is the same shape as "blit a pane's cells" | **Roughly a wash.** Lip Gloss gives the look of tuios cheaply (styles, borders, themes); ratatui is the more natural fit for pane grids. The popup/navigator (mockups were drawn in the Charm style) is easier in Go |
| **SQLite with full-text search** (the session index) | `modernc.org/sqlite`, pure Go, no C compiler: used by agent-deck (**read**). **Measured:** an FTS5 index and `match` query built with `CGO_ENABLED=0` in 10 s into a 9.8 MB binary and returned the right row. The cgo option is `mattn/go-sqlite3` (not run) | `rusqlite` with `bundled` feature compiles SQLite from C. **Measured:** the same FTS5 query worked; 27.6 s build on a busy machine, 2.2 MB binary | **Wash.** Both work first time. The pure-Go driver is slower than C SQLite (**reported**, not measured), irrelevant for a session index |
| **Pty handling** | `creack/pty` (standard, quiet but stable, **reported** 1,263 importers) or Charm's `x/xpty` (tuios) or the 40 lines in the spike | `portable-pty` (WezTerm's; herdr vendors and patches it: 2,571 lines) or `nix` or the 65 lines in the spike | **Go slightly**: nothing needed patching in the spikes. Rust's best crate needed a patched copy in herdr |
| **JSON and the socket protocol** | `encoding/json` and `net` in the standard library; typed structs; zero dependencies | `serde` and `serde_json` (the spike has 4 direct dependencies); typed enums give exhaustive request handling | **Rust slightly** on type checking of every message; **Go slightly** on zero setup. A wash for JSON lines |
| **Testing support for fast multi-step workflows** | Goroutines and interfaces: run the daemon in-process in a test with a fake program behind an interface, check state by calling it. Fast (milliseconds), `go test -race` for concurrency. Table-driven tests and golden files with the standard library or `go-cmp`. No standard snapshot tool; golden files in `testdata/` do the job | Threads, channels, traits: same in-process shape, with Zellij's whole-app harness as a proven example (a real server and client in one process, fake pty, `wait_until` with a deadline instead of sleeps; 89 test files, **read**). `insta` snapshot tests (Zellij has 1,206 snapshots, **read**), `cargo nextest` for parallel runs | **Rust has the better tools for snapshots and a worked example (Zellij)**; **Go has the faster compile loop for the tests** and the race detector. Section 6 and 9 return to this |
| **A second emulator as referee in tests** | `charm.land/cvt` (Charm's emulator, v1.0 on 2026-12-04, 20.7k lines, 209 tests; 67 of its 71 commits from one community contributor) is the pure-Go one (**reported**). `vt10x` is dead | `alacritty_terminal`, used by Zellij as its referee in cell-by-cell comparisons (**read**), also `wezterm-term`, `vt100` | **Rust wins.** `alacritty_terminal` is mature and is what Zellij's own test oracle uses. For Go, either use cvt (young) or run `alacritty_terminal` as a small separate helper program (a tiny Rust binary that reads bytes and prints cells), which works from either language. Opinion: the helper is the sounder design anyway, since a referee that shares no code with the daemon is a better referee |
| **Plain CLI (`ph list`, `ph new`)** | `cobra` or the standard `flag` package | `clap` | Wash |

**Where one language has a clear advantage:** Rust for the referee emulator and snapshot testing; Go for the drawing style of tuios. Everything else is a wash.

## 6. Built by agents

### The two spikes (measured, same machine, round 2)

| | Go | Rust |
|---|---|---|
| Lines for the same spec | 1,370 (daemon core about 640) | 1,069, 968 without blanks and comments (daemon 387) |
| Compile errors | 0 across 7 builds | 4, 0, 0, 1 across 4 rounds |
| Runtime bugs found by tests | 3 (signals, sleep, free) | 2 shared with Go (doubled query answers, input in compose mode) plus the unbounded client queue |
| Fluency, as the worker rated it | "High" | "High. Most code compiled on the first or second try" |
| Clean build, empty build cache (today) | 10.6 s | 5.0 s (crates already downloaded) |
| One-file change (today) | 1.6 s | 1.3 s release, 0.6 s debug |
| Binary, stripped | 5.5 MB | 2.1 MB |

Measured with `./build.sh` in each spike folder (`time`, empty `GOCACHE` or fresh `CARGO_TARGET_DIR`), 2026-12-21, machine busy with other workers.

### The agent-built tools

| Tool | Language | Size | Tests | Pace and shape |
|---|---|---|---|---|
| tuios | Go | 933,771 non-test lines, 559,171 test lines | 8,593 `Test`, 111 `Fuzz`, 231 `Benchmark` | One maintainer, about 90 commits a day since October, 10,028 commits (**read**, round 2) |
| herdr | Rust | 266,057 in `src/`, 20,559 in `tests/`, plus the 11,620-line binding | 4,076 unit and 270 integration | 1,889 commits and 99 releases in nine months; TUI work stalled in November as the team moved to a native app (**read**) |
| Zellij | Rust | about 607k lines | 8,512 tests, 1,206 snapshots | Six years; humans, only 3 commits this year with a Claude trailer (**read**) |
| cmux daemon | Rust | 443k lines (the whole app adds 640k of Swift) | many; UI tests on rented Macs | 268 of the last 400 commits carry a Claude trailer; merged by an agent reviewer (**read**) |
| agent-deck | Go | 3 MB of Go for status detection alone | not counted | agent session manager (**read**, round 2) |
| workmux | Rust | 119,393 lines | not counted | one person (**read**, round 2) |

What the table says: **both languages scale to hundreds of thousands of lines under agents, and both do.** Size follows the number of features agents were asked for, not the language. The warning in round 2 stands in both: tuios and cmux are the cautionary tales for scope, one in Go, one in Rust.

### Loop times as the code grows

Measured today, on a machine shared with several other workers, so absolute seconds are noisy and the shape is the point.

| Project | Language | Clean build | One-change rebuild |
|---|---|---|---|
| core-go spike | Go (cgo) | 10.6 s | 1.6 s |
| core-rust spike | Rust | 5.0 s | 1.3 s (release) |
| tuios, 933k lines | Go (cgo) | 45 s, including downloading modules | 14 to 16 s (a function added in its biggest package) |
| agent-deck | Go | 104 s, including downloading modules | not measured |
| workmux, 119k lines | Rust, release profile with full link-time optimisation | 369 s | 315 s release (link-time optimisation re-does the whole thing); `cargo check` 5 s after the first run (39 s cold) |

Reading it:

- **Both stay fast while the project is small.** The spikes are equal.
- **At large size, a Go change stays in the seconds** (tuios, 933k lines: 15 s). **Rust's quick checking stays in the seconds too** (`cargo check` 5 s on workmux), **but a release build can take minutes** because workmux asks for full link-time optimisation. Agents can use `cargo check`, debug builds or a release profile with `lto = false`, so this is a setting, not a law. (**opinion**: but the setting has to be chosen and held; Go has no such setting to forget.)
- CI wall time (**read** via `gh run list`, rough): herdr's CI about 7 minutes on a success; tuios about 11 minutes for CI and 4 for its end-to-end terminal tests (and its main branch was red on 2026-12-21, which shows tests being used, not that they are slow); Zellij's integration job 21 minutes, unit tests 10 (Linux) and 19 (macOS) (**read**, `codebases/zellij.md`). Bigger codebases have longer test loops in either language. The rule here (fast verification) is about what we choose to run per edit, not which language.
- The tuios `session` package alone (64,894 lines of tests) took about 4 minutes to run (**measured**, 3:58 on a busy machine, `go test ./internal/session/`) (a warning about volume of tests, not about Go).

### Bug classes in the trackers (reported)

Crude counts of issues whose title contains the word, from `gh issue list --search "<word> in:title"`, all states:

| | Total issues | panic | deadlock | freeze |
|---|---|---|---|---|
| Zellij (Rust) | 3,104 | 69 | 0 | 14 |
| herdr (Rust) | 3,183 | 8 | 1 | 32 |
| tuios (Go) | 452 | 2 | 1 | 1 |

These are small and cannot be compared fairly (different ages, users, sizes). They do say: panics are a real class in Rust tools (usually an `unwrap` on something unexpected), and freezes and lag are the class in the one-main-loop designs. The dominant bug class in all of them is the same and has nothing to do with language: terminal behaviour (keys, paste, status detection, drawing) - see the round 1 landscape. Matches the rule that tests should be workflows, not component checks.

### What the published evidence says (all **reported**: search summaries, not opened in full)

- **SWE-bench Multilingual** (300 tasks, 9 languages): Rust had the highest resolution rate, C and C++ the lowest, Python strongest overall.
- **Multi-SWE-bench** (a NeurIPS 2025 paper): Go and Rust both far below Python; for Claude 3.7 Sonnet about 5.4% Go and 6.7% Rust, the best agent about 12% on Rust. Rust slightly ahead, both weak. Models are 2025 vintage.
- **LoLBench and Claw-SWE-Bench** (2026): on LoLBench Rust 46.3% against Go 13.5%; on Claw-SWE-Bench Go is the worst language for every model in the table.
- **Practitioners:** several posts argue the Rust compiler is "structured, deterministic feedback" and that models self-correct after an error in one or two attempts (not rigorous). Armin Ronacher (Flask, Sentry), a long-time Rust developer, reportedly chose Go for his agent startup because Go "wastes less time on whether this change is actually correct" for humans and agents. A popular DEV piece's "2.3x" Copilot claim for Rust is unsourced and I discard it. No source I found ran the same task in both languages.

**Grade: weak.** Benchmarks differ in tasks, agent set-ups and model dates, and they disagree about the direction. They measure fixing bugs in existing popular repositories, not building a new daemon. The only direct evidence for our case is the spikes: both agents produced a working daemon with a few minutes of iteration.

### Strictness and a factory

- **Rust's compiler catches more before any test runs:** thread misuse, forgotten frees, forgotten match cases, type slips. In a factory where agents work without the owner watching, this is a free reviewer. The cost is iterations: 5 compile errors in 4 rounds of new code here, each cheap. Agents sometimes fight the borrow checker with clones and reference-counted boxes (`Rc<RefCell>` above is an example), which compiles and quietly adds run-time checks (**opinion**).
- **Go compiles almost anything**, so correctness leans on tests, the race detector and review. Verification by fast multi-step workflows is planned anyway. The Go spike's three real bugs were found by workflow tests (kill the daemon; push 37 MB through; close a pane and check memory), not by unit tests.
- **Neither language checks the thing that hurt most**: what real terminals and agents send. Only workflows against a real terminal, and the oracle against tmux, catch that, in either language.
- Opinion: with that rule, the strictness of Rust is worth more to a project made of many small pure functions and less to one made of long-lived processes, sockets and C callbacks, where most bugs are about timing and protocol. Phactory is the second kind.

## 7. Reading and owning it

**Which is easier to review (opinion).** Go: no lifetimes, no traits, errors as ordinary values, one way to do most things. The Rust spike shows what costs attention in review: `Rc<RefCell<...>>`, `.unwrap_or(0)` chains on JSON, lifetime marks, `unsafe` blocks, and a heavy `match`. The less syntax stands between a reviewer and the design the better. Against that, a Rust compile success tells more than a Go one.

**Concurrency in a daemon with one goroutine or thread per pane.**

- Go: a goroutine per pane read, a goroutine per client, a mutex per pane, a channel per subscriber ("straightforward", the worker said). A pane's death or a slow client stops only its own goroutine. Discipline needed: lock order, the callback rule, and freeing. `go test -race` is the safety net.
- Rust: threads for blocking reads, one owner thread, channels. The compiler enforces it. A slow request blocks the owner thread (herdr #6122), so heavy work must be moved off it by hand. `tokio` (async) is what herdr uses for its main loop and is a second model to learn (**opinion**: not needed for the first version).

**Error handling.** Go: `if err != nil` everywhere, verbose, easy to ignore (the spikes ignore many errors with `_ =`). Rust: `Result` and `?`, shorter, and unused results are warned. The Rust spike also ignores errors (`let _ =`) in the same places. A wash in practice; Rust marginally harder to ignore silently.

**How large the first version is likely to get.** From the round 3 findings: the daemon core about 640 lines (Go) and 3,500 lines for the whole product somebody could live in (daemon plus client plus a few features, **estimate** from round 2 and round 3, Go, images left out). Rust spike was 22% smaller than Go for the same spec (1,069 against 1,370). Do not take this literally; the Rust spike had no benchmark file and the Go one did. Opinion: the first version is 4,000 to 6,000 lines in either language once search, notifications and the CLI are in, and it will not be the language that decides whether it grows to 100,000.

**Reuse with tmuxwright.** I read its README and layout, read-only (at its commit of 2026-04-26). It is a Playwright-style test framework for terminal apps: a Rust engine daemon (`tmuxwright-engine`) with a TypeScript SDK over JSON-RPC on stdio. Seven crates, about 7,500 Rust lines: core 2,130, rpc 1,558, tmux 1,494, term 1,359 (a screen model that parses captured output with `vte`), engine 919. Honest assessment:

- **It drives tmux as its substrate** (starts panes in tmux, sends keys, captures screens). Phactory replaces tmux, so tmuxwright cannot run phactory as it is. Phactory would be a *client of its command line* in either language: a test script calls `ph new`, `ph send`, `ph text` and asserts on what comes back, which any language does.
- **Shareable in Rust:** its screen model (`tmuxwright-term`) overlaps the job of a second emulator, but it is a parser of tmux captures, not a referee of Ghostty; the JSON-RPC crate and the "wait until stable, with a deadline, not sleeps" idea (`stability.rs`) are the pieces worth borrowing. That is perhaps 1,500 to 2,000 lines of reusable thought, not code that drops in unchanged, and it points back at the testing idea more than the language.
- **Verdict (opinion):** choosing Rust would make borrowing from tmuxwright easier, but this alone is not a reason. Sharing is under 10% of the tool in the best case. A cheaper link: use tmuxwright, unchanged, as an extra black-box test layer that attaches the *client* running inside a tmux pane, which works whatever language phactory is in.

## 8. Shipping it

| | Go | Rust |
|---|---|---|
| One binary | Yes. Statically linked Ghostty library, only system libraries (**measured**, round 2) | Yes (**measured**) |
| Size, stripped | 5.5 MB (**measured**, `-ldflags='-s -w'`); 10.4 MB unstripped. A pure-Go SQLite adds about 4 MB (9.8 MB test program) | 2.1 MB (**measured**); rusqlite adds little (2.2 MB test program) |
| Homebrew | A formula builds from source with `go build` (needs the C compiler and the prebuilt library), or ships a prebuilt bottle per platform; tuios ships through Homebrew (**read**) | Same; herdr and Zellij ship through Homebrew and a curl installer (**read**) |
| macOS signing and notarisation with a C library linked in | Not tested by anyone here. A statically linked library is just part of the executable, so signing treats it as one binary in both cases (**reasoned**, not tested). The AMFI log shows harmless ad-hoc-signature lines in both (**measured**, machine spike) | Same |
| Linux builds | The library ships no Linux prebuilt: build it with Zig 0.17 in CI, then cgo needs a C cross-toolchain or a Linux runner | Same library step; Rust cross-builds need a linker and often `cargo-zigbuild` or a Linux runner. herdr builds the library inside its Cargo build, with Zig |
| Startup of a short-lived `ph list` | Go starts in roughly 5 to 10 ms (**estimate**, not measured for these binaries). The runtime spins up several threads | Rust starts in roughly 1 to 3 ms (**estimate**). Both are far below the cost of the round trip to the daemon; **I did not measure** the real `ph` command because the spikes' CLI includes the daemon |

For agents calling `ph` hundreds of times a day, 5 ms or 2 ms is invisible next to the model. Measure it once the CLI exists; a cheap check is `hyperfine` on `ph list` against a running daemon.

## 9. The honest summary

| Factor | Winner | How much it matters for phactory |
|---|---|---|
| Ghostty binding: author, closeness to the library | Go (the library's own author) | Medium. Both are alive; Go's has no versions, Rust's has an open soundness issue |
| Ghostty binding: setup friction in the spikes | Go (5 min against 20) | Low (one time) |
| Bugs the compiler removes before running (threads, frees, matches) | Rust | **High** in a factory with little human review |
| Bugs only found when running (signals, pacing, protocol, terminal behaviour) | Neither | **High**: the dominant class, and tests of workflows catch them either way |
| Build and check loop time | Go slightly, at large size; equal while small | Medium. Rust needs a disciplined profile |
| Reading by a person | Go | **High**: a person reviews rather than writes |
| Agent writing and repair | Not separable on the evidence | Medium, unknown |
| Drawing the interface and popup | Go (Charm's look, tuios shows it) | Medium: the navigation is the product's face |
| Referee emulator and snapshot tooling | Rust | Medium: the referee can be a helper in either language |
| Concurrency: a daemon with a goroutine or thread per pane | Rust for safety, Go for easy | Medium |
| Session index (SQLite and FTS) | Wash (measured both) | Low |
| Binary size, start-up | Rust | Low |
| Linux and cross-builds | Wash (the library is the hard part in both) | Low now, medium later |
| Reuse of tmuxwright | Rust slightly | Low |
| Code size for the first version | Rust slightly | Low |

**The three factors that should decide it:**

1. **Who reviews, and how.** A person mostly reads and judges. Go has less syntax to read past. This points to Go.
2. **How mistakes are caught in an agent factory.** Rust's compiler removes the recurring Go classes (free what C gave you, lock discipline). This points to Rust. It is the strongest argument for Rust, and it is real, but narrower than it sounds: of Go's three spike bugs only one (the forgotten free) is a class Rust's rules remove. The inherited signal and the sleep would bite in either language. So the compiler's advantage covered about one of the three.
3. **Distance to the Ghostty library and the drawing look.** Go has the library author's own binding and the Charm stack that gave tuios its look. This points to Go.

**Recommendation (opinion): Go**, with these safeguards that cost little and take back most of what Rust would give:

- Run `go vet` and `go test -race` on every edit as part of the fast check (the race detector is the stand-in for the compiler's thread checks).
- Wrap each C-held resource (terminal, formatter) in one small type with an explicit `Close`, and write one workflow test that creates and kills panes in a loop and fails if memory grows.
- Keep one owner goroutine per terminal where practical (the single-owner pattern), so the lock count stays small.
- Pin the binding commit and the library version, and keep a copy of the module in the repository so a flaky fetch cannot stop a build.
- Run the second emulator referee as a separate helper (alacritty_terminal in a few lines of Rust), which keeps the choice of the daemon's language free of that dependency.

**What would make Rust the right choice:**

- The go-libghostty binding stalls, or the author changes the API faster than we can follow (check: the last 3 months of commits and whether tuios keeps pinning forward).
- Race bugs appear in the Go daemon that the race detector and tests do not catch within the first two or three weeks of the factory. That would show the compiler's checks matter more than reading comfort.
- The owner decides to reuse tmuxwright's engine code directly, or to build a single binary that also acts as a test driver.
- A real need for very low memory per pane or startup time appears (not seen so far).

**Does the evidence separate them? Not clearly.** The spikes cannot tell us how agents behave over months and tens of thousands of lines, and published benchmarks disagree. A cheap experiment that would help, about half a day: give the same agent the same spec for one feature that exercises both weaknesses (for example: "add a `ph watch <pane>` event stream with several clients, a slow client and a pane that dies, plus a workflow test") in each spike's code, three runs each, and record iterations to green, bugs found by the workflow test afterwards, and the lines changed. That measures what the compile-error counts only hint at. It does not need a decision first, since both spikes already exist.

## What this means for the design

- Choose Go unless the experiment above, or a binding stall, says otherwise; it is a reversible choice because the protocol is the contract. Any client or helper can be written in the other language later without touching the daemon.
- Keep the Ghostty-touching code in one small package (create, write, resize, redraw, encode, callbacks, `Close`) with a pinned binding commit, so a language change or a binding change is a few hundred lines.
- Put the daemon's state behind a single owner where possible, and write the request and event types as typed structs, for the compile-time checks that Go can give.
- Test as the rule says: in-process workflows with fake programs behind an interface (milliseconds), plus a few real-terminal runs. Do not add per-function tests as a language workaround.
- Use the second emulator as a separate helper program, so the referee is independent of the daemon's language.
- Do not move to async or a plugin system in the first version, in either language.

## Not done / could not read

- No measurement of agents writing the same feature in both languages. The experiment above is the way to get it.
- `go test -race` was not run on the Go spike; the claim that it would find the locking mistakes is **read**, not **measured**.
- Startup time of the `ph` command, Developer ID signing and notarisation, and a Linux build were not done (no certificate, no Zig 0.17 here).
- The published benchmark numbers are from search summaries, not from reading the papers' tables; the Ronacher remark is secondary. I did not open the Register piece on DHH's comparison.
- Build timings were taken on a machine shared with several other workers (the spikes and the tuios and workmux builds ran at the same time as other jobs), and tuios/agent-deck "clean" builds include downloading modules. Zellij and herdr were not built (Zig 0.16 for herdr, and about 20 minutes cold for Zellij); their CI times are rough wall-clock figures from `gh run list`.
- The pure-Go referee `charm.land/cvt`, `mattn/go-sqlite3`, `creack/pty` and Bubble Tea as a pane-blitting layer were not run.
- Tracker counts are title searches, not a classification of bugs.
