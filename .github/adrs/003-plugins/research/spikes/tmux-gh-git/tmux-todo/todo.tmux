#!/bin/sh
# The plugin manager runs this once, with tmux on the PATH.
dir=$(cd "$(dirname "$0")" && pwd)
tmux bind-key "$(tmux show-option -gqv @todo-key | grep . || echo T)" \
    display-popup -E -w 80% -h 15 -d '#{pane_current_path}' "sh '$dir/todo.sh' live"
tmux set-hook -g pane-focus-in 'refresh-client -S'
case $(tmux show-option -gqv status-right) in
*todo.sh*) ;;
*) tmux set-option -ag status-right " #(sh '$dir/todo.sh' count '#{pane_current_path}') todo" ;;
esac
