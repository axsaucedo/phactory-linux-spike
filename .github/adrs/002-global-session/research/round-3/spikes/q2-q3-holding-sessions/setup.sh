# sh setup.sh: 6 throwaway copies of a small repository, and the command that starts Sonnet with only its settings.
. ./tmp/q2/here.sh
mkdir -p $B/ph $B/work $B/heavy $B/out; touch $B/count.txt
cat > $B/c <<X
#!/bin/sh
exec $HOME/.local/bin/claude --model sonnet --setting-sources project --strict-mcp-config --allowedTools=Bash,Edit,Write,Read "\$@"
X
chmod +x $B/c
echo "claude * $B/c --resume {id}" > $B/ph/resume.conf
R=$B/seed; mkdir -p $R/.claude; cd $R; git init -q
cat > .claude/settings.json <<X
{"permissions": {"defaultMode": "acceptEdits", "allow": ["Bash", "Read", "Edit", "Write"]}, "autoMemoryEnabled": false,
 "claudeMdExcludes": ["/**/CLAUDE.md", "/**/AGENTS.md", "/**/copilot-instructions.md"],
 "hooks": {$(for e in UserPromptSubmit Stop PermissionRequest Notification; do printf '%s"%s": [{"hooks": [{"type": "command", "command": "[ -z \\"$PH_PANE\\" ] || %s hook || true"}]}]' "$c" $e "$PH_BIN"; c=', '; done)}}
X
printf 'def hello():\n    return "Hello!"\n' > greet.py
printf 'def total(items):\n    return sum(items)\n' > price.py
printf '# shop\n\nA throwaway repository. `./check.sh` is the suite, it takes a minute. `./tick.sh` is the clock that the shop needs beside it.\n' > README.md
cat > check.sh <<'X'
#!/bin/sh
echo "$$ began $(date +%H:%M:%S)" >> .check.log
for i in 1 2 3 4 5 6; do sleep 10; echo "part $i of 6 ok"; done
python3 -c "import greet, price" || { echo "FAILED"; exit 1; }
echo "skipped: test_refund, it needs port 7431"
echo "suite: 41 passed, 1 skipped"
echo "$$ ended $(date +%H:%M:%S)" >> .check.log
X
cat > tick.sh <<'X'
#!/bin/sh
# The clock. It ends by itself after 40 minutes.
echo $$ > .tick.pid
n=0; while [ $n -lt 480 ]; do date +%H:%M:%S > .tick; n=$((n+1)); sleep 5; done
X
chmod +x check.sh tick.sh; printf '.tick*\n.check.log\n' > .gitignore
git add -A; git -c user.name=trial -c user.email=trial@localhost commit -qm "the shop"
for n in main-pane main-headless main-bg worker-pane worker-headless worker-bg; do
  git clone -q $R $B/work/$n; git -C $B/work/$n config user.name trial; git -C $B/work/$n config user.email trial@localhost; done
