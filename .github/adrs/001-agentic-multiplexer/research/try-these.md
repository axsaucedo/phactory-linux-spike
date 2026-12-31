# Try these

Written 2026-12-20. A hands-on guide to four tools from [landscape.md](landscape.md), plus two optional ones, so you can feel the different models next to tmux before round 2 decides the navigation. About 5 minutes each, 30 minutes in all.

**Summary.**

- The four: **herdr** (agent sidebar, TUI in iTerm, closest to tmux), **tuios** (attention inbox with "oldest first" jump, TUI in iTerm), **cmux** (native Mac app with the best notification and unread queue), **tty7** (native app that groups tabs by repo and searches past agent sessions). Optional: **Zellij 0.46** (mature multiplexer with an Attention Inbox) and **Ghosthub with kwt** (Kenn's hub over your existing tmux).
- All of them were installed and launched on a test Mac on 2026-12-20 (measured, details per tool). None of them was given access to the Claude settings or the tmux server.
- Each one runs beside tmux. Your default tmux server, `~/.tmux.conf` and `~/.claude` were not touched. Start each in a **new iTerm tab, outside tmux**, so prefix keys do not collide.
- **One thing to decide before you try.** herdr, tuios and Ghosthub (through kwt) can install "integrations" that **write hook entries into `~/.claude/settings.json`** and a hook script into `~/.claude/hooks/` (read: https://herdr.dev/docs/integrations/, `tuios integration --help`). Without them, herdr and tuios still detect Claude by reading the screen, which is enough for a first try. If you want the full experience, back up first (`cp ~/.claude/settings.json ~/.claude/settings.json.bak`) and uninstall afterwards with the command given per tool. cmux needs no install: its `claude` wrapper adds hooks per launch with `--settings` (measured: read the wrapper script in the app bundle).

## What to look for in every tool

Keep these four questions in mind; they are what round 2 decides.

1. **Who needs me?** With three agents running, how fast do you find the one waiting on you, and do you trust what the screen says?
2. **Moving between projects.** How do you open a project, and does the tool organise projects for you or make you name and arrange them?
3. **Finding a session.** Can you find yesterday's session by what it was about, and open it in the right place?
4. **Throwaway.** Start a quick session in a temp folder. Can you later keep it (name it, move it to a project, resume it)?

A useful setup for all of them: two real projects you use daily, plus a throwaway folder made with `mkdir -p /private/tmp/try-$(date +%s)`.

## 1. herdr

**What it is.** The agent-first multiplexer with the biggest following: a server keeps your panes alive like tmux, and a sidebar shows every agent's state (working, blocked, done, idle) rolled up to its workspace. Mouse first, keys via a `ctrl+b` prefix.

**Installed (measured).** `brew install herdr` gave herdr 0.9.5 in `/opt/homebrew/bin` with no dependencies. Launched in an isolated tmux server it showed the sidebar and the first-run screen, which offers integrations for claude, codex, copilot and opencode.

**Start.**

```sh
cd ~/code/<a-project> && herdr
```

**Five minutes.**

1. Press Enter through the first-run screen. On the integrations screen press `esc` to skip (screen detection still works) or install `claude` if you made the backup above.
2. Start `claude` in the first pane and give it a small task. Watch the agents section of the sidebar change state.
3. `ctrl+b` then `v` splits right; start a second `claude` there. `ctrl+b` then `c` opens a new tab.
4. Open a second workspace for your other project from "new" in the sidebar (or `cd` there and start a pane). Start an agent, ask it something that needs a permission, and switch away. See whether the sidebar shows it as blocked and how you get back to it (click it in the sidebar).
5. Pain 3: open a workspace in the `/private/tmp/try-...` folder and start a session. Notice there is no way to mark it throwaway or promote it.
6. Detach with `ctrl+b` then `q`, run `herdr` again: everything is still there. `ctrl+b` then `?` shows every key.

**Compare.** The sidebar as the main way to see "who needs me", against a tmux popup. Typing latency with several busy agents (a known complaint, herdr #1134). Whether mouse first suits you.

**Remove.**

```sh
herdr server stop
herdr integration uninstall claude   # only if you installed it
brew uninstall herdr && rm -rf ~/.config/herdr ~/.local/state/herdr
```

## 2. tuios

**What it is.** A Go TUI multiplexer and tiling window manager with a daemon. Its standout is the **Inbox**: everything waiting for you across sessions (approvals, questions, errors, finished turns), with a key that jumps to the **oldest** one. The closest thing to your "next agent waiting on me" key, built in.

**Installed (measured).** `brew install tuios` gave 0.13.3 ("pure-Go backend"). It launched to a welcome screen with a sessions rail and an offer to use Zellij-style keys.

**Start.**

```sh
cd ~/code/<a-project> && tuios
```

**Five minutes.**

1. On the welcome screen, `n` opens a new window (a terminal); `?` shows help; `ctrl+p` opens the command palette. tuios is modal: it has a window-management mode and a terminal mode, so read the hints at the bottom when keys seem to do nothing.
2. Start `claude` in two windows with small tasks, one of which will ask for a permission.
3. Open the Inbox with the prefix then `i`, and jump to the oldest waiting item with the prefix then `o` (read: README; check the exact prefix with `?`). Try answering from the Inbox without visiting the pane.
4. `N` makes a new session; use one per project and switch with `alt+shift+n` and `alt+shift+p`, or the number keys in the rail.
5. Quit, run `tuios` again, and see what came back.

**Compare.** Inbox (a queue you work through) against a sidebar (a list you scan). Whether the feature surface feels like too much; its own issue tracker asks for a contextual help mode (#1673).

**Remove.**

```sh
tuios kill-server
tuios integration uninstall claude   # only if you installed it; see tuios integration --help
brew uninstall tuios && rm -rf ~/Library/Application\ Support/tuios
```

## 3. cmux

**What it is.** A native Mac terminal built on Ghostty's engine, with a vertical sidebar of workspaces, blue rings on panes that need you, and a jump-to-unread key. It replaces iTerm rather than tmux, and its processes stop when you quit it unless you turn on `cmux local-tmux`.

**Installed (measured).** `brew install --cask cmux` put cmux 0.65.2 in `/Applications/cmux.app` (signed) and a `cmux` command in `/opt/homebrew/bin`. I launched it in the background, confirmed it ran, and quit it. The bundle includes a PostHog analytics component; look in its settings if you want telemetry off.

**Start.** `open -a cmux`, or `cmux ~/code/<a-project>` to open a folder as a workspace.

**Five minutes.**

1. Open two workspaces, one per project (`cmux <path>` or the + in the sidebar). The sidebar row shows branch, folder and the latest notification.
2. Start `claude` in each, one with a task that will ask for a permission. Switch to the other workspace.
3. When the ring and badge appear, press `Cmd+Shift+U` to jump to the latest unread. With several waiting, `Ctrl+Cmd+U` marks the current one and moves to the next.
4. Open the Feed (`Ctrl-4`, per docs) and answer a permission request from there.
5. `Cmd+1..8` jumps between workspaces, `Ctrl+1..8` between tabs. Try `Cmd+Shift+F` for search, and notice it searches terminals, not past conversations.
6. Quit cmux and reopen it: the layout comes back, and Claude sessions resume through the saved ids.

**Compare.** The unread queue and inline answers against your popup. Whether a native window with real rings and badges is worth leaving iTerm for. Reliability of the indicators (a known complaint, #1027).

**Remove.**

```sh
brew uninstall --cask cmux
rm -rf ~/.local/state/cmux ~/.config/cmux ~/Library/Application\ Support/cmux
```

## 4. tty7

**What it is.** A native GPU terminal with a background server that keeps your shells alive. Two features nobody else has together: tabs **group themselves under their git repository** (worktrees nest under the repo), and `Cmd+P` **Search Everywhere** has a Sessions tab listing past agent sessions, current folder first, Enter to resume.

**Installed (measured).** The notarised release v26.10.0 was downloaded and verified with `spctl` (accepted, Developer ID). It is in `./tmp/tools/dl-tty7/tty7.app` inside this worktree, which **disappears when the worktree is removed**. I launched it in the background, it ran, and its `--daemon` stayed up after I quit the window, by design; I stopped that daemon. For a durable install:

```sh
mkdir -p ~/Downloads/tty7 && cd ~/Downloads/tty7
gh release download v26.10.0 -R l0ng-ai/tty7 -p 'tty7-26.10.0-macos-arm64.zip'
unzip -q tty7-26.10.0-macos-arm64.zip && mv tty7.app /Applications/
```

**Start.** `open -a tty7`.

**Five minutes.**

1. Open tabs in two of your projects and one in a worktree of one of them. Watch the sidebar file them under their repos without you doing anything. Pin a group.
2. Pain 2: press `Cmd+P`, go to the Sessions tab, and look for a Claude session from yesterday. Check how well the titles let you recognise it, and press Enter to resume it.
3. Start `claude` in two tabs; install the Claude integration in Settings > Integrations only if you made the backup, otherwise watch the status without it.
4. Right-click a pane with an agent and fork the conversation into a split.
5. Pain 3: open a tab in the `/private/tmp/try-...` folder. Note how it is grouped (by folder, not a repo) and that there is no promote.
6. Quit the app and reopen it: the shells are still running.

**Compare.** Whether the Sessions tab finds what you look for when you ask Claude to find a session today.

**Remove.** Quit the app, then `pkill -f 'tty7-app --daemon'`, then delete `/Applications/tty7.app`, and look for its settings under `~/Library/Application Support` and `~/.config` (not checked which it uses).

## Optional: Zellij 0.46

**What it is.** The mature Rust multiplexer, which in November added an Attention Inbox fed by agent status, session previews, and a session manager. Closest to "tmux, but with the agent parts built in".

**Installed (measured).** `brew install zellij` gave 0.46.1. It launched, and `Ctrl-o` then `w` opened the session manager with Inbox and Sessions tabs.

**Start.** `zellij` in a new iTerm tab. Dismiss the first-run offer to install Zellij.app unless you want it.

**Try.** Start two agents in tabs; open `Ctrl-o w` and look at the Inbox; type a session name to search or create; use previews to look into another session without switching. Its keybindings collide with editors (#1399), which you will feel coming from tmux.

**Remove.** `zellij kill-all-sessions -y && zellij delete-all-sessions -y`, then `brew uninstall zellij && rm -rf ~/.config/zellij ~/Library/Application\ Support/org.Zellij-Contributors.Zellij ~/Library/Caches/org.Zellij-Contributors.Zellij`.

## Optional: Ghosthub with kwt (Kenn Software)

**What it is.** A native Mac hub that attaches to your **existing** tmux sessions and shows agent badges and a "needs attention" sort, with kwt restoring sessions and conversations after a reboot. It is the "keep tmux, add a better window" option.

**Downloaded, not launched (measured).** Ghosthub 0.15.0 (notarised, Kenn Software Inc., checksum verified) and kwt 0.11.1 (`kwt version v0.11.1`) are in `./tmp/tools/` in this worktree, which disappears with the worktree. I did not launch Ghosthub, because it would attach to a live tmux server.

**Before trying, know that** Ghosthub will list and attach to the sessions of your default tmux server, and its agent badges come from `kwt agent-hook install`, which writes hooks into your Claude settings. Try it read-only first: open it, look at your sessions, and do not install the agent hooks until you have the backup.

**Install (durable).**

```sh
brew install kenn-io/tap/ghosthub kenn-io/tap/kwt
```

**Try.** Open it and look at how your current tmux session appears in the sidebar. Click into a pane. Open its Command palette (`Cmd+Shift+P`). If you install hooks, see the Approval, Input, Done and Working badges and the attention sort.

**Remove.** `brew uninstall kenn-io/tap/ghosthub kenn-io/tap/kwt`; `kwt agent-hook uninstall` if you installed hooks (check `kwt agent-hook --help` for the exact command).

## Not set up, and why

- **workmux** and **agent-deck** (the best of the tmux-native camp) depend on tmux in Homebrew, and installing them can upgrade tmux under a running server (measured with `brew deps` and `brew outdated`). They also create sessions on your default tmux server. agent-deck's v1.16.45 binary was downloaded into `./tmp/tools/dl-agentdeck/` and runs; it warns that tmux 3.4 has a control-mode crash bug (tmux #4980). Worth trying after you decide to upgrade tmux, with `tmux -L <name>` if the tool supports a separate socket.
- **T3 Code** (scratch threads you can turn into projects) is a chat app rather than a terminal, so it is in the landscape for its ideas, not here. `brew install --cask t3-code` if you want to see the scratch and cleanup flow.
- **Rex** is closed source and installed from superlogical.com; its value to us is its two protocols, which tuios, Zellij, herdr and cmux already show.

## Not done / could not verify

- No tool was used with a real Claude session, because that needs either your `~/.claude` (not to be touched) or a separate login. So agent detection, notifications, resume and session search were not seen working; that is what this guide asks you to look at.
- Key bindings for tuios's Inbox and cmux's Feed come from their docs, not from a run.
- Where tty7 and cmux keep their settings was not fully checked, so the removal steps may leave a folder behind.
