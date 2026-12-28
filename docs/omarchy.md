# Wakey · Omarchy 4.6

## 安装

以普通用户执行，按提示确认安装。启动器搜索 **Wakey**，或运行 `wakey-panel`。

```sh
curl -fsSL https://raw.githubusercontent.com/Infinifar/Wakey/main/scripts/install-omarchy.sh | bash
```

脚本优先用 yay 安装上游为 `Infinifar/Wakey` 的 `wakey-desktop-bin`。若 AUR 未收录或缺少 yay、jq，则校验 GitHub 预编译包的 SHA-256 后调用 `sudo pacman -U`。两种方式均包含 Qt 6 面板、Omarchy 主题、Hyprland 锁屏支持和 systemd 用户服务，无需编译 Rust。

在 [AUR](https://aur.archlinux.org/packages?K=wakey-desktop-bin&SeB=n) 确认上游后也可直接执行 `yay -S --needed wakey-desktop-bin`。请使用完整包名，`wakey` 属于其他项目。

[查看安装脚本](https://github.com/Infinifar/Wakey/blob/main/scripts/install-omarchy.sh) · [手动安装](https://github.com/Infinifar/Wakey/blob/main/docs/linux.md#arch) · [便携 AppImage](https://github.com/Infinifar/Wakey/blob/main/docs/linux.md#appimage)

- 设备和令牌保存在 `~/.config/wakey/`。用户级安装与系统包请选择一种，避免命令和服务重名。
- 首次启动会生成权限为 0600 的桥接令牌。远程控制和登录自启需自行开启。
- 如只想校验 GitHub 预编译包，可把命令末尾的 `| bash` 改为 `| bash -s -- --check`。校验后会清理临时包。

Wakey 是独立的 Wayland 桌面窗口。系统包的面板只连接本机桥接 `127.0.0.1:8787`。

## 使用

| 目的 | 操作 |
| --- | --- |
| 唤醒其他电脑 | 按 `Ctrl+N` 添加设备，填 ID、有线 MAC、IPv4 广播地址和 UDP 端口。保存后按提示启动本机桥接，选中设备点「唤醒」。 |
| 控制其他电脑 | 添加设备时勾选「远程控制」，填目标 Agent 的内网地址和端口。选择操作，输入该电脑的控制密钥。 |
| 让手机控制本机 | 打开「设置 → Wakey Agent」，填本机 ID 和监听地址，勾选权限，保存后以模拟模式启动。[配对指南](https://github.com/Infinifar/Wakey/blob/main/docs/control.md) |
| 提供常驻桥接 | 添加设备后执行 `systemctl --user enable --now wakey.service`。手机接入需自备 [HTTPS 入口](https://github.com/Infinifar/Wakey/blob/main/docs/deployment.md#https-和手机配置)。 |
| 登录自启 | 在「设置」中选择登录时打开面板、启动本机控制或启动桥接。真实操作需单独授权。 |

`Ctrl+R` 重新加载主题和设备，文件夹按钮打开配置目录。手动修改 `devices.json` 后执行 `systemctl --user restart wakey.service`。面板退出时停止它启动的 Agent，systemd 桥接继续运行。

## 主题和 Hyprland

按 [Omarchy 4.6.1 的主题切换实现](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-theme-set)，读取 `~/.local/state/omarchy/current/theme/colors.toml` 与 `current/theme.name`。设置了 `XDG_STATE_HOME` 时，用该目录替代 `~/.local/state`。监听主题目录原子替换，缺失时回退到 Tokyo Night。只读取验证过的色值，不执行主题脚本。网络地址使用 `fc-match monospace` 选出的等宽字体，跟随 [Omarchy 字体设置](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-font-current)。界面复用 Android 的 13 套文字资源。启用 Omarchy 的 Hyprland 会话后，目标代理优先走 [Omarchy 锁屏 IPC](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-system-lock)，其他 systemd 桌面使用 logind。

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
