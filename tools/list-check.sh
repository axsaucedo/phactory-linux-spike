#!/bin/sh
# Fetches each plugin of plugin-list/ as a stranger would, at the commit that its entry names, and compares its files with those that somebody
# has read. A commit goes away when a repository gets a new history, and then adding the plugin fails. It needs the network, so it is no part
# of the suite: make dist begins with it, and make list-check runs it alone.
set -u
cd "$(dirname "$0")/.." || exit 1
at=$PWD/tmp/list-check bad=0
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_TERMINAL_PROMPT=0
for entry in plugin-list/*; do
    name=${entry#*/}
    case $name in *.*) continue ;; esac
    get() { sed -n "s/^$1 = //p" "$PWD/$entry"; }
    folder=$(get folder) commit=$(get commit)
    rm -rf "$at" && git init -q "$at" || exit 1
    if ! git -C "$at" fetch -q --depth 1 "$(get source)" "$commit" 2> "$at/why" || ! git -C "$at" checkout -q FETCH_HEAD; then
        echo "✕ $name: $(get source) has no commit $commit: $(tail -1 "$at/why")"; bad=1; continue
    fi
    grep -E '^[0-9a-f]{64}  ' "$entry" | sort > "$at/read"
    (cd "$at/${folder:-.}" && git ls-files | tr '\n' '\0' | xargs -0 shasum -a 256) | sort > "$at/there"
    if cmp -s "$at/read" "$at/there"; then echo "ok $name"; else echo "✕ $name: its files are others than those that were read"; bad=1; fi
done
rm -rf "$at"
exit $bad
