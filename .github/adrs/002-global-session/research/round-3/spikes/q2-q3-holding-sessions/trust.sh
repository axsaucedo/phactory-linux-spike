# sh trust.sh FOLDER...: the question of trust, answered once in a pane for each throwaway folder. No model is asked.
. ./tmp/q2/here.sh
for f in "$@"; do ph new --no-focus -n t-$f -c $B/work/$f $B/c >/dev/null; done
for f in "$@"; do ph wait t-$f --text "Trust this folder" --timeout 15 >/dev/null; sleep 1; ph send t-$f --key Down; sleep 0.4; ph send t-$f --key Enter; done
for f in "$@"; do ph wait t-$f --text "accept edits on" --timeout 15; ph close t-$f; done
