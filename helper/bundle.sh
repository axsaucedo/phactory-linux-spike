#!/bin/sh
# Make φactory.app around the built helper. macOS shows notifications only for a
# bundle, and takes their name from the folder's, their icon and their entry
# in System Settings from what is in it.
#   bundle.sh BINARY OUT-FOLDER [ID NAME]    ID and NAME only for trying things out
# Signed ad hoc, which works on the Mac it was made on. `ph setup
# --notify --sign` signs it again with a real identity.
set -e
here=$(cd "$(dirname "$0")" && pwd)
bin=$1; out=$2; id=${3:-dev.phiactory.notify}; name=${4:-φactory}
app="$out/$name.app"
rm -rf "$app" "$out/icon.iconset"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$out/icon.iconset"
cp "$bin" "$app/Contents/MacOS/phactory-notify"
# The icon has to be there the first time macOS sees the app: it keeps the first.
for n in 16 32 128 256 512; do
  sips -s format png -z $n $n "$here/icon.svg" --out "$out/icon.iconset/icon_${n}x$n.png" > "$out/icon.log"
  sips -s format png -z $((n * 2)) $((n * 2)) "$here/icon.svg" --out "$out/icon.iconset/icon_${n}x$n@2x.png" > "$out/icon.log"
done
iconutil -c icns -o "$app/Contents/Resources/icon.icns" "$out/icon.iconset"
rm -rf "$out/icon.iconset" "$out/icon.log"
# Signing changes the program. By this sum ph still knows which one it was.
sum=$(cat "$bin" "$here/icon.svg" "$here/bundle.sh" | shasum | cut -c1-16)
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>$id</string>
  <key>CFBundleName</key><string>$name</string>
  <key>CFBundleDisplayName</key><string>$name</string>
  <key>CFBundleExecutable</key><string>phactory-notify</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>PhBuild</key><string>$sum</string>
  <key>LSUIElement</key><true/>
  <key>NSAppleEventsUsageDescription</key><string>When you click a notification, φactory asks Ghostty to bring the window with ph to the front. It asks Ghostty for nothing else.</string>
</dict></plist>
EOF
codesign --force --timestamp=none -s - "$app" 2>&1 | grep -v 'replacing existing signature' || true
codesign --verify --strict "$app"
echo "$app"
