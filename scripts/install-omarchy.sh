#!/usr/bin/env bash
# Use the Omarchy AUR helper when available, with GitHub packages as a fallback.
set -euo pipefail

message() {
    case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in
        zh*) printf '%s\n' "$1" ;;
        *)   printf '%s\n' "$2" ;;
    esac
}

fail() {
    message "$@" >&2
    exit 1
}

fetch() {
    curl -q --proto '=https' --proto-redir '=https' --connect-timeout 15 --retry 2 -fsS "$@"
}

main() {
    local repo=https://github.com/Infinifar/Wakey
    local arch release version base file expected installed comparison
    local name=wakey-desktop-bin mode=${1:-install}
    if (( $# > 1 )) || [[ $mode != install && $mode != --check ]]; then
        fail '用法：bash install-omarchy.sh [--check]' 'Usage: bash install-omarchy.sh [--check]'
    fi
    arch=$(uname -m)
    case "$arch" in
        x86_64|aarch64) ;;
        *) fail "暂不支持 $arch" "Unsupported architecture $arch" ;;
    esac
    if [[ $mode == install ]]; then
        command -v pacman >/dev/null || fail '需要 Omarchy 或 Arch Linux。' 'Omarchy or Arch Linux is required.'
        (( EUID != 0 )) || fail '请用普通用户运行，安装时才需要 sudo。' 'Run as your desktop user. Only pacman needs sudo.'
        if [[ -e "$HOME/.local/bin/wakey-panel" || -e "$HOME/.config/systemd/user/wakey.service" ]]; then
            message '检测到旧的用户级安装，可能会覆盖系统版。请先查看迁移说明。' \
                'An older user installation may override this package. Review the migration instructions first.'
            echo "$repo/blob/main/docs/linux.md#migrate"
        fi
        # Never install the unrelated "wakey" package. Let yay handle review and confirmation.
        if command -v yay >/dev/null && command -v jq >/dev/null &&
           fetch --max-time 10 --retry 0 "https://aur.archlinux.org/rpc/v5/info?arg%5B%5D=$name" 2>/dev/null |
               jq -e --arg name "$name" --arg repo "$repo" \
               'any(.results[]; .Name == $name and .PackageBase == $name and .URL == $repo)' >/dev/null 2>&1; then
            message "使用 AUR 软件包 $name" "Using AUR package $name"
            exec yay -S --needed --aur "$name" </dev/tty
        fi
        message '使用 GitHub 上同一配方生成的 Arch 包。' 'Using the Arch package built from the same recipe on GitHub.'
    fi

    # Resolve once so the checksum list and the package always use the same tag.
    release=$(fetch -o /dev/null -w '%{redirect_url}' "$repo/releases/latest")
    version=${release#"$repo/releases/tag/v"}
    [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] ||
        fail '无法确定最新稳定版本。' 'Could not determine the latest stable release.'
    base="$repo/releases/download/v$version"
    file="$name-$version-1-$arch.pkg.tar.zst"
    echo "Wakey $version · $arch"
    if [[ $mode == install ]] && installed=$(pacman -Q --color never "$name" 2>/dev/null); then
        comparison=$(vercmp "${installed#* }" "$version-1")
        if (( comparison >= 0 )); then
            message '已安装相同或更高版本。在启动器搜索 Wakey 即可。' \
                'This version or newer is installed. Open Wakey from the launcher.'
            return
        fi
    fi

    expected=$(fetch -L "$base/Wakey-Linux-$version-SHA256SUMS" | awk -v file="$file" '$2 == file {print $1}')
    [[ $expected =~ ^[0-9a-f]{64}$ ]] || fail "未找到 $file 的唯一校验值。" "Missing or ambiguous checksum for $file."
    package=$(mktemp --suffix=.pkg.tar.zst)
    trap 'unlink "$package"' EXIT
    fetch -L "$base/$file" -o "$package"
    printf '%s  %s\n' "$expected" "$package" | sha256sum --check --status ||
        fail 'SHA-256 校验失败，已停止安装。' 'SHA-256 mismatch. Installation stopped.'
    message "$file 校验通过。" "$file passed SHA-256 verification."
    if [[ $mode == --check ]]; then return; fi

    [[ $(pacman -Qp --color never "$package") == "$name $version-1" ]] ||
        fail '包名或版本不匹配。' 'Unexpected package name or version.'
    # When piped to bash, pacman must still read confirmation from the terminal.
    sudo pacman -U --needed "$package" </dev/tty
    message '在启动器搜索 Wakey，或运行 wakey-panel。' 'Search for Wakey in the launcher or run wakey-panel.'
}

main "$@"
