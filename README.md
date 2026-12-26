<p align="center">
  <a href="docs/images/launcher.png"><img src="docs/images/launcher.png" width="112" height="112" alt="Wakey 蓝色眨眼电源图标"></a>
</p>

<h1 align="center">Wakey</h1>

<p align="center">
  用 Android、Windows、macOS 或 Linux 桌面唤醒电脑，远程关机、重启、睡眠或锁屏。
</p>
<p align="center">
  <a href="https://github.com/Infinifar/Wakey/releases/latest">下载最新版</a> ·
  <a href="docs/android.md">Android 使用指南</a> ·
  <a href="docs/omarchy.md">Omarchy 4.6 面板</a> ·
  <a href="docs/deployment.md">部署桥接</a> ·
  <a href="LICENSE">MIT 许可证</a>
</p>

Wakey 是一款开源 Wake-on-LAN 工具，灵感来自 Wolow。在家时，手机可以直接向电脑发送唤醒包。出门后，手机通过 HTTPS 连接家中常开的飞牛 NAS、Docker 服务、OpenWrt 路由器或电脑，由它在本地网络发包。

- **Android 12–17** 支持[局域网发现](docs/deployment.md#discovery)、多桥接分组、[双向 TLS](docs/mtls.md)、设置备份和 13 种语言。双层蓝色花边图标保留眨眼表情和电源键笑脸，可在[设置中切换为系统配色](docs/android.md#图标配色)。
- **远程控制** 由目标电脑上的 `wakey-agent` 执行。按设备授权，操作前确认目标。首次配置可用模拟模式验证。[配对指南](docs/control.md)
- **跨平台桥接** 支持 Linux、Windows 和 Docker 的 AMD64 与 ARM64 构建，以及 Intel Mac、Apple Silicon 和 [OpenWrt](deploy/openwrt/README.md)。Docker 内置 [MCP 服务](docs/mcp.md)，可供 AI 助手列出和唤醒已配置的设备。

<p>
  <img src="docs/images/home-zh.png" width="270" alt="简体中文深色主题，局域网直发">
  <img src="docs/images/power-zh.png" width="270" alt="简体中文远程控制，关机、重启、睡眠、锁屏">
  <img src="docs/images/bridge-en.png" width="270" alt="英文浅色主题，显示桥接服务归属和 mTLS">
</p>

### Windows · 本机控制与唤醒桥接

[安装版 x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64-Setup.exe) · [安装版 ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64-Setup.exe) · [便携版与校验值](https://github.com/Infinifar/Wakey/releases/latest)

「本机控制」内置 Wakey Agent，供配对手机锁屏、睡眠、重启或关闭这台电脑。选择允许的操作后先测试配对。「唤醒桥接」可唤醒局域网内的其他电脑。点击右上角的设置图标，分别选择登录时打开 Wakey、启动本机控制和启动唤醒桥接。

<p>
  <img src="docs/images/windows-computer.png" width="440" alt="Windows 本机控制，深色主题下的操作权限和模拟模式">
  <img src="docs/images/windows-bridge.png" width="440" alt="Windows 唤醒桥接，浅色主题下的设备选择和网络参数">
</p>

### macOS · 菜单栏与登录自启

SwiftUI 原生应用内置 Rust 本机控制和唤醒桥接，支持同时运行。关闭窗口后仍可从菜单栏查看状态、唤醒设备。登录自启和两项服务的启动选项可以单独设置。

<p>
  <img src="docs/images/macos-computer.png" width="440" alt="macOS 本机控制，深色主题下的远程操作权限和模拟模式">
  <img src="docs/images/macos-bridge.png" width="440" alt="macOS 唤醒桥接，浅色主题下的设备与网络配置">
</p>

### Linux · AppImage、DEB 和 Arch Linux

[下载 Linux 安装包](https://github.com/Infinifar/Wakey/releases/latest) · [安装、升级与校验](docs/linux.md)

AMD64 和 ARM64 均可选择便携 AppImage、DEB、Arch 安装包或原有的 `tar.gz`。AppImage 与 DEB 自带 Python 和 Qt，Arch 包使用系统的 PySide6。AUR 构建文件放在 `wakey-desktop-bin-*.src.tar.gz` 中。

Qt 6 / QML 面板读取当前 Omarchy 配色并跟随主题切换。右上角的设置页提供本机控制和登录自启。AppImage 退出时停止自己启动的桥接。DEB、Arch 和用户级安装由 systemd 管理桥接，关闭窗口后仍可运行。无桌面的服务器可直接使用 Rust 服务。

<p>
  <img src="docs/images/omarchy-night.png" width="440" alt="Omarchy Tokyo Night 深色主题">
  <img src="docs/images/omarchy-latte.png" width="440" alt="Omarchy Catppuccin Latte 浅色主题">
</p>

### 飞牛 fnOS 与 OpenWrt

[飞牛桌面应用](deploy/fnos/README.md)可以从局域网设备列表自动填入 MAC 和广播地址，选择电脑后点击花形按钮唤醒。[LuCI 插件](deploy/openwrt/README.md)适配 Argon 亮暗主题，保留路由器原生的配置和保存流程。

<p>
  <img src="docs/images/fnos-dark.png" width="385" alt="飞牛桌面应用，深色主题">
  <img src="docs/images/luci-argon-light.png" width="500" alt="OpenWrt 的 Wakey 配置页，Argon 亮色主题">
</p>

以上截图由应用界面使用示例设备和网络数据渲染。

## 选择唤醒方式

| 使用场景 | 手机配置 | 家中需要运行的组件 |
| --- | --- | --- |
| 同一广播域 | 局域网直发，填 MAC、IPv4 广播地址和 UDP 端口 | 无 |
| 飞牛 fnOS | 桥接，填 HTTPS 地址和设备 ID | [原生 FPK 测试包构建及安装指南](deploy/fnos/README.md) |
| Linux NAS 或小主机 | 桥接，填 HTTPS 地址和设备 ID | [Docker Compose](docs/deployment.md#docker) |
| OpenWrt 路由器 | 同上 | [LuCI 插件和 procd 服务](deploy/openwrt/README.md) |
| 另一台常开电脑 | 同上 | [Windows、Linux 或 macOS 桥接程序](docs/deployment.md#desktop) |

**飞牛 fnOS**　[原生应用](deploy/fnos/README.md)支持 x86-64 和 ARM64，需 fnOS 1.1.3100 或更高版本。安装时无需填写设备或令牌。管理员打开桌面上的 Wakey，选择最近与 NAS 通信的电脑，自动填入 MAC 和广播地址，也可以手动添加。保存后可直接唤醒。

**Windows 图形版**　在 [GitHub Releases](https://github.com/Infinifar/Wakey/releases/latest) 选择 `Wakey-Windows-x64-Setup.exe` 或 `Wakey-Windows-arm64-Setup.exe` 安装。不带 `-Setup` 的文件是便携版。两种版本均使用 CPU 绘制，无需 DirectX 12，配置与密钥保存在 EXE 旁。[安装、登录自启与迁移](docs/deployment.md#desktop)

**macOS 图形版**　在 [GitHub Releases](https://github.com/Infinifar/Wakey/releases/latest) 选择 `Wakey-macOS-arm64.zip`（Apple Silicon）或 `Wakey-macOS-x64.zip`（Intel）。支持 macOS 13 及以上，使用临时签名，尚未公证。[安装与自启设置](docs/deployment.md#macos)

先在主板固件、网卡驱动和电源设置中开启 Wake-on-LAN。优先用有线网卡，确认待机时网卡仍有供电。桥接主机要和目标网卡处于同一广播域，通常只需部署上表中的一种桥接方案。

## 双向 TLS

在「添加设备 → 桥接」中可导入 PKCS#12 客户端证书和可选私有 CA。凭据由 Android Keystore 密钥加密。代理负责校验客户端证书，支持证书加令牌和仅证书两种方式。详见 [Android mTLS 配置](docs/mtls.md) 和 [Caddy 示例](deploy/docker/Caddyfile.mtls.example)。

## 五分钟验证

1. 用 JDK 21、Android SDK 37 和 Build Tools 36.0.0 构建客户端，或用 Android Studio 打开 `apps/android`。最低支持 Android 12，目标为 Android 17。
2. 在手机上点「发现」，或选择「手动添加 → 局域网直发」。输入目标网卡的 MAC。如果家庭网络是 `192.168.1.0/24`，广播地址通常是 `192.168.1.255`，默认 UDP 端口为 `9`。
3. 让电脑进入支持 WoL 的睡眠状态，点击「唤醒」。填写了电脑 IPv4 后可以单独检测可达性。「已发包」只代表发送成功。
4. 如需异地唤醒，再按[部署指南](docs/deployment.md)配置桥接服务。手机只需记住设备 ID，无需把 MAC 交给外部服务。

```sh
cd apps/android
./gradlew testDebugUnitTest assembleDebug
# 产物位于 app/build/outputs/apk/debug/app-debug.apk
```

## 本地开发

Rust 1.91 或更新版本，使用仓库内的 `Cargo.lock`。在项目根目录执行以下命令。测试使用本机回环地址，不会广播到局域网。

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo build --locked
python3 scripts/smoke.py target/debug/wakey-bridge
cargo build --locked --features mcp
python3 scripts/mcp_smoke.py target/debug/wakey-bridge
python3 scripts/control_smoke.py target/debug/wakey-bridge target/debug/wakey-agent
python3 scripts/check-locales.py
```

| 路径 | 职责 |
| --- | --- |
| [apps/android](apps/android) | Kotlin、Jetpack Compose、Material 3 Expressive，设备编辑、保存和唤醒 |
| [apps/windows](apps/windows) | Windows 图形界面、登录项与服务管理 |
| [apps/macos](apps/macos) | SwiftUI、菜单栏、登录项和 Rust 静态库接口 |
| [crates/desktop](crates/desktop) | Windows 和 macOS 共用的配置、凭据、服务启停与状态 |
| [apps/linux](apps/linux) | Qt 6 QML 面板、Omarchy 主题、用户级安装器 |
| [crates/agent](crates/agent) | 目标电脑上的固定电源操作、授权列表和模拟模式 |
| [crates/control](crates/control) | 桥接与电脑之间的 Noise 加密通道 |
| [crates/wol](crates/wol) | 无第三方依赖的 MAC 值类型和 Magic Packet 编码 |
| [crates/bridge](crates/bridge) | Axum、Tokio，配置校验、鉴权、冷却和 UDP 发送 |
| [deploy/docker](deploy/docker) | 多阶段镜像、MCP 客户端配置和 Caddy 示例，根目录提供 Compose |
| [deploy/openwrt](deploy/openwrt) | OpenWrt SDK 包、UCI、procd、LuCI 和权限配置 |
| [deploy/fnos](deploy/fnos) | 飞牛 fnOS 桌面界面、设备选择和应用生命周期 |
| [deploy/linux](deploy/linux) | AppImage、DEB 和 AUR 构建文件与桌面启动器 |
| [deploy/desktop](deploy/desktop) | Windows 安装向导和电脑端服务示例 |
| [scripts](scripts) | HTTP、MCP 回环测试和语言资源校验 |

进一步阅读 [架构与路线图](docs/architecture.md) · [API 和部署](docs/deployment.md) · [OpenWrt 打包](deploy/openwrt/README.md)
