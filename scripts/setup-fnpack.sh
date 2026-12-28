#!/usr/bin/env bash
# Install the same pinned fnpack for both local CI checks and signed releases.
set -euo pipefail
case "$1" in
  amd64)
    tool=amd64
    sha=f1c8579c161b4dea79cbe193343a32a52b238a77312c73ade7672880408a0269
    ;;
  arm64)
    tool=arm
    sha=443a8020576e415f753f1e9ef672ab168b00c9de8530f50d25fd8707797190ce
    ;;
  *) echo "Expected amd64 or arm64" >&2; exit 1 ;;
esac
if ! command -v convert >/dev/null && ! command -v magick >/dev/null; then
  sudo apt-get update
  sudo apt-get install -y --no-install-recommends imagemagick
fi
curl --fail --location --retry 3 --max-time 90 \
  "https://static2.fnnas.com/fnpack/fnpack-1.3.4-linux-$tool" -o "$RUNNER_TEMP/fnpack"
echo "$sha  $RUNNER_TEMP/fnpack" | sha256sum --check
chmod +x "$RUNNER_TEMP/fnpack"
