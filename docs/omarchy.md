# Wakey · Omarchy 4.6

## 首选 AUR 安装

Omarchy 4.6 自带 [yay](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-pkg-aur-install)。[AUR 查询结果](https://aur.archlinux.org/packages?K=wakey-desktop-bin&SeB=n)中出现 **wakey-desktop-bin** 且上游地址为 `https://github.com/Infinifar/Wakey` 后，使用以下命令，或从 Omarchy 的 AUR 安装菜单搜索这个完整包名。名为 `wakey` 的包属于另一个项目。

```sh
yay -S --needed wakey-desktop-bin
```

这个 `-bin` 包直接使用预编译好的 Rust 程序。即便看到 makepkg 输出，也只是在校验文件和组装软件包。它包含 Qt 6 面板、Omarchy 主题和字体适配、Hyprland 锁屏支持、控制代理与 systemd 用户服务。安装完成后在启动器搜索 **Wakey**，或运行 `wakey-panel`。

## AUR 尚未收录时

使用下方命令安装或升级。脚本会优先通过 yay 安装上游地址匹配的 AUR 包。找不到该包或缺少 yay、jq 时，脚本从 GitHub 下载同一配方生成的 Arch 包，检查 SHA-256 后调用 `sudo pacman -U`。按提示确认即可。

```sh
curl -fsSL https://raw.githubusercontent.com/Infinifar/Wakey/main/scripts/install-omarchy.sh | bash
```

[查看安装脚本](https://github.com/Infinifar/Wakey/blob/main/scripts/install-omarchy.sh) · [手动安装](https://github.com/Infinifar/Wakey/blob/main/docs/linux.md#arch) · [便携 AppImage](https://github.com/Infinifar/Wakey/blob/main/docs/linux.md#appimage)

- 升级保留 `~/.config/wakey/` 中的设备和令牌。用过 `install.py` 的用户请先看[旧版迁移说明](https://github.com/Infinifar/Wakey/blob/main/docs/linux.md#migrate)。
- 首次启动会生成权限为 0600 的桥接令牌。远程控制和登录自启需自行开启。
- 如只想校验 GitHub 预编译包，可把命令末尾的 `| bash` 改为 `| bash -s -- --check`。校验后会清理临时包。

Wakey 是独立的 Wayland 桌面窗口，面板只连接本机的 `127.0.0.1:8787`。使用系统包时，关闭面板不会停止由 systemd 管理的桥接。

## 使用

1. 在 Omarchy 启动器搜索 **Wakey**，或执行 `wakey-panel`。点击「添加设备」或使用 `Ctrl+N` 添加设备。填入设备 ID、有线网卡 MAC、IPv4 广播地址和 UDP 端口。保存后点确认，启动或重启本机的 `wakey.service`。
2. 在左栏选择电脑，也可以用「所选设备」卡片上的双向箭头切换。核对网络信息后，点击左上方的花形按钮发送唤醒包。「桥接状态」只表示本地桥接是否可达，发包成功也无法确认目标电脑已经开机。`Ctrl+R` 重新加载主题和设备，文件夹按钮打开配置目录。手动修改 `devices.json` 后执行 `systemctl --user restart wakey.service` 使桥接同步。
3. 远程锁屏、关机等功能需要在目标电脑运行 `wakey-agent`。新版面板点击右上角的设置图标，在 Wakey Agent 卡片中设置权限并启动。桥接端添加设备时勾选远程控制、填入固定的电脑内网地址和端口。请先阅读控制指南，在 `--dry-run` 模式下完成验证。每次操作弹窗都需要输入该电脑的控制密钥。
4. 进入「设置」可以选择登录时打开面板及启动本机控制、唤醒桥接。若只需后台运行桥接，执行 `systemctl --user enable --now wakey.service`。若还需要手机接入，请根据部署指南单独配置 HTTPS 反向代理。

## 主题和 Hyprland

按 [Omarchy 4.6.1 的主题切换实现](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-theme-set)，读取 `~/.local/state/omarchy/current/theme/colors.toml` 与 `current/theme.name`，兼容 XDG 和旧的 `~/.config/omarchy/current`。监听主题目录原子替换，缺失时回退到 Tokyo Night。只读取验证过的色值，不执行主题脚本。网络地址使用 `fc-match monospace` 选出的等宽字体，跟随 [Omarchy 字体设置](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-font-current)。界面复用 Android 的 13 套文字资源。启用 Omarchy 的 Hyprland 会话后，目标代理优先走 [Omarchy 锁屏 IPC](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-system-lock)，其他 systemd 桌面使用 logind。

可选的聚焦或启动命令为 `omarchy-launch-or-focus 'io.github.infinifar.Wakey' -- wakey-panel`。无需替换 Omarchy Shell、编辑主题钩子或修改原有快捷键。

## 故障排查

- 启动器找不到应用时，执行 `pacman -Q wakey-desktop-bin` 检查安装状态，再尝试 `/usr/bin/wakey-panel`。
- 桥接未就绪时，检查 `systemctl --user status wakey.service` 和 `journalctl --user -u wakey.service`。用户服务需要非空有效的设备列表。
- 面板测试命令为 `python3 scripts/panel_smoke.py`，在仓库根目录执行。测试使用 Qt 无窗口后端与临时目录，不发出真实电源操作。

## 可选的用户级安装

若需要将程序放入 `~/.local/`，从 [Releases](https://github.com/Infinifar/Wakey/releases/latest) 下载并解压 `wakey-linux-amd64.tar.gz` 或 `wakey-linux-arm64.tar.gz`。进入解压目录后运行以下命令。

```sh
sudo pacman -S --needed pyside6 qt6-declarative
python3 install.py
~/.local/bin/wakey-panel
```

只有从源码安装时才需要在仓库根目录执行 `cargo build --locked --release --workspace` 和 `python3 apps/linux/install.py`。用户安装器更新程序、桌面菜单和 systemd 用户单元，保留已有设备和桥接令牌。
