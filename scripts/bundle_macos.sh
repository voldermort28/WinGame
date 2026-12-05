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

# Generate a crisp Windows 11 4-pane Fluent icon (.icns) directly in Python (zero external dependencies)
if command -v python3 >/dev/null 2>&1; then
  python3 - "${APP_DIR}/Contents/Resources/AppIcon.icns" <<'PYEOF'
import struct, sys, zlib

out_icns = sys.argv[1]

def make_png(size):
    raw = bytearray()
    pad = size * 0.09
    radius = size * 0.22
    gap = size * 0.055
    inner_pad = size * 0.23
    tile = (size - 2 * inner_pad - gap) / 2.0
    tile_r = tile * 0.18

    def in_rrect(x, y, x0, y0, w, h, r):
        dx = max(x0 + r - x, 0.0, x - (x0 + w - r))
        dy = max(y0 + r - y, 0.0, y - (y0 + h - r))
        return dx * dx + dy * dy <= r * r

    tiles = [
        (inner_pad, inner_pad, (0x00, 0x78, 0xD4)),
        (inner_pad + tile + gap, inner_pad, (0x28, 0xA8, 0xEA)),
        (inner_pad, inner_pad + tile + gap, (0x18, 0x90, 0xDC)),
        (inner_pad + tile + gap, inner_pad + tile + gap, (0x50, 0xC8, 0xFF)),
    ]

    for y in range(size):
        raw.append(0)
        t = y / max(size - 1, 1)
        bg_r = int(0x16 + (0x0E - 0x16) * t)
        bg_g = int(0x22 + (0x17 - 0x22) * t)
        bg_b = int(0x38 + (0x2B - 0x38) * t)
        for x in range(size):
            px = x + 0.5
            py = y + 0.5
            if not in_rrect(px, py, pad, pad, size - 2 * pad, size - 2 * pad, radius):
                raw.extend((0, 0, 0, 0))
                continue
            r, g, b = bg_r, bg_g, bg_b
            for tx, ty, (tr, tg, tb) in tiles:
                if in_rrect(px, py, tx, ty, tile, tile, tile_r):
                    r, g, b = tr, tg, tb
                    break
            raw.extend((r, g, b, 255))

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 6)) + chunk(b"IEND", b"")

# Standard macOS PNG-backed ICNS icon types
entries = [
    (b"icp4", 16),
    (b"icp5", 32),
    (b"icp6", 64),
    (b"ic07", 128),
    (b"ic08", 256),
    (b"ic09", 512),
]

body = bytearray()
for tag, sz in entries:
    png = make_png(sz)
    body.extend(tag)
    body.extend(struct.pack(">I", 8 + len(png)))
    body.extend(png)

icns = b"icns" + struct.pack(">I", 8 + len(body)) + bytes(body)
with open(out_icns, "wb") as f:
    f.write(icns)
PYEOF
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
