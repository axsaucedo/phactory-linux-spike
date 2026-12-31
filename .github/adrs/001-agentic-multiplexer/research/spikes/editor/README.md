# Editor experiments (round 6)

Four small checks behind editor-and-notes.md. Each uses a throwaway Neovim with `-u NONE`, our own tmux server (`-L r6-editor`) or a `CLAUDE_CONFIG_DIR` under `./tmp`, so nothing touches the owner's Neovim, tmux or `~/.claude`. Run them from this folder. Results below are from 2026-12-21 on Neovim 0.11.5, tmux 3.4, macOS.

| Script | Question | Result |
|---|---|---|
| `remote_open.sh` | Can we open a file at a line in a running Neovim through its socket? | `nvim --server S --remote +42 f` does not honour the line (it opened a file named `+42`). `--remote-expr "execute('drop +N f')"` does, works even when the editor is in insert mode (it stays in insert mode), and takes 19 ms median over 20 runs. `--remote-send` works too but types keys. |
| `smart_splits_backend.lua` | When does smart-splits v3 ask the multiplexer to move? | Only when Neovim's cursor is already at the edge of its own windows: `move(right, at_edge=wrap)` from the right window, nothing from the left one. Resize goes to the backend only when the window fills that axis. Run with `SS=<smart-splits clone> nvim --headless -u NONE -i NONE -l smart_splits_backend.lua`. |
| `scrollback_in_nvim.sh` | Can scrollback with colours open in Neovim as a copy mode? | 50,053 captured lines (4.3 MB, 300,001 colour codes) load into a `:terminal` buffer in 776 ms, against 36 ms for the same text with colours stripped. On screen the colours and wide characters survive, `?` search and `V k y` yank work. |
| `ide_lockfile.sh` | What does an editor speaking Claude Code's IDE protocol advertise? | claudecode.nvim writes `<CLAUDE_CONFIG_DIR>/ide/<port>.lock` (mode 600) with `authToken` (32 hex), `workspaceFolders`, `pid`, `ideName: "Neovim"`, `transport: "ws"`, and refuses a websocket without the token (HTTP 400). Needs a clone of claudecode.nvim in `<worktree>/tmp/clones`. |

The clones live in the worktree's `tmp/clones` (gitignored): `gh repo clone mrjones2014/smart-splits.nvim` and `gh repo clone coder/claudecode.nvim`, shallow.
