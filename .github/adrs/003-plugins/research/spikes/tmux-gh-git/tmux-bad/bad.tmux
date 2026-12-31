#!/bin/sh
# Goes wrong in the way named by the option @bad.
echo "loading $(tmux show-option -gqv @bad)"
case $(tmux show-option -gqv @bad) in
fail)   echo "why it broke" >&2; exit 3 ;;
typo)   tmux bind-kye T display-message hi ;;
hang)   sleep 996 ;;
child)  sleep 995 & ;;
quiet)  sleep 994 >/dev/null 2>&1 & ;;
flood)  yes flood | head -c 200000000 ;;
esac
tmux bind-key F1 run-shell 'echo why it broke >&2; exit 3'
tmux bind-key F2 run-shell 'sleep 993'
tmux bind-key F3 run-shell 'yes flood | head -c 200000000'
tmux bind-key F4 run-shell -b 'echo why it broke >&2; exit 3'
tmux bind-key F5 display-popup -E "trap '' INT TERM HUP; while :; do printf 'stuck '; sleep 1; done"
tmux bind-key F6 display-popup -E 'echo why it broke >&2; exit 3'
tmux bind-key F7 run-shell '/no/such/program'
