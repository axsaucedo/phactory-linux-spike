#!/bin/sh
# Launch our own Ghostty instance with only our config, running one explicit command (never a login shell).
# usage: launch.sh <config> <command...>   prints: <pid>
# The owner's config is never read (--config-default-files=false).
here=$(cd "$(dirname "$0")" && pwd)
cfg=$1; shift
sed "s|@HERE@|$here|g" "$cfg" > "$here/../../../../../../tmp/run.config"
/Applications/Ghostty.app/Contents/MacOS/ghostty --config-default-files=false \
  --config-file="$here/../../../../../../tmp/run.config" -e "$@" >"$here/../../../../../../tmp/ghostty-run.log" 2>&1 &
echo $!
