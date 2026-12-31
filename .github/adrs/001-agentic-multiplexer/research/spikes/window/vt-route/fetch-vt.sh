#!/bin/sh
# Download the signed prebuilt libghostty-vt 1.1.0 and check its checksum.
set -e
cd "$(dirname "$0")"; mkdir -p vendor; cd vendor
U=https://release.files.ghostty.org/libghostty-vt/1.1.0
curl -sLO $U/ghostty-vt-1.1.0.xcframework.zip
curl -sL $U/SHA256SUMS | grep xcframework | shasum -a 256 -c -
unzip -q -o ghostty-vt-1.1.0.xcframework.zip
