<p align="center"><strong>简体中文</strong> · <a href="README.en.md" lang="en">English</a></p>

<h1 align="center">
  <a href="docs/images/launcher.png"><img src="docs/images/launcher.png" width="80" alt="Wakey 眨眼电源图标"></a><br>
  Wakey
</h1>

<p align="center">用手机、飞牛 NAS 或另一台电脑唤醒目标电脑。需要锁屏、睡眠、重启或关机时，在目标电脑上启用 Wakey Agent。</p>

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

## 各端分工与下载

**控制端**发起请求，**桥接服务**在目标网段发唤醒包或转发控制指令，**被控端（Wakey Agent）**在电脑上执行获准的操作。

| 平台 | 能做什么 | 下载与设置 |
| --- | --- | --- |
| [Android 12–17](docs/android.md) | 仅作控制端。可在局域网直发唤醒包，也可连接多个桥接。 | [v0.1.0 签名 APK](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/Wakey-0.1.0-release.apk) |
| [飞牛 fnOS](deploy/fnos/README.md) | 桥接服务 + 网页控制端。网页可管理设备、直接唤醒。手机可经 NAS 控制已配对的电脑。 | 签名 FPK [AMD64](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/wakey-fnos-amd64-0.1.0.fpk) / [ARM64](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/wakey-fnos-arm64-0.1.0.fpk) |
| [Docker](docs/deployment.md#docker) | 无界面的桥接服务。另有独立的 [MCP 入口](docs/mcp.md)，只列出和唤醒设备。 | AMD64 / ARM64 · Docker Compose |
| [OpenWrt](deploy/openwrt/README.md) | 路由器运行桥接，LuCI 只负责配置。 | 按架构选择 IPK |
| [Windows](docs/deployment.md#windows) | 可直接唤醒其他电脑。桥接和本机 Agent 可独立启停。 | 安装版 [x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64-Setup.exe) / [ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64-Setup.exe) · 便携版 [x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64.exe) / [ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64.exe) |
| [macOS 13+](docs/deployment.md#macos) | 支持直接唤醒、桥接和本机 Agent，可驻留菜单栏。 | [Apple Silicon](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-macOS-arm64.zip) / [Intel](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-macOS-x64.zip) |
| [Linux](docs/linux.md) | 面板通过本机桥接唤醒或控制其他电脑，也可启动本机 Agent。 | AppImage、DEB、[Arch / Omarchy](docs/omarchy.md) |

## 怎么搭配

- **同网段唤醒**　目标电脑在 BIOS 和网卡设置中启用 Wake-on-LAN。手机选「局域网直发」，或直接在飞牛网页选择电脑。填好有线网卡 MAC 和广播地址，点「唤醒」即可，无需 Agent。
- **异地唤醒**　在目标网段选一台常开设备运行桥接，自行配置 HTTPS 入口。手机填桥接的 HTTPS 地址、设备 ID，首次唤醒时输入桥接令牌。已有飞牛桥接就无需再装 Docker。
- **控制开机中的电脑**　在目标电脑启动 Agent，在桥接中填写它的控制地址，手机开启「远程控制」并输入该电脑的控制密钥。先用模拟模式测试锁屏。

[设置项速查](docs/deployment.md#settings) · [手机设置](docs/android.md) · [电脑配对](docs/control.md) · [双向 TLS](docs/mtls.md)

[全部下载与校验值](https://github.com/Infinifar/Wakey/releases/latest) · [系统架构](docs/architecture.md) · [本地开发](docs/development.md) · [MIT 许可证](LICENSE)
