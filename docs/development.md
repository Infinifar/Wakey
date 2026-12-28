# 本地开发

在仓库根目录执行以下命令。各平台的编译环境和测试步骤见 [CI 工作流](../.github/workflows/ci.yml)。

## Android

使用 JDK 21、Android SDK 37 和 Build Tools 36.0.0。可用 Android Studio 打开 [apps/android](../apps/android)，也可在命令行构建。

```sh
./apps/android/gradlew -p apps/android testDebugUnitTest lintDebug assembleDebug
```

调试包位于 `apps/android/app/build/outputs/apk/debug/app-debug.apk`。涉及设备备份、签名验证或翻译时，参见 [Android 指南](android.md)。

## Rust 与集成测试

使用 Rust 1.91 或更高版本和仓库内的 `Cargo.lock`。回环测试不会向局域网广播，也不会执行真实电源操作。

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked --features fnos
cargo build --locked
python3 scripts/smoke.py target/debug/wakey-bridge
python3 scripts/setup_smoke.py target/debug/wakey-bridge target/debug/wakey-agent
cargo build --locked --features mcp
python3 scripts/mcp_smoke.py target/debug/wakey-bridge
python3 scripts/control_smoke.py target/debug/wakey-bridge target/debug/wakey-agent
python3 scripts/check-locales.py
```

## 源码索引

| 模块 | 入口 |
| --- | --- |
| Android | [Kotlin 与 Jetpack Compose](../apps/android) · [源码导航](android.md#源码导航) |
| 桌面界面 | [Windows](../apps/windows) · [macOS SwiftUI](../apps/macos) · [Linux Qt Quick](../apps/linux) |
| 桌面服务 | [Windows 与 macOS 共享配置](../crates/desktop) · [本机控制](../crates/agent) · [加密通道](../crates/control) |
| 唤醒与桥接 | [Magic Packet 编码](../crates/wol) · [HTTP 桥接、发现与 MCP](../crates/bridge) |
| 桌面打包 | [Windows 安装向导与配置示例](../deploy/desktop) · [Linux 安装包](../deploy/linux) · [macOS 构建脚本](../scripts/package-macos.sh) |
| 服务部署 | [Docker](../deploy/docker) · [Compose](../compose.yaml) · [飞牛 fnOS](../deploy/fnos) · [OpenWrt](../deploy/openwrt) |
| 测试与资源 | [打包与测试脚本](../scripts) · [图标生成](../scripts/launcher-icon.mjs) · [多语言校验](../scripts/check-locales.py) |

[系统架构](architecture.md) · [部署与 API](deployment.md) · [返回首页](../README.md)
