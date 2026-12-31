#!/bin/bash
# Run inside a second Ghostty: attach to the daemon that outlived the first. usage: attach.sh ROOT
unset PH_SOCK PH_PANE
PH_DIR=$HOME/.ph-out-left HOME=$1/tmp/home PH_DEFAULT_CMD=/bin/sh PH_NOTIFY_DRY=$1/tmp/notify.txt exec "$1/target/release/ph"
