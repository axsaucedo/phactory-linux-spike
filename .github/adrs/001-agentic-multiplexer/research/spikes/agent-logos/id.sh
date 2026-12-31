#!/bin/sh
# The id ph gives a shader: the CRC-32 of its text.
exec python3 -c 'import sys,zlib; print("%08x" % zlib.crc32(open(sys.argv[1],"rb").read()))' "$1"
