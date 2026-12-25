# Linux 安装指南

从 [GitHub Releases](https://github.com/Infinifar/Wakey/releases/latest) 下载和硬件匹配的文件。运行 `uname -m` 确认架构。同一台电脑只需选择一种安装方式。

| 系统 | Intel / AMD（x86_64） | ARM64（aarch64） |
| --- | --- | --- |
| 便携桌面 | `Wakey-0.5.0-x86_64.AppImage` | `Wakey-0.5.0-aarch64.AppImage` |
| Ubuntu / Debian | `wakey_0.5.0-1_amd64.deb` | `wakey_0.5.0-1_arm64.deb` |
| Arch / Omarchy | `wakey-desktop-bin-0.5.0-1-x86_64.pkg.tar.zst` | `wakey-desktop-bin-0.5.0-1-aarch64.pkg.tar.zst` |
| 服务器或用户级安装 | `wakey-linux-amd64.tar.gz` | `wakey-linux-arm64.tar.gz` |

AppImage 和 DEB 内含 Python 3.12 与 Qt 6，仍需系统提供图形驱动和基础桌面库。Qt 发行文件要求 x86_64 使用 glibc 2.28 或更新版本，ARM64 使用 glibc 2.39 或更新版本。两种架构的打包和无窗口启动测试均使用 Ubuntu 24.04。无图形环境的主机可直接使用原有压缩包里的 Rust 服务。

下载同一版本的 `Wakey-Linux-0.5.0-SHA256SUMS`，进入下载目录后执行 `sha256sum --ignore-missing -c Wakey-Linux-0.5.0-SHA256SUMS`。确认所选文件显示 OK。

## AppImage

```sh
chmod +x "Wakey-0.5.0-$(uname -m).AppImage"
"./Wakey-0.5.0-$(uname -m).AppImage"
```

若系统不允许使用 FUSE，在启动命令末尾添加 `--appimage-extract-and-run`。添加设备后按面板提示启动桥接。便携版只管理自己启动的桥接，关闭窗口后该子进程也会退出。需要常驻桥接时可选 DEB 或 Arch 包。可在命令行传入 `--bridge` 或 `--agent --dry-run` 运行内置的命令行程序，配置文件路径见[部署指南](deployment.md#desktop)。

## DEB 和 Arch

在下载目录中选择适合系统的命令。使用普通用户打开面板，首次打开时会生成私有桥接令牌。安装过程不启动桥接或本机控制服务。

```sh
# Ubuntu 或 Debian
sudo apt install "./wakey_0.5.0-1_$(dpkg --print-architecture).deb"

# Arch Linux、Omarchy 或有相应依赖的 Arch Linux ARM
sudo pacman -U "./wakey-desktop-bin-0.5.0-1-$(uname -m).pkg.tar.zst"
```

从应用菜单打开 Wakey，或运行 `wakey-panel`。服务由当前用户的 systemd 管理。添加设备后按提示启动，想要登录自启时执行 `systemctl --user enable --now wakey.service`。退出面板不停止已有服务。远程控制代理仍需按[配对指南](control.md)配置。

升级保留 `~/.config/wakey/`。从旧版用户级安装迁移时，先退出旧面板并运行 `systemctl --user stop wakey.service`。请备份旧的 `~/.config/systemd/user/wakey.service`、`~/.local/bin/wakey-*` 和旧菜单项，将它们移出搜索路径后执行 `systemctl --user daemon-reload`，避免覆盖系统安装。卸载前可先执行 `systemctl --user disable --now wakey.service`，然后使用 `sudo apt remove wakey` 或 `sudo pacman -R wakey-desktop-bin`。用户的设备和令牌仍保留。

## 从 AUR 构建文件安装

包名是 `wakey-desktop-bin`。AUR 上另一个名为 `wakey` 的项目与本仓库无关。即使没有 AUR 账号，也能从 GitHub 下载 `wakey-desktop-bin-0.5.0-1.src.tar.gz`。安装 `base-devel` 后用普通用户执行以下命令，先检查 PKGBUILD，再运行 makepkg。

```sh
tar xzf wakey-desktop-bin-0.5.0-1.src.tar.gz
cd wakey-desktop-bin
less PKGBUILD
makepkg -si
```

一个 PKGBUILD 覆盖两种架构，分别校验各自的官方压缩包。安装依赖由系统管理，使用 Python 3.11+、PySide6、Qt Quick、fontconfig 和 systemd。

## 维护者发布流程

[Linux desktop packages](../.github/workflows/linux-desktop.yml) 在正式 Release 发布时运行，也可从 main 手动指定已发布的版本。默认手动运行只构建，勾选 publish 才上传。若 Release 由 GitHub Actions 默认令牌创建，需从 main 调用 workflow_dispatch，或将发布脚本提交到对应的 `release/linux-vX.Y.Z` 分支。工作流会比对已有压缩包的 SHA-256。若尚无压缩包则从对应标签构建。已有同名附件的内容不一致时会停止，避免替换已发布的程序。

若要同步至 [AUR](https://wiki.archlinux.org/title/AUR_submission_guidelines)，先在 AUR 账号注册专用 SSH 公钥，在 GitHub 仓库的 Actions Secrets 中添加 `AUR_SSH_PRIVATE_KEY` 和 `AUR_KNOWN_HOSTS`。后者为核对过官方指纹的 `aur.archlinux.org` 主机公钥记录。未配置时只发布 GitHub 附件。AUR 的 SSH 身份与 Android、飞牛应用签名相互独立。

给已经发布到 GitHub 的版本补同步时，打开 [Linux desktop packages 工作流](https://github.com/Infinifar/Wakey/actions/workflows/linux-desktop.yml)，选择 **Run workflow**，分支选 `main`，输入 `v0.5.0` 并勾选 `aur_only`。这一路径直接校验并提交已发布的构建文件，无需重新打包。
