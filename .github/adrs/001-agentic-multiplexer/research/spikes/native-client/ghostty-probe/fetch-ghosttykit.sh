#!/bin/sh
# Fetch the prebuilt full libghostty (GhosttyKit) published by Lakr233/libghostty-spm
# (MIT; upstream Ghostty plus patches, including a host-managed IO backend) and
# check it against the checksum pinned in that repo's Package.swift.
set -e
cd "$(dirname "$0")"
URL=https://github.com/Lakr233/libghostty-spm/releases/download/upstream.e92100b9874c/GhosttyKit.xcframework.zip
SUM=a80aeef0fe520f19d394a0cb692ec02070e7a63987d6fc3305d7bb1ca6dc97aa
[ -d GhosttyKit.xcframework ] && exit 0
mkdir -p dl
curl -sSfL -o dl/GhosttyKit.xcframework.zip "$URL"
echo "$SUM  dl/GhosttyKit.xcframework.zip" | shasum -a 256 -c -
unzip -q dl/GhosttyKit.xcframework.zip
