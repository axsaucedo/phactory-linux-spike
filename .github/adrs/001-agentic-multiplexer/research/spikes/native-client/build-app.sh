#!/bin/sh
# Build the native client and wrap it in a minimal .app, ad-hoc signed.
# The daemon binary path, socket and session index are baked into Info.plist
# so that `open RoostClient.app` finds them. A bundle id is needed for notifications.
set -e
cd "$(dirname "$0")"
HERE=$(pwd)
AMUX=${AMUX_BIN:-$HERE/daemon/bin/amux}
SOCK=${AMUX_SOCK:-$HOME/.r3-native-client.sock}
SX=${ROOST_SX:-}
swift build -c release
APP=RoostClient.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS"
cp .build/release/RoostClient "$APP/Contents/MacOS/"
cat > "$APP/Contents/Info.plist" <<PL
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.roost.native-client-r3</string>
<key>CFBundleName</key><string>RoostClient</string>
<key>CFBundleExecutable</key><string>RoostClient</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.0.3</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>AmuxBin</key><string>$AMUX</string>
<key>AmuxSock</key><string>$SOCK</string>
<key>RoostSx</key><string>$SX</string>
</dict></plist>
PL
codesign --force -s - "$APP"
du -sh "$APP" .build/release/RoostClient
