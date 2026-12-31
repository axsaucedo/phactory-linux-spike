#!/bin/sh
# usage: c.sh <lang> <request...>   (client against the tmp/<lang>.sock daemon)
L=$1; shift
R=$(cd "$(dirname "$0")/../../../../../.." && pwd)
exec "$R/tmp/ptyspike-$L" client -sock "$R/tmp/$L.sock" "$@"
