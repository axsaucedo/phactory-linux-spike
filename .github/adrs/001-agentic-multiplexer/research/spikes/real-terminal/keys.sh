#!/bin/sh
# keys.sh <pid>: post the key battery to one process, '#' between keys.
KP=${RT_TMP:?}/sw/kp
set -- $1 ret shift+ret ctrl+ret opt+ret tab shift+tab bs opt+bs ctrl+a ctrl+shift+a opt+b opt+f ctrl+opt+b esc up shift+up ctrl+left opt+left cmd+left cmd+right f1 f3 shift+f3 f12 ctrl+i ctrl+m ctrl+shift+ret space shift+space ctrl+space
pid=$1; shift
for k in "$@"; do $KP post $pid $k sleep:60 text:# sleep:60; done
