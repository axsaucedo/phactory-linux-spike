#!/bin/bash
# Run inside our Ghostty: a ph started as today (~/.ph-out-plain) and one by a launchd job it then leaves (~/.ph-out-left).
# usage: ph-ways.sh ROOT
root=$1; ph=$root/target/release/ph; real=$HOME
unset PH_SOCK PH_PANE; mkdir -p "$root/tmp/home"
export HOME=$root/tmp/home PH_DEFAULT_CMD=/bin/sh PH_NOTIFY_DRY=$root/tmp/notify.txt
d=$real/.ph-out-left; mkdir -p "$d"; f=$root/tmp/ph-out-left.plist
cat > "$f" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>Label</key><string>ph-out-left</string><key>RunAtLoad</key><true/>
<key>AbandonProcessGroup</key><true/>
<key>EnvironmentVariables</key><dict><key>HOME</key><string>$HOME</string><key>PATH</key><string>$PATH</string><key>PH_DIR</key><string>$d</string><key>PH_DEFAULT_CMD</key><string>/bin/sh</string><key>PH_NOTIFY_DRY</key><string>$PH_NOTIFY_DRY</string></dict>
<key>StandardErrorPath</key><string>$d/daemon.log</string>
<key>ProgramArguments</key><array><string>$root/tmp/sigwatch</string><string>leave</string><string>$ph</string><string>daemon</string><string>$d/ph.sock</string><string>$d/layout.json</string><string>$d/log.jsonl</string><string>restore</string></array></dict></plist>
P
launchctl bootstrap "gui/$(id -u)" "$f"; rm "$f"
for _ in $(seq 1 50); do [ -S "$d/ph.sock" ] && break; sleep 0.1; done
launchctl bootout "gui/$(id -u)/ph-out-left"; echo "bootout: $?" > "$root/tmp/ph-ways.log"
PH_DIR=$real/.ph-out-plain exec "$ph"
