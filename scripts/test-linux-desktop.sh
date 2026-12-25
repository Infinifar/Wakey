#!/usr/bin/env bash
# Exercise the AppImage runtime without FUSE and install the DEB on an ephemeral CI VM.
set -euo pipefail
arch=$1
version=$2
out=$(realpath "$3")
deb="$out/wakey_$version-1_$arch.deb"
image="$out/Wakey-$version-$(uname -m).AppImage"
test "$(dpkg-deb -f "$deb" Architecture)" = "$arch"
test "$(dpkg-deb -f "$deb" Version)" = "$version-1"
test -x "$image"
work=$(mktemp -d)
export QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software
check_panel() {
    local home=$1
    shift
    mkdir -m 700 "$home"
    HOME="$home" timeout 90 "$@" --ui-smoke
    local token="$home/.config/wakey/bridge.token"
    test "$(stat -c '%a' "$token")" = 600
    grep -Eq '^[[:xdigit:]]{64}$' "$token"
    local before
    before=$(sha256sum "$token")
    HOME="$home" timeout 90 "$@" --ui-smoke
    test "$before" = "$(sha256sum "$token")"
    test ! -e "$home/.config/wakey/devices.json"
}
(
    cd "$work"
    "$image" --appimage-extract > /dev/null
    test "$(find squashfs-root/usr/share/wakey/res -name strings.xml | wc -l)" -eq 13
    check_panel "$work/portable" "$image" --appimage-extract-and-run
)
sudo apt-get install -y --no-install-recommends "$deb"
check_panel "$work/managed" /usr/bin/wakey-panel
grep -Fx 'ExecStart=/usr/bin/wakey-bridge' /usr/lib/systemd/user/wakey.service
python3 scripts/smoke.py /usr/bin/wakey-bridge
python3 scripts/control_smoke.py /usr/bin/wakey-bridge /usr/bin/wakey-agent
sudo dpkg -r wakey
test -s "$work/managed/.config/wakey/bridge.token"
