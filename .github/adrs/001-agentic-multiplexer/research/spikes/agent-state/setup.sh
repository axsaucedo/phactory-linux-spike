#!/bin/sh
# Create throwaway projects under ./tmp with hooks that call rec.py for every event.
# Usage: setup.sh <worktree-root>
set -e
ROOT="$1"; HERE="$(cd "$(dirname "$0")" && pwd)"
CP="$ROOT/tmp/proj-claude"; XP="$ROOT/tmp/proj-codex"
mkdir -p "$CP/.claude" "$XP/.codex"
python3 - "$HERE/rec.py" "$CP/.claude/settings.json" "$XP/.codex/hooks.json" <<'PY'
import json, sys
rec, cfile, xfile = sys.argv[1:]
claude_events = ["SessionStart","UserPromptSubmit","PreToolUse","PermissionRequest","PermissionDenied","PostToolUse",
  "PostToolUseFailure","PostToolBatch","Notification","SubagentStart","SubagentStop","TaskCreated","TaskCompleted",
  "Stop","StopFailure","Interrupt","PreCompact","PostCompact","Elicitation","SessionEnd","TeammateIdle"]
codex_events = ["SessionStart","UserPromptSubmit","PreToolUse","PermissionRequest","PostToolUse","PreCompact",
  "PostCompact","Stop","SubagentStop","Interrupt","SessionEnd"]
def cfg(events, h):
    return {"hooks": {e: [{"hooks": [{"type": "command", "command": f"python3 {rec} {h}", "timeout": 5}]}] for e in events}}
json.dump({**cfg(claude_events, "claude"), "permissions": {"defaultMode": "default", "allow": ["Bash(sleep *)", "Bash(ls *)", "Bash(ls)", "Bash(echo *)", "Bash(claude *)"]}}, open(cfile, "w"), indent=1)
json.dump(cfg(codex_events, "codex"), open(xfile, "w"), indent=1)
PY
echo "spike scratch project" > "$CP/README.md"; echo "spike scratch project" > "$XP/README.md"
