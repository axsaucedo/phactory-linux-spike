#!/bin/bash
# Run inside our Ghostty: start one sigwatch in each way a daemon could be started.
# usage: ways.sh ROOT SECS
root=$1; secs=$2; sw=$root/tmp/sigwatch; log=$root/tmp/ways.log; dom=gui/$(id -u)
g=$$; while [ "$g" -gt 1 ]; do case "$(ps -o command= -p "$g")" in */MacOS/ghostty*) break;; esac; g=$(ps -o ppid= -p "$g" | tr -d ' '); done
"$sw" info "$g" $$ >> "$log"
"$sw" start plain "$log" plain "$secs" "$g"
"$sw" start disclaim "$log" disclaim "$secs" "$g"
launchctl submit -l ph-out-submit -- "$sw" run "$log" submit "$secs" "$g"
job() { # NAME MODE: a job from a file that is removed at once
  f=$root/tmp/ph-out-$1.plist
  cat > "$f" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>Label</key><string>ph-out-$1</string><key>RunAtLoad</key><true/>
<key>AbandonProcessGroup</key><true/>
<key>ProgramArguments</key><array><string>$sw</string><string>$2</string><string>$log</string><string>$1</string><string>$secs</string><string>$g</string></array></dict></plist>
P
  launchctl bootstrap "$dom" "$f"; echo "bootstrap $1: $?" >> "$log"; rm "$f"
}
job bootstrap run
job detach detach
sleep 1; launchctl bootout "$dom/ph-out-detach"; echo "bootout detach: $?" >> "$log"
sleep 120
