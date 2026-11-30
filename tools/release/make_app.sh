#!/usr/bin/env bash
# Builds PolyTabletop.app (macOS bundle) from release binaries and zips it with `ditto` (keeps the code signature,
# no .dmg needed). Usage: make_app.sh BIN_DIR VERSION OUT_ZIP   (run on macOS, from the repo root)
set -euo pipefail
bin="$1"; ver="$2"; zip="$3"
app="$(dirname "$zip")/PolyTabletop.app"
rm -rf "$app"; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin/polytabletop-gui" "$app/Contents/MacOS/polytabletop-gui"
# the command-line tools travel with the app (Contents/MacOS/polytabletop ...), so one download is enough
cp "$bin/polytabletop" "$bin/polytabletop-rpg" "$app/Contents/MacOS/"
cp packaging/icon.icns "$app/Contents/Resources/icon.icns"
core="${ver#v}"; core="${core%%-*}"   # CFBundleVersion must be numeric dotted: 1.1.0-rc1 -> 1.1.0
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>PolyTabletop</string>
  <key>CFBundleDisplayName</key><string>PolyTabletop</string>
  <key>CFBundleIdentifier</key><string>io.github.chiuta.polytabletop</string>
  <key>CFBundleExecutable</key><string>polytabletop-gui</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${core}</string>
  <key>CFBundleVersion</key><string>${core}</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.board-games</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSHumanReadableCopyright</key><string>MIT OR Apache-2.0</string>
</dict></plist>
PLIST
# ad-hoc signature: required for arm64 binaries to launch once the bundle carries the quarantine flag (no paid
# Developer ID: the first launch needs right-click > Open, see README)
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"
plutil -lint "$app/Contents/Info.plist"
rm -f "$zip"
ditto -c -k --sequesterRsrc --keepParent "$app" "$zip"
echo "$zip"
