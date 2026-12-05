#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

TARGET=""
VERSION="$(grep '^version' Cargo.toml | head -n 1 | cut -d '"' -f 2)"
SKIP_BUILD=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target)
      TARGET="$2"
      shift 2
      ;;
    --version)
      VERSION="$2"
      shift 2
      ;;
    --skip-build)
      SKIP_BUILD=1
      shift
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

ARCH_LABEL="arm64"
if [[ -n "$TARGET" ]]; then
  if [[ "$TARGET" == x86_64-* ]]; then
    ARCH_LABEL="x64"
  fi
  BIN_PATH="target/${TARGET}/release/wingame"
  BUILD_ARGS=(build --release --target "$TARGET")
else
  HOST_ARCH="$(uname -m)"
  if [[ "$HOST_ARCH" == "x86_64" ]]; then
    ARCH_LABEL="x64"
  fi
  BIN_PATH="target/release/wingame"
  BUILD_ARGS=(build --release)
fi

if [[ "$SKIP_BUILD" -eq 0 ]]; then
  echo "==> Building WinGame release binary (${ARCH_LABEL})..."
  cargo "${BUILD_ARGS[@]}"
fi

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Error: Binary not found at $BIN_PATH" >&2
  exit 1
fi

BUNDLE_DIR="target/bundle"
APP_DIR="${BUNDLE_DIR}/WinGame.app"
rm -rf "$APP_DIR" 2>/dev/null || true
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

cp -f "$BIN_PATH" "${APP_DIR}/Contents/MacOS/WinGame"
chmod +x "${APP_DIR}/Contents/MacOS/WinGame"

# Install authentic macOS rounded-square game-controller AppIcon (.icns)
if [[ -f "ui/assets/AppIcon.icns" ]]; then
  cp -f "ui/assets/AppIcon.icns" "${APP_DIR}/Contents/Resources/AppIcon.icns"
else
  echo "Warning: ui/assets/AppIcon.icns not found" >&2
fi

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>WinGame</string>
    <key>CFBundleExecutable</key>
    <string>WinGame</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>com.wingame.app</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>WinGame</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
EOF

# Ad-hoc codesign (required for Apple Silicon macOS binaries)
if command -v codesign >/dev/null 2>&1; then
  echo "==> Ad-hoc signing WinGame.app..."
  codesign --force --deep --sign - "$APP_DIR"
fi

# Package .zip
ZIP_PATH="${BUNDLE_DIR}/WinGame-v${VERSION}-macos-${ARCH_LABEL}.zip"
rm -f "$ZIP_PATH"
echo "==> Creating ZIP archive: ${ZIP_PATH}"
ditto -c -k --sequesterRsrc --keepParent "$APP_DIR" "$ZIP_PATH"

# Package .dmg with drag-to-Applications shortcut
DMG_STAGING="${BUNDLE_DIR}/dmg_staging"
DMG_PATH="${BUNDLE_DIR}/WinGame-v${VERSION}-macos-${ARCH_LABEL}.dmg"
rm -rf "$DMG_STAGING" "$DMG_PATH"
mkdir -p "$DMG_STAGING"
cp -R "$APP_DIR" "${DMG_STAGING}/WinGame.app"
ln -s /Applications "${DMG_STAGING}/Applications"

if command -v hdiutil >/dev/null 2>&1; then
  echo "==> Creating DMG installer: ${DMG_PATH}"
  hdiutil create \
    -volname "WinGame ${VERSION}" \
    -srcfolder "$DMG_STAGING" \
    -ov -format UDZO \
    "$DMG_PATH" >/dev/null || echo "Warning: hdiutil failed (continuing with .app and .zip)"
fi
rm -rf "$DMG_STAGING"

echo "==> Done! Artifacts in ${BUNDLE_DIR}:"
ls -lh "$BUNDLE_DIR"
