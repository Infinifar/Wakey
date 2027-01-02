# 本地开发

在仓库根目录执行以下命令。各平台的编译环境和测试步骤见 [CI 工作流](../.github/workflows/ci.yml)。

## 自动验收

在 Linux 仓库根目录使用 Python 3.11+。快速检查依赖 Git、Bash 和 Node.js，CI 另运行 actionlint。完整检查还需要下方工具链、jq、PySide6 Essentials、Python Playwright 和 Chromium。原生安装与运行检查由对应系统上的 CI 完成。

| 命令 | 检查范围 |
| --- | --- |
| `python3 scripts/verify.py --quick` | 版本、工作流依赖、脚本语法、测试入口、图标源和翻译 |
| `python3 scripts/verify.py --changed` | 包含暂存、未暂存和未跟踪的修改。用 `--base <提交>` 加入已提交差异 |
| `python3 scripts/verify.py --full` | 本地完整测试，包括回环控制、飞牛离线网页、Qt、Windows Rust 和 Android |
| `python3 scripts/verify.py --release --assets <目录> --source <完整提交号>` | 只读验证同版本附件、架构、证书、摘要和离线包来源。需要 Android Build Tools、cryptography、dpkg-deb、tar 和 zstd |

受信任的 checkout 若已安装 CodeGraph，使用 `codegraph init --local-only` 为每个 worktree 建独立索引并在 Git 本地排除 `.codegraph/`。复杂修改前后用 `python3 scripts/sync-index.py` 更新。请勿上传索引。发给云端模型的查询结果仍可能离开本机。

CI 单独验证 Windows 下载包，再汇总各平台为 **Wakey verification**。仅当前 main 的普通推送可自动重试已识别的临时故障，最多重试两次。测试断言失败、主动取消、签名或发布失败均需调查。交叉编译不能替代原生运行测试。

<a id="release"></a>
## 发布检查

1. 从受信任的 `main` 手动触发 [Wakey release](../.github/workflows/release.yml)。默认 `build` 构建和测试，不使用正式发布密钥。普通 push 和 PR 只运行 CI。
2. 发布前统一 Cargo、Windows、macOS、Android、飞牛和 OpenWrt 版本，并递增 Android versionCode。独立复核测试、认证、电源权限和工作流差异。
3. 需要签名时选 `draft` 或 `publish` 并输入与源码一致的新标签。后者先核验草稿，再公开并重新下载校验。已有标签、同名版本或附件冲突会停止。已有草稿请核对提交与校验结果后在 GitHub 单独批准公开。AUR 另见[提交流程](linux.md#aur-publish)。
4. 维护者用 Infinifar 登录 GitHub CLI 后执行 `python3 scripts/github-guards.py` 预览，追加 `--apply` 创建缺少的主分支保护和仅限 main、需人工批准的环境。脚本保留已有配置，不操作密钥。强制 PR 属于独立策略，若启用请将 **Wakey verification** 设为必需检查。
5. 在 GitHub 环境中配置同名密钥。将 Android 的 `ANDROID_KEYSTORE_BASE64`、`ANDROID_KEYSTORE_PASSWORD`、`ANDROID_KEY_ALIAS`、`ANDROID_KEY_PASSWORD` 放入 `android-signing`，将 `FNOS_PRIVATE_KEY`、`FNOS_CERTIFICATE` 放入 `fnos-signing`。AUR 凭据仅放入 `aur-publish`，`github-release` 只使用限时工作流令牌。GitHub 无法读回密钥值，请从安全备份导入并确认环境已生效后，再移除仓库级同名密钥。换证时单独审核并更新验签指纹。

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
