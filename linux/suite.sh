# The workflows of 1 part, on a Linux that is set up as the tests expect: lockf, a sh that is bash as on a Mac, and the fzf that ph was built with.
mkdir -p out tmp; tar xzf built.tgz
sudo tee /usr/local/bin/lockf > /dev/null <<'LOCKF'
#!/bin/sh
# lockf -k [-s] [-t SECONDS] FILE COMMAND, by flock: 75 if another one has it.
wait=
while :; do case $1 in -k | -s) shift ;; -t) wait="-w $2"; shift 2 ;; *) break ;; esac; done
[ "$wait" = "-w 0" ] && wait=-n
exec flock -E 75 $wait "$@"
LOCKF
sudo chmod +x /usr/local/bin/lockf
sudo apt-get install -y -qq zsh tmux jq uuid-runtime libarchive-zip-perl > out/apt.log 2>&1; sudo ln -sf bash /bin/sh
curl -fsSLo fzf.tgz https://github.com/junegunn/fzf/releases/download/v0.57.0/fzf-0.57.0-linux_amd64.tar.gz
echo "a3c087a5f40e8bb4d9bfb26faffa094643df111a469646bef53154a54af9ff92  fzf.tgz" | sha256sum -c - && sudo tar xzf fzf.tgz -C /usr/local/bin fzf
what=alone; [ "$PART" = alone ] && AT_ONCE=1 || what=$((PART + 1))/$PARTS
names() { python3 -B tools/parts.py "$1" | tr , '\n' | grep -vE '^at[0-9]'; }
only=$(names $what | paste -sd, -)
all=$(ls tests/workflows/*.wf | wc -l); echo "not played: $((all - $( (names 1/1; names alone) 2> out/parts.log | wc -l))) of $all"
from=$(date +%s); make test-quick -o build-quick -o tools PH=target/release/ph JOBS="$AT_ONCE" ONLY="$only" > out/suite.log 2>&1; echo "suite: exit $?, $(($(date +%s)-from)) s"
grep -cE '^PASS' out/suite.log; grep -cE '^FAIL' out/suite.log; cp tmp/test-quick.json out/
# ph's own log of each that failed.
for d in tmp/runner/*/; do [ -s "$d/ph.log" ] && { echo "##### $d"; tail -n 40 "$d/ph.log"; }; done > out/ph-logs.txt 2>&1
sudo dmesg | grep -iE 'segfault|trap|oom' | tail -20 > out/dmesg.txt; exit 0
