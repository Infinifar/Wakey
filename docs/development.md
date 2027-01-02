# 本地开发

在仓库根目录运行 `python3 scripts/verify.py`。默认检查暂存、未暂存和未跟踪的改动，先做快速检查，再运行受影响的测试。用 `--base <提交>` 纳入已提交的变更。无需登录 GitHub。

| 参数 | 用途 |
| --- | --- |
| `--quick` | 查版本、脚本、工作流依赖、图标和翻译，运行核验脚本的单元测试 |
| `--full` | 在 Linux 上跑全部本地测试，包含回环控制、飞牛网页、Qt、Windows Rust 和 Android |
| `--release --assets <目录> --source <完整提交号>` | 离线核验现有发布包的版本、架构、签名、摘要和源码来源 |

快速检查需要 Python 3.11+、Git、Bash 和 Node.js。装有 actionlint 时会校验工作流语法。[CI](../.github/workflows/ci.yml) 固定运行 actionlint 和各平台测试，包括 Windows 和 macOS 原生检查。

完整检查另需 Rust 1.91+、JDK 21、Android SDK 37、Build Tools 36.0.0、jq、PySide6 Essentials、Playwright 和 Chromium。离线验包需要 Android Build Tools、Python cryptography、dpkg-deb、tar 和 zstd。

<a id="release"></a>
## 发布检查

普通推送和 PR 只跑测试。在 `main` 手动运行 [Wakey release](../.github/workflows/release.yml) 默认只构建和测试。发布前统一各端版本并递增 Android versionCode。选择 `draft` 或 `publish` 时须输入对应的新标签，前者生成签名草稿，后者在核验草稿后公开。已有标签不会被覆盖。

正式签名使用仓库的 Actions Secrets。Android 读取 `ANDROID_KEYSTORE_BASE64`、`ANDROID_KEYSTORE_PASSWORD`、`ANDROID_KEY_ALIAS` 和 `ANDROID_KEY_PASSWORD`。飞牛读取 `FNOS_PRIVATE_KEY` 和 `FNOS_CERTIFICATE`。更换证书时同步核对验签指纹。[AUR 提交](linux.md#aur-publish) 单独触发。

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
