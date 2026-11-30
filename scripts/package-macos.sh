#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

TARGET=""
SKIP_BUILD=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target)
      TARGET="$2"
      shift 2
      ;;
    --skip-build)
      SKIP_BUILD=1
      shift
      ;;
    *)
      echo "Unknown argument: $1" >&2
      exit 1
      ;;
  esac
done

VERSION="$(awk -F'"' '/^version =/{print $2; exit}' crates/picoview-app/Cargo.toml)"
if [[ -z "$VERSION" ]]; then
  echo "Failed to read version from crates/picoview-app/Cargo.toml" >&2
  exit 1
fi

if [[ -n "$TARGET" ]]; then
  BIN_PATH="target/${TARGET}/release/picoview"
  ARCH_LABEL="${TARGET%%-*}"
else
  BIN_PATH="target/release/picoview"
  ARCH_LABEL="$(uname -m)"
fi

if [[ "$SKIP_BUILD" -eq 0 ]]; then
  if [[ -n "$TARGET" ]]; then
    cargo build --release --target "$TARGET" -p picoview-app
  else
    cargo build --release -p picoview-app
  fi
fi

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Binary not found at $BIN_PATH" >&2
  exit 1
fi

BUNDLE_DIR="target/release/bundle"
APP_DIR="${BUNDLE_DIR}/PicoView.app"
DMG_STAGING="${BUNDLE_DIR}/dmg_staging"
DMG_PATH="${BUNDLE_DIR}/PicoView_${VERSION}_${ARCH_LABEL}.dmg"

rm -rf "$APP_DIR" "$DMG_STAGING" "$DMG_PATH"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources" "$DMG_STAGING"

cp "$BIN_PATH" "${APP_DIR}/Contents/MacOS/picoview"
chmod +x "${APP_DIR}/Contents/MacOS/picoview"
cp "assets/icons/icon.icns" "${APP_DIR}/Contents/Resources/icon.icns"
sed "s/__VERSION__/${VERSION}/g" "assets/macos/Info.plist.in" > "${APP_DIR}/Contents/Info.plist"
plutil -lint "${APP_DIR}/Contents/Info.plist"

codesign --force --deep --sign - "$APP_DIR"

cp -R "$APP_DIR" "${DMG_STAGING}/PicoView.app"
ln -s /Applications "${DMG_STAGING}/Applications"

hdiutil create \
  -volname "PicoView" \
  -srcfolder "$DMG_STAGING" \
  -ov \
  -format UDZO \
  "$DMG_PATH"

rm -rf "$DMG_STAGING"
echo "Packaged macOS app: $APP_DIR"
echo "Packaged macOS dmg: $DMG_PATH"
