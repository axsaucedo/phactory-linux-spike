#!/bin/sh
list() { grep -rnI --exclude-dir=.git TODO "${1:-.}" 2>/dev/null; }
case $1 in
count) list "$2" | grep -c . ;;
live)
    while :; do
        printf '\033[H\033[2J\033[1m%s\033[0m  (ctrl+c closes)\n' "$PWD"
        list . | cut -c1-200
        sleep 2
    done ;;
esac
