<img align="right" src="docs/images/launcher.png" width="88" alt="Wakey 闪电猫图标">

# Wakey

用 Android 唤醒家里的电脑。手机在同一局域网时可直接发包，出门后可通过家中常开的路由器、NAS 或电脑转发。灵感来自 Wolow，独立实现，采用 [MIT 许可证](LICENSE)。

**0.3.0 · Android 12–17**　支持局域网发现、直发、跨多个 HTTPS 桥接切换、mTLS 和设置备份。界面有 13 种语言，跟随系统动态配色。Linux、Windows 和 Docker 支持 AMD64 和 ARM64，macOS 支持 Apple Silicon。桌面代理提供按设备授权的远程控制，Docker MCP 可由 Agent 按需启动。

[Omarchy 4.6 桌面面板](docs/omarchy.md) · [Android 操作与备份](docs/android.md) · [局域网发现](docs/deployment.md#discovery) · [Agent 接入](docs/mcp.md) · [远程关机、重启、睡眠和锁屏](docs/control.md)

<p>
  <img src="docs/images/home-zh.png" width="270" alt="简体中文深色主题，局域网直发">
  <img src="docs/images/power-zh.png" width="270" alt="简体中文远程控制，关机、重启、睡眠、锁屏">
  <img src="docs/images/bridge-en.png" width="270" alt="英文浅色主题，显示桥接服务归属和 mTLS">
</p>

### Linux · Omarchy 4.6

Qt 6 / QML 面板读取当前 Omarchy 配色并跟随主题切换。支持添加与选择设备、启动本地桥接、唤醒、确认远程操作。可独立安装，Rust 服务无需图形环境。

<p>
  <img src="docs/images/omarchy-night.png" width="440" alt="Omarchy Tokyo Night 深色主题">
  <img src="docs/images/omarchy-latte.png" width="440" alt="Omarchy Catppuccin Latte 浅色主题">
</p>

以上为 Compose 和 Qt Quick 测试渲染，使用示例设备和网络数据。

## 选择唤醒方式

| 使用场景 | 手机配置 | 家中需要运行的组件 |
| --- | --- | --- |
| 同一广播域 | 局域网直发，填 MAC、IPv4 广播地址和 UDP 端口 | 无 |
| Linux NAS 或小主机 | 桥接，填 HTTPS 地址和设备 ID | [Docker Compose](docs/deployment.md#docker) |
| OpenWrt 路由器 | 同上 | [LuCI 插件和 procd 服务](deploy/openwrt/README.md) |
| 另一台常开电脑 | 同上 | [Windows、Linux 或 macOS 桥接程序](docs/deployment.md#desktop) |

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
| [apps/linux](apps/linux) | Qt 6 QML 面板、Omarchy 主题、用户级安装器 |
| [crates/agent](crates/agent) | 目标电脑上的固定电源操作、授权列表和模拟模式 |
| [crates/control](crates/control) | 桥接与电脑之间的 Noise 加密通道 |
| [crates/wol](crates/wol) | 无第三方依赖的 MAC 值类型和 Magic Packet 编码 |
| [crates/bridge](crates/bridge) | Axum、Tokio，配置校验、鉴权、冷却和 UDP 发送 |
| [deploy/docker](deploy/docker) | 多阶段镜像、MCP 客户端配置和 Caddy 示例，根目录提供 Compose |
| [deploy/openwrt](deploy/openwrt) | OpenWrt SDK 包、UCI、procd、LuCI 和权限配置 |
| [deploy/desktop](deploy/desktop) | 电脑端常驻服务示例，复用同一 Rust 可执行文件 |
| [scripts](scripts) | HTTP、MCP 回环测试和语言资源校验 |

进一步阅读 [架构与路线图](docs/architecture.md) · [API 和部署](docs/deployment.md) · [OpenWrt 打包](deploy/openwrt/README.md)
