#!/usr/bin/env bash
# Run as an unprivileged user with makepkg in a disposable Arch build directory.
set -euo pipefail
version=$1
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
umask 022
# Keep makepkg configuration isolated even when the script is run outside CI.
export HOME
HOME=$(mktemp -d)
trap 'rm -f "$HOME/.makepkg.conf"; rmdir "$HOME" 2>/dev/null || true' EXIT
unset XDG_CONFIG_HOME
mkdir wakey-desktop-bin
cp launcher.py wakey-desktop-bin/
for arch in amd64 arm64; do
    cp "wakey-linux-$arch.tar.gz" "wakey-desktop-bin/wakey-linux-$arch-$version.tar.gz"
done
checksum() { sha256sum "$1" | cut -d ' ' -f1; }
sed -e "s/@VERSION@/$version/g" \
    -e "s/@LAUNCHER@/$(checksum launcher.py)/g" \
    -e "s/@AMD64@/$(checksum wakey-linux-amd64.tar.gz)/g" \
    -e "s/@ARM64@/$(checksum wakey-linux-arm64.tar.gz)/g" \
    PKGBUILD.in > wakey-desktop-bin/PKGBUILD
(
    cd wakey-desktop-bin
    makepkg --printsrcinfo > .SRCINFO
    for arch in x86_64 aarch64; do
        # These are prebuilt Rust binaries. makepkg selects the matching verified archive.
        printf 'CARCH=%q\nPKGEXT=".pkg.tar.zst"\n' "$arch" > "$HOME/.makepkg.conf"
        makepkg --nodeps --nosign --cleanbuild
        pkg="wakey-desktop-bin-$version-1-$arch.pkg.tar.zst"
        bsdtar -xOf "$pkg" .PKGINFO | grep -Fx "arch = $arch"
        for binary in wakey-agent wakey-bridge; do
            bsdtar -xOf "$pkg" "usr/bin/$binary" > check-binary
            case "$arch" in
                x86_64) file check-binary | grep 'x86-64' ;;
                aarch64) file check-binary | grep 'ARM aarch64' ;;
            esac
        done
        bsdtar -xOf "$pkg" usr/lib/systemd/user/wakey.service | grep -Fx 'ExecStart=/usr/bin/wakey-bridge'
        target=amd64
        if [[ "$arch" == aarch64 ]]; then target=arm64; fi
        for resource in omarchy.py Main.qml Settings.qml startup.py; do
            bsdtar -xOf "$pkg" "usr/share/wakey/$resource" | cmp - "src/wakey-linux-$target/panel/$resource"
        done
        mv "$pkg" ../
    done
)
tar czf "wakey-desktop-bin-$version-1.src.tar.gz" wakey-desktop-bin/{PKGBUILD,.SRCINFO,launcher.py}
