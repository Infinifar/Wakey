<p align="center"><strong>简体中文</strong> · <a href="README.en.md" lang="en">English</a></p>

<h1 align="center">
  <a href="docs/images/launcher.png"><img src="docs/images/launcher.png" width="80" alt="Wakey 眨眼电源图标"></a><br>
  Wakey
</h1>

<p align="center">用手机唤醒家里或办公室的电脑。配对后，还能远程锁屏、重启、关机或让电脑进入睡眠。</p>

<p align="center">
  <a href="https://github.com/Infinifar/Wakey/releases/latest"><strong>下载</strong></a> ·
  <a href="docs/android.md">手机指南</a> ·
  <a href="docs/deployment.md">部署桥接</a> ·
  <a href="docs/control.md">配对电脑</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/power-zh.png">
    <img src="docs/images/power-light.png" width="162" alt="Android 远程控制，显示设备所属桥接和四种电源操作">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/windows-computer.png">
    <img src="docs/images/windows-computer-light.png" width="608" alt="Windows 本机控制，选择允许手机执行的操作并开启模拟模式">
  </picture>
</p>

<details>
<summary>更多截图 · 安装向导、桌面端、NAS 和路由器</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/home-zh.png">
    <img src="docs/images/home-light.png" width="188" alt="Android 局域网直发与广播地址">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/windows-setup-dark.png">
    <img src="docs/images/windows-setup.png" width="582" alt="Windows 安装向导，选择目录和登录自启">
  </picture>
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/macos-computer.png">
    <img src="docs/images/macos-bridge.png" width="389" alt="macOS 桌面端的本机控制与唤醒桥接">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/omarchy-night.png">
    <img src="docs/images/omarchy-latte.png" width="381" alt="Linux 上的 Omarchy 面板和设备列表">
  </picture>
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/fnos-dark.png">
    <img src="docs/images/fnos-light.png" width="312" alt="飞牛 fnOS 的局域网设备选择与唤醒">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/luci-argon-dark.png">
    <img src="docs/images/luci-argon-light.png" width="458" alt="OpenWrt LuCI 的 Argon 主题与桥接配置">
  </picture>
</p>

截图使用示例设备和网络数据。

</details>

## 快速上手

- **在家唤醒**　只需 Android 客户端。在电脑的 BIOS 和网卡设置中启用 Wake-on-LAN。手机连入同一局域网，点「发现」或用「＋」手动填写 MAC 和广播地址，保存后点「唤醒」。
- **异地唤醒**　在同网段常开的 NAS、路由器或另一台电脑上[部署桥接](docs/deployment.md)。手机选择「桥接」，填写 HTTPS 地址、设备 ID 和令牌，也可配置 [mTLS](docs/mtls.md)。
- **远程控制**　在目标电脑上启用 Wakey Agent，勾选允许的操作。按[配对指南](docs/control.md)连接桥接和手机，先用模拟模式测试锁屏。

「已发包」只表示发送成功。填写电脑 IP 后，可在直发模式下点「检测」检查连通性。桥接模式只检测桥接服务。

## 下载与部署

| 平台 | 安装和使用 |
| --- | --- |
| [Android 12–17](docs/android.md) | [v0.1.0 签名 APK](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/Wakey-0.1.0-release.apk) · 多桥接分组、设置备份、13 种语言 |
| [Windows](docs/deployment.md#windows) | 安装版 [x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64-Setup.exe) / [ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64-Setup.exe) · 便携版 [x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64.exe) / [ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64.exe) |
| [macOS 13+](docs/deployment.md#macos) | [Apple Silicon](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-macOS-arm64.zip) / [Intel](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-macOS-x64.zip) · 菜单栏常驻 |
| [Linux](docs/linux.md) | AMD64 / ARM64 · AppImage、DEB、Arch 包和 AUR 构建文件 · [Omarchy 安装与 AUR](docs/omarchy.md) |
| [Docker](docs/deployment.md#docker) | AMD64 / ARM64 · Docker Compose 部署，支持 [MCP 按需唤醒](docs/mcp.md) |
| [飞牛 fnOS](deploy/fnos/README.md) | AMD64 / ARM64 · 选择设备后自动填入 MAC 和广播地址 · 签名 FPK [AMD64](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/wakey-fnos-amd64-0.1.0.fpk) / [ARM64](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/wakey-fnos-arm64-0.1.0.fpk) |
| [OpenWrt](deploy/openwrt/README.md) | 按路由器架构选择 IPK，LuCI 支持 Argon 深浅主题 |

[全部下载与校验值](https://github.com/Infinifar/Wakey/releases/latest) · [系统架构](docs/architecture.md) · [本地开发](docs/development.md) · [MIT 许可证](LICENSE)
