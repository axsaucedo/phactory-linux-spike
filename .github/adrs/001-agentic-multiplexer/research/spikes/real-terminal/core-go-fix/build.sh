#!/bin/sh
# Build the round 2 Go core with the round 3 query fix (queries.go).
# Needs the same downloads as spikes/core-go/build.sh: run that first once.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
TMP=$(cd "$HERE/../../../../../../.." && pwd)/tmp
mkdir -p "$TMP/bin"
cd "$HERE" && PKG_CONFIG_PATH="$TMP/pkgconfig" go build -o "$TMP/bin/amux" .
