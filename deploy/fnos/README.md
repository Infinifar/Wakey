<p align="center"><strong>简体中文</strong> · <a href="README.en.md" lang="en">English</a></p>

# Wakey · 飞牛 fnOS

飞牛版包含**桥接服务和网页控制面板**，适用于 fnOS 1.1.3100 及以上，无需 Docker。

- **在飞牛网页操作**　管理员可添加、编辑、切换和唤醒电脑，管理桥接令牌。只用网页唤醒时，无需手机、Agent 或额外的 HTTPS 入口。
- **从手机操作**　NAS 接收唤醒请求并在局域网发包。锁屏、睡眠、重启和关机由手机发起，NAS 转发给目标电脑上的 [Wakey Agent](../../docs/control.md) 执行。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/fnos-dark.png">
  <img src="../../docs/images/fnos-light.png" width="720" alt="飞牛桌面的 Wakey 设备列表、网络信息和唤醒按钮">
</picture>

## 添加并唤醒电脑

1. 在应用中心安装并启动对应架构的 FPK。Intel / AMD 64 位选 `amd64`，64 位 ARM 选 `arm64`。用管理员账号从飞牛桌面打开 Wakey。
2. 在「局域网设备」中按 IP 和网卡找到电脑，点「选择」自动填入参数。也可点击「＋」手动添加。
3. 核对下表后点「保存设备」。选中目标或点「切换」，再点「唤醒」。在「编辑」中修改或移除设备，保存立即生效。

| 设置项 | 填写方法 |
| --- | --- |
| 设备 ID | 自定义唯一名称，如 `desk`。手机和 Agent 使用相同 ID。 |
| 从局域网选择 | 根据 NAS 网卡、IP 和 MAC 确认目标，选择后请复核自动填入的地址。 |
| MAC 地址 | 目标电脑已启用网络唤醒的有线网卡地址。 |
| 唤醒地址 | 展开「广播地址与远程控制」。填目标网段广播地址和 UDP 端口，如 `192.168.1.255:9`。多网卡 NAS 建议明确指定网段。 |
| 控制地址 | 仅唤醒时留空。需要远程控制时填目标电脑的 Agent 监听地址，如 `192.168.1.20:8788`。 |
| 桥接令牌 | 首次启动自动生成。可在「桥接令牌」中显示、复制或重新生成。重新生成后需更新所有手机。 |

「发现」和「刷新」读取 NAS 最近的 IPv4 邻居记录（`/proc/net/arp`）。找不到电脑时，先让它通过有线网络访问 NAS。列表可能包含路由器。「桥接在线」仅表示 NAS 服务可达，「已发包」不能确认目标电脑已开机。

窄屏下可横滑切换设备。页面跟随系统外观，右上角太阳或月亮按钮可临时切换主题。

## 手机接入

- **管理网页**　[飞牛统一网关](https://developer.fnnas.com/docs/core-concepts/gateway-registration/)通过专用套接字提供 `/app/wakey`，只允许管理员访问。
- **手机接口**　仅监听 NAS 的 `127.0.0.1:8787`。自行提供[HTTPS 入口](../../docs/deployment.md#https-和手机配置)，不要把明文端口暴露到公网。
- **手机填写**　选择「添加设备 → 桥接」，输入 HTTPS 地址和设备 ID，按提示输入桥接令牌。远程控制还要开启「远程控制」并输入电脑的控制密钥。

启动失败时查看 `$TRIM_PKGVAR/bridge.log`，检查端口占用、配置和套接字权限。

## 从源码构建

构建机需 Linux、Rust 1.91.1、Python 3.12、ImageMagick 和 [fnpack 1.3.4](https://developer.fnnas.com/docs/cli/fnpack/)。请将 fnpack 放入 PATH，或用 `--fnpack /path/to/fnpack` 指定。打包脚本读取飞牛专用的 `manifest` 版本，检查 ELF 架构和飞牛功能标识，并生成桌面图标。以下命令在仓库根目录执行。

```sh
rustup target add --toolchain 1.91.1 x86_64-unknown-linux-musl aarch64-unknown-linux-musl
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
cargo +1.91.1 build --locked --release -p wakey-bridge --features fnos --target x86_64-unknown-linux-musl --target aarch64-unknown-linux-musl
python3 scripts/package-fnos.py amd64 target/x86_64-unknown-linux-musl/release/wakey-bridge target/packages --nosign
python3 scripts/package-fnos.py arm64 target/aarch64-unknown-linux-musl/release/wakey-bridge target/packages --nosign
```

在架构匹配的 Linux 测试机上执行 `python3 scripts/fnos_smoke.py 路径.fpk`。只用于自己构建的包，测试会执行包内脚本并临时占用回环端口 8787。在 [GitHub Actions](https://github.com/Infinifar/Wakey/actions/workflows/ci.yml) 中打开对应版本的成功构建，下载 `fnos-test-linux-amd64` 或 `fnos-test-linux-arm64` 并解压。标有 `unsigned` 的 FPK 仅供本地测试，正式版附件中不包含未签名的 FPK。

可在安装了 Python Playwright 和 Chromium 的开发机上运行 `python3 scripts/fnos_ui_smoke.py`，使用模拟数据检查设备切换、唤醒目标、令牌隐藏、断线重试和窄屏布局。此项测试不会访问 NAS 或发送真实唤醒包。

## 正式签名

[飞牛签名工作流](https://github.com/Infinifar/Wakey/actions/workflows/fnos.yml)在 AMD64 和 ARM64 上分别构建、验签并测试安装和启动。选择 `main` 手动运行或将签名流程的变更推送到 `main` 时，只生成 Actions 构建产物。发布与 `manifest` 版本一致的 GitHub Release（例如 `v0.1.0`）时，两个架构均通过测试后才会附加两个 FPK 和 SHA-256 校验文件。工作流不会提交到飞牛应用商店。

在仓库的 Actions Secrets 中将 `FNOS_PRIVATE_KEY` 和 `FNOS_CERTIFICATE` 分别设置为私钥和证书的完整 PEM 文本。证书也支持 Base64 编码的 PEM 或 DER，请使用签发的 `developer.crt`，勿填写 CSR 或文件路径。签名步骤退出时删除临时私钥。缺少签名材料时构建会失败。可用 `python3 scripts/verify-fnos.py 路径.fpk --cert /secure/developer.crt` 在本地复核签名和包内文件（需要 Python cryptography）。证书归属和吊销状态由飞牛平台校验。

开发者认证通过后，在[开发者中心](https://developer.fnnas.com/console)的证书管理页面上传 `developer.csr`，下载签发的 `developer.crt`。证书必须与生成 CSR 的私钥配套。只上传 CSR，私钥保存在源码和打包目录之外。

对两个架构分别执行上面的打包命令，把 `--nosign` 换成 `--key /secure/developer.key --cert /secure/developer.crt`。也可以先[导入证书](https://developer.fnnas.com/docs/quick-started/app-signing/)，再省略这三个选项。签名后按[官方测试流程](https://developer.fnnas.com/docs/quick-started/test-application/)在目标 fnOS 上复测。
