# A daemon that starts programs, on macOS

Last read: 2026-12-22.

A terminal app starts its shells as itself. A daemon outlives the terminal that started it, and macOS, the environment and signals all treat it differently. Most of these bugs show up days later, which makes them hard to connect to their cause.

## Whose permissions the panes have

macOS gives permissions such as the local network to an app, not to a program. Our daemon borrows those of the terminal that started it. When that terminal quits, programs in every pane can get "No route to host" for local addresses, while the internet and Apple's own `curl` still work. `[issue]`

- herdr has this open ([#808](https://github.com/herdrdev/herdr/issues/808)). herdr-core became a signed app started by launchd. tuios writes a small signed app that starts the daemon ([#1143](https://github.com/Gaurav-Gosain/tuios/pull/1143)). `[issue]`
- `setsid` is not enough. macOS can still end the daemon together with the app that started it. The reason is at the top of `platform/macos_launchd.rs` in herdr-core. `[src]`
- Signing must stay the same between versions, or macOS asks again. `[issue]`

**In phactory** the daemon is started with `setsid` and two forks from the client, and macOS does end it with its app. When an app is gone, `loginwindow` looks for what is left in the app's coalition, which no fork leaves. If the app is not allowed to run in the background, each of those processes gets SIGTERM about 1 s later, the panes' programs too. The first time, before macOS has a record of the app, it takes about 30 s. Disclaiming responsibility does not help. A launchd job started from the app is unloaded as well. A daemon that forks out of such a job lives, but has none of the terminal's grants for Documents, Desktop and Downloads. The setting that decides is the one for apps in the background in System Settings; we have not tried it. Evidence: `research/spikes/outlive-ghostty/REPORT.md` in the design record, 2026-12-24, macOS 27.3. `[run]`

The network part we have not tested here. To test: start `ph` from a terminal, quit that terminal, attach from another, and reach a device on the local network from a pane. Do not use Apple's `curl` for the check.

After a logout and login an old daemon can no longer look up the user, so ssh fails in new panes ([herdr-core #210](https://github.com/herdrdev/herdr-core/issues/210)). `[issue]`

## Whose environment the panes have

The daemon keeps the environment of the command that started it, and so does every pane after that. If an agent runs `ph` first, all later panes carry that agent's variables. herdr-core and tuios both fixed this by starting from the login environment or filtering. `[issue]`

herdr-core keeps a short list of variables and then runs the login shell once, without a terminal, to read the rest from it. tuios removes a long list of names it knows. `[src]`

**In phactory** the daemon that `ph` starts gets only a short list: who he is, `PATH`, the locale, `TMPDIR`, `SSH_AUTH_SOCK`, `TERM_PROGRAM` and what is meant for ph. We do not run the login shell to read the rest, because a pane runs a login shell itself and sets it again. A program opened by name (`ph new claude`) gets only the short list. `[run]`

## Signals and processes

- **Clear the signal mask in the child.** A program inherits blocked signals, and then Ctrl-C does nothing. tmux, herdr and cmux clear it. Ours does since 2026-12-22, and sets every signal back to its default, because ignored signals are inherited too. `[src]`
- **Killing the shell is not killing the job.** List the descendants first ([Boo #97](https://github.com/coder/boo/issues/97)). `[issue]`
- **A stopped program does not hear a hangup.** Wake it as well ([herdr-core #387](https://github.com/herdrdev/herdr-core/pull/387)). `[issue]`
- **Decide about `nohup`.** herdr-core lets programs that were detached on purpose live on, as tmux does. `[issue]`
- **macOS names a process after its binary,** not after the command typed. `[study]`

## Limits

- **104 bytes for a socket path.** Say so in the error. Zellij hung without a word ([#4957](https://github.com/zellij-org/zellij/pull/4957)). `[issue]`
- **256 open files by default.** herdr-core ran out at about 85 terminals ([#110](https://github.com/herdrdev/herdr-core/issues/110)). Ours raises it to 10,240 since 2026-12-22, and gives its panes the limit it was started with. `[issue]`
- **Keep the socket out of `~/Library/Application Support`,** or macOS asks about "data from other apps" ([cmux #5176](https://github.com/manaflow-ai/cmux/pull/5176)). `[issue]`

## One daemon per socket

A failed connection does not prove that the old daemon is dead. In tty7 a second server took that as proof, removed the first one's socket, and every session was lost. It now takes a file lock before it touches the socket. `[study]` herdr-core had a lock, but in the state folder, so a second core with another state folder ended the first one's programs ([#200](https://github.com/herdrdev/herdr-core/pull/200)). The lock has to belong to the socket. `[issue]`

**In phactory** a daemon takes a lock (`flock`) on `<socket>.lock` before it touches the socket or the programs the last daemon left, and holds it for its life, since 2026-12-22. A daemon that is only stopped still takes connections: macOS queues them, 600 in a row in our try. The case that did harm was a live daemon whose socket file was gone: the next one ended its programs. `[run]`

What we decided is in [adrs/engine.md](../../adrs/engine.md).
