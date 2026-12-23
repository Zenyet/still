#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="Still"
BUNDLE_DIR="$ROOT_DIR/dist/${APP_NAME}.app"
ICONSET_DIR="$ROOT_DIR/dist/${APP_NAME}.iconset"

echo "Building release binary..."
cd "$ROOT_DIR"
cargo build --release

echo "Generating macOS .icns from assets/app_icon.png..."
rm -rf "$BUNDLE_DIR" "$ICONSET_DIR"
mkdir -p "$ICONSET_DIR"
mkdir -p "$BUNDLE_DIR/Contents/MacOS"
mkdir -p "$BUNDLE_DIR/Contents/Resources/assets"

SRC_ICON="$ROOT_DIR/assets/app_icon.png"
for sz in 16 32 64 128 256 512; do
  sips -z "$sz" "$sz" "$SRC_ICON" --out "$ICONSET_DIR/icon_${sz}x${sz}.png" >/dev/null
  sz2=$((sz * 2))
  if [ "$sz2" -le 1024 ]; then
    sips -z "$sz2" "$sz2" "$SRC_ICON" --out "$ICONSET_DIR/icon_${sz}x${sz}@2x.png" >/dev/null
  fi
done
iconutil -c icns "$ICONSET_DIR" -o "$BUNDLE_DIR/Contents/Resources/${APP_NAME}.icns"
rm -rf "$ICONSET_DIR"

echo "Assembling ${APP_NAME}.app..."
cp "$ROOT_DIR/target/release/still" "$BUNDLE_DIR/Contents/MacOS/still"
cp "$ROOT_DIR/assets/"*.png "$BUNDLE_DIR/Contents/Resources/assets/"

cat > "$BUNDLE_DIR/Contents/Info.plist" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>zh_CN</string>
    <key>CFBundleDisplayName</key>
    <string>Still</string>
    <key>CFBundleExecutable</key>
    <string>still</string>
    <key>CFBundleIconFile</key>
    <string>Still</string>
    <key>CFBundleIdentifier</key>
    <string>com.personal.still</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Still</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.0.2</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>LSUIElement</key>
    <true/>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

codesign --force --deep --sign - "$BUNDLE_DIR" >/dev/null 2>&1 || true

echo "Packaged: $BUNDLE_DIR"
ls -lh "$BUNDLE_DIR/Contents/MacOS/still"
du -sh "$BUNDLE_DIR"
