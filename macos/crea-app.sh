#!/bin/bash
# Crea Portolano.app (versione release) e la mette con gli altri programmi di Rustbox
# in ~/Applications/Rustbox. Uso: macos/crea-app.sh [cartella di destinazione]
set -euo pipefail
cd "$(dirname "$0")/.."
DEST="${1:-$HOME/Applications/Rustbox}"
VERSIONE=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
LAVORO=target/macos-app
APP="$LAVORO/Portolano.app"

cargo build --release -p portolano-macos

rm -rf "$LAVORO" && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/Portolano "$APP/Contents/MacOS/Portolano"

# L'icona: l'SVG di data/ disegnato da Quick Look, poi tutte le misure che chiede macOS.
qlmanage -t -s 1024 -o "$LAVORO" data/portolano.svg >/dev/null 2>&1
SET="$LAVORO/Portolano.iconset"; mkdir -p "$SET"
for n in 16 32 128 256 512; do
  sips -z $n $n "$LAVORO/portolano.svg.png" --out "$SET/icon_${n}x${n}.png" >/dev/null
  sips -z $((n * 2)) $((n * 2)) "$LAVORO/portolano.svg.png" --out "$SET/icon_${n}x${n}@2x.png" >/dev/null
done
iconutil -c icns "$SET" -o "$APP/Contents/Resources/Portolano.icns"

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Portolano</string>
  <key>CFBundleDisplayName</key><string>Portolano</string>
  <key>CFBundleIdentifier</key><string>io.github.andreae75.portolano</string>
  <key>CFBundleExecutable</key><string>Portolano</string>
  <key>CFBundleIconFile</key><string>Portolano</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSIONE</string>
  <key>CFBundleVersion</key><string>$VERSIONE</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <key>CFBundleDevelopmentRegion</key><string>it</string>
  <key>CFBundleLocalizations</key>
  <array><string>it</string><string>en</string><string>de</string><string>es</string><string>fr</string><string>pt</string></array>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>Markdown</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>LSItemContentTypes</key><array><string>net.daringfireball.markdown</string></array>
    </dict>
  </array>
  <key>UTImportedTypeDeclarations</key>
  <array>
    <dict>
      <key>UTTypeIdentifier</key><string>net.daringfireball.markdown</string>
      <key>UTTypeDescription</key><string>Markdown</string>
      <key>UTTypeConformsTo</key><array><string>public.plain-text</string></array>
      <key>UTTypeTagSpecification</key>
      <dict><key>public.filename-extension</key><array><string>md</string><string>markdown</string></array></dict>
    </dict>
  </array>
</dict>
</plist>
EOF

# Firma locale (ad hoc): basta per aprirla su questo Mac.
codesign --force --sign - "$APP"

mkdir -p "$DEST"
rm -rf "$DEST/Portolano.app"
cp -R "$APP" "$DEST/"
# Il Finder deve sapere che Portolano apre i file Markdown.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$DEST/Portolano.app"
echo "Pronta: $DEST/Portolano.app"
