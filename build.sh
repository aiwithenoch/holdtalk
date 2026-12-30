#!/bin/bash
# Builds HoldTalk.app next to this script.
set -euo pipefail
cd "$(dirname "$0")"
APP=HoldTalk.app; M=vendor/tinyasr
PACK="${PACK:-en-es-it-pt}" # the TinyASR language pack
TINYASR=c2e03f26442ab2e4b9e14c3919a85eede2f86d84 # the version HoldTalk was tested with

if [ ! -f "$M/models/$PACK.tzf.gz" ]; then
  echo "Getting TinyASR and the $PACK language pack..."
  [ ! -e "$M" ] || { echo "$M exists without that language pack. Delete vendor/ and try again." >&2; exit 1; }
  T="$M.part"; rm -rf "$T"; mkdir -p "$T"
  git -C "$T" init -q
  git -C "$T" remote add origin https://github.com/dkaraush/tinyasr
  # only the code and one pack: all the packs together are very large
  git -C "$T" sparse-checkout set --no-cone /src/ /include/ /Cargo.toml /README.md /LICENSE "/models/$PACK.tzf.gz" /models/silero_vad.onnx.gz
  git -C "$T" fetch -q --depth 1 --filter=blob:none origin "$TINYASR"
  git -C "$T" checkout -q FETCH_HEAD
  [ -f "$T/models/$PACK.tzf.gz" ] || { echo "TinyASR has no language pack called $PACK." >&2; exit 1; }
  mv "$T" "$M"
fi

CARGO=$(command -v cargo || echo "$HOME/.cargo/bin/cargo")
"$CARGO" build --release --locked
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/holdtalk "$APP/Contents/MacOS/HoldTalk"
gunzip -c "$M/models/$PACK.tzf.gz" > "$APP/Contents/Resources/speech.tzf"
gunzip -c "$M/models/silero_vad.onnx.gz" > "$APP/Contents/Resources/silero_vad.onnx"
cp "$M/LICENSE" "$APP/Contents/Resources/TinyASR-LICENSE.txt"
cp HoldTalk.icns "$APP/Contents/Resources/"
cat > "$APP/Contents/Info.plist" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>HoldTalk</string>
<key>CFBundleExecutable</key><string>HoldTalk</string>
<key>CFBundleIdentifier</key><string>local.holdtalk.app</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.5.0</string>
<key>LSMinimumSystemVersion</key><string>13.0</string>
<key>CFBundleIconFile</key><string>HoldTalk</string>
<key>NSMicrophoneUsageDescription</key><string>HoldTalk listens when you use the shortcut and turns your speech into text on this Mac.</string>
</dict></plist>
P
# A real certificate keeps the macOS permissions when the app is rebuilt.
ID=$(security find-identity -v -p codesigning | awk '/Apple Development/{print $2; exit}')
codesign --force --timestamp=none --sign "${ID:--}" "$APP"
