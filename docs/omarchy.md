# Wakey · Omarchy 4.6

Wakey 的 Qt 6 面板是独立的 Wayland 桌面窗口。依赖 PySide6 和 Qt Quick QML，与 Rust 桥接分别运行。用户级安装的面板关闭后，systemd 桥接继续运行。面板只连接当前电脑的 `127.0.0.1:8787`。无桌面的 Linux 主机可以直接运行 `bin/wakey-bridge`，无需 Qt。

## 安装

下文适用于 `tar.gz` 用户级安装。AppImage、DEB 和 Arch 包的安装方式与桥接生命周期见 [Linux 安装指南](https://github.com/Infinifar/Wakey/blob/main/docs/linux.md)。

`uname -m` 显示 `x86_64` 时选择 `linux-amd64`，显示 `aarch64` 时选择 `linux-arm64`。用普通用户解压对应的 tar.gz，进入解压后的目录运行以下命令。

```sh
sudo pacman -S --needed pyside6 qt6-declarative
python3 install.py
~/.local/bin/wakey-panel
```

从源码安装时，在仓库根目录执行 `cargo build --locked --release --workspace` 和 `python3 apps/linux/install.py`。安装器更新当前用户的程序、面板资源、系统菜单项和 systemd 用户单元。不会覆盖设备列表和已有桥接令牌。首次安装自动生成 `~/.config/wakey/bridge.token`，权限为 0600，不在终端输出。不会自动启用开机启动、开放端口或启动远程控制程序。

## 使用

1. 在 Omarchy 启动器搜索 **Wakey**，或执行 `wakey-panel`。点击「添加设备」或使用 `Ctrl+N` 添加设备。填入设备 ID、有线网卡 MAC、IPv4 广播地址和 UDP 端口。保存后点确认，启动或重启本机的 `wakey.service`。
2. 在左栏选择电脑，也可以用「所选设备」卡片上的双向箭头切换。核对网络信息后，点击左上方的花形按钮发送唤醒包。「桥接状态」只表示本地桥接是否可达，发包成功也无法确认目标电脑已经开机。`Ctrl+R` 重新加载主题和设备，文件夹按钮打开配置目录。手动修改 `devices.json` 后执行 `systemctl --user restart wakey.service` 使桥接同步。
3. 远程锁屏、关机等功能需要在目标电脑运行 `wakey-agent`。新版面板点击右上角的设置图标，在 Wakey Agent 卡片中设置权限并启动。桥接端添加设备时勾选远程控制、填入固定的电脑内网地址和端口。请先阅读控制指南，在 `--dry-run` 模式下完成验证。每次操作弹窗都需要输入该电脑的控制密钥。
4. 进入「设置」可以选择登录时打开面板及启动本机控制、唤醒桥接。若只需后台运行桥接，执行 `systemctl --user enable --now wakey.service`。若还需要手机接入，请根据部署指南单独配置 HTTPS 反向代理。

## 主题和 Hyprland

按 [Omarchy 4.6.1 的主题切换实现](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-theme-set)，读取 `~/.local/state/omarchy/current/theme/colors.toml` 与 `current/theme.name`，兼容 XDG 和旧的 `~/.config/omarchy/current`。监听主题目录原子替换，缺失时回退到 Tokyo Night。只读取验证过的色值，不执行主题脚本。网络地址使用 `fc-match monospace` 选出的等宽字体，跟随 [Omarchy 字体设置](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-font-current)。界面复用 Android 的 13 套文字资源。启用 Omarchy 的 Hyprland 会话后，目标代理优先走 [Omarchy 锁屏 IPC](https://github.com/omacom/omarchy/blob/v4.6.1/bin/omarchy-system-lock)，其他 systemd 桌面使用 logind。

可选的聚焦或启动命令为 `omarchy-launch-or-focus 'io.github.infinifar.Wakey' -- wakey-panel`。无需替换 Omarchy Shell、编辑主题钩子或修改原有快捷键。

## 故障排查

- 启动器找不到应用时，确认 `~/.local/bin` 在桌面会话的 PATH 中，或直接执行 `~/.local/bin/wakey-panel`。
- 桥接未就绪时，检查 `systemctl --user status wakey.service` 和 `journalctl --user -u wakey.service`。用户服务需要非空有效的设备列表。
- 面板测试命令为 `python3 scripts/panel_smoke.py`，在仓库根目录执行。测试使用 Qt 无窗口后端与临时目录，不发出真实电源操作。
