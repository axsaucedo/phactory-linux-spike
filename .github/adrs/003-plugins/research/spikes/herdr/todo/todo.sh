#!/bin/sh
# herdr starts this in the plugin's folder, so the folder in front comes from the context.
herdr=${HERDR_BIN_PATH:-herdr}
dir=$(printf %s "$HERDR_PLUGIN_CONTEXT_JSON" | jq -r '.focused_pane_cwd // .workspace_cwd // empty')
list() { grep -rnI --exclude-dir=.git TODO "${dir:-.}" 2>/dev/null | sed "s|^$dir/||"; }

case $1 in
count) echo "$(list | grep -c .) TODO lines in $dir" ;;
show) "$herdr" plugin pane open --plugin "$HERDR_PLUGIN_ID" --entrypoint list ;;
live)
    trap 'exit 0' INT
    while :; do
        printf '\033[H\033[2J\033[1m%s\033[0m  (ctrl+c closes)\n' "$dir"
        list
        sleep 2
    done ;;
report)
    [ -n "$HERDR_WORKSPACE_ID" ] &&
    "$herdr" workspace report-metadata "$HERDR_WORKSPACE_ID" --source "$HERDR_PLUGIN_ID" --token "todo=$(list | grep -c .) todo" ;;
esac
