# The global session tidies: only commands that ph has today, all called from its own pane.
. "$(dirname "$0")/env.sh"
SHELF=background
ls_() { g ls --json; }
tab() { ls_ | jq -r --arg p "$1" '.[]|select(.pane==$p)|.tab'; }
shelf() { # put a pane on the shelf, a tab that is made when it is first needed
  T=$(ls_ | jq -r --arg s $SHELF '[.[]|select(.tab_name==$s)|.tab][0]//empty')
  if [ -z "$T" ]; then
    if [ "$(ls_ | jq --argjson t "$(tab "$1")" '[.[]|select(.tab==$t)]|length')" = 1 ]; then T=$(tab "$1"); else T=$(g move-pane "$1"); fi
    g rename-tab "$T" $SHELF; return
  fi
  [ "$(tab "$1")" = "$T" ] && return
  g move-pane "$1" "$T" > /dev/null
  T=$(tab "$1"); g layout "$T" tiled > /dev/null   # the number can have changed, and without the grid the 5th does not fit
}
# Wanted: a tab for the main session of each project, called after it. All else on the shelf.
for p in $(ls_ | jq -r '.[]|select(.lead|not)|select(.pane|endswith("-main")|not)|.pane'); do shelf "$p"; done
for p in $(ls_ | jq -r '.[]|select(.pane|endswith("-main"))|.pane'); do g rename-tab "$(tab "$p")" "${p%-main}"; done
# The shelf last. move-tab wants the number, and there is no word for the last place.
T=$(ls_ | jq -r --arg s $SHELF '[.[]|select(.tab_name==$s)|.tab][0]'); N=$(ls_ | jq '[.[].tab]|max'); [ "$T" = "$N" ] || g move-tab "$T" "$N"
