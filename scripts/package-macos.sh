#!/usr/bin/env bash
# Build one self-contained SwiftUI app using the macOS SDK and Rust static library.
set -euo pipefail
cd "$(dirname "$0")/.."
case "${1:-}" in
  arm64) cpu=arm64; rust=aarch64-apple-darwin ;;
  x64)   cpu=x86_64; rust=x86_64-apple-darwin ;;
  *) echo "usage: $0 arm64|x64 [output directory]" >&2; exit 2 ;;
esac
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
out="${2:-target/packages}"
mkdir -p "$out"
stage=$(mktemp -d "${TMPDIR:-/tmp}/wakey.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
app="$stage/Wakey.app"
bundle="$app/Contents"
icons="$stage/Wakey.iconset"
mkdir -p "$bundle/MacOS" "$bundle/Resources" "$icons"
cp apps/macos/Info.plist "$bundle/"
plutil -lint "$bundle/Info.plist"
for size in 16 32 128 256 512; do
  for scale in 1 2; do
    suffix=""
    if [[ $scale = 2 ]]; then suffix="@2x"; fi
    pixels=$((size * scale))
    sips -z "$pixels" "$pixels" docs/images/launcher.png --out "$icons/icon_${size}x${size}${suffix}.png" >/dev/null
  done
done
iconutil -c icns "$icons" -o "$bundle/Resources/Wakey.icns"

cargo +1.91.1 build --locked --manifest-path apps/macos/native/Cargo.toml --target "$rust" --release
xcrun swiftc -swift-version 5 -O -parse-as-library \
  -sdk "$(xcrun --sdk macosx --show-sdk-path)" -target "$cpu-apple-macosx$MACOSX_DEPLOYMENT_TARGET" \
  -import-objc-header apps/macos/native/Wakey.h apps/macos/Sources/*.swift \
  "$CARGO_TARGET_DIR/$rust/release/libwakey_macos.a" \
  -framework AppKit -framework SwiftUI -framework ServiceManagement \
  -framework SystemConfiguration -framework CoreFoundation -framework Security -liconv \
  -o "$bundle/MacOS/Wakey"
test "$(lipo -archs "$bundle/MacOS/Wakey")" = "$cpu"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict --verbose "$app"
archive="$out/Wakey-macOS-$1.zip"
ditto -c -k --keepParent "$app" "$archive"
echo "Built $archive"
