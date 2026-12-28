<p align="center"><strong>简体中文</strong> · <a href="README.en.md" lang="en">English</a></p>

# Wakey · 飞牛 fnOS

在 **fnOS 1.1.3100 及以上** 的 NAS 上原生运行 Wakey，无需 Docker。安装后由管理员从飞牛桌面选择电脑，核对自动填入的 MAC 和广播地址即可唤醒。管理界面使用[飞牛统一网关](https://developer.fnnas.com/docs/core-concepts/gateway-registration/)。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/fnos-dark.png">
  <img src="../../docs/images/fnos-light.png" width="720" alt="飞牛桌面的 Wakey 设备列表、网络信息和唤醒按钮">
</picture>

## 安装和添加设备

1. Intel 和 AMD 的 64 位 NAS 选 `amd64`，64 位 ARM NAS 选 `arm64`。在「应用中心 → 手动安装」中选择匹配的 FPK，安装后启动。带 `unsigned` 的包仅供本地调试，系统可能提示未经验证。请核对来源和校验值。
2. 用管理员账号打开桌面上的 **Wakey**。在「局域网设备」里按 IPv4、MAC 和 NAS 网卡识别目标，点击「选择」。应用会建议设备 ID，填入 MAC 和相应网段的广播地址，默认使用 UDP 9。请核对目标电脑的有线网卡，确认后保存。
3. 在设备列表中选择电脑，或点击「切换」轮换设备。核对网络信息后点击花形「唤醒」按钮。「桥接状态」显示上次与 NAS 的通信结果，点击旁边的刷新图标可重新读取配置。发包成功无法确认目标电脑已经开机。「编辑」可修改或移除设备，保存立即生效。
4. 若要通过手机关机或重启，在电脑上运行 [Wakey Agent](../../docs/control.md)，在「广播地址与远程控制」里填写该电脑的控制地址，例如 `192.168.1.20:8788`。手机另需对应的控制密钥。只唤醒时留空。

页面默认跟随系统主题，右上角的太阳或月亮按钮可在当前页面切换深浅色。窄窗口中设备列表可横向滑动。

## 找不到 MAC 时

列表从 NAS 的 `/proc/net/arp` 读取最近的 IPv4 邻居，按网卡和私有网段匹配，排除无效地址。它不会扫描网段。记录可能过期，列表也可能包含路由器等设备，不能据此判断电脑是否在线。

先让目标电脑通过有线网络访问一次 NAS，再点「发现」或列表旁的「刷新」。若设备已关机较久、隔着路由器或系统不允许读取记录，可点右上角的加号或首次启动时的「添加设备」。可在展开的设置里指定广播地址，例如 `192.168.1.0/24` 对应 `192.168.1.255:9`。手动添加默认使用 `255.255.255.255:9`，多网卡 NAS 建议明确指定目标网段。NAS 需能向目标所在网络广播。

## 手机连接与升级

- 首次启动自动生成桥接令牌。在「快捷操作 → 桥接令牌」中显示或复制。未添加设备时，入口在右上角。重新生成后旧令牌立即失效，需要更新所有手机。
- Android 客户端的「添加设备 → 桥接」使用你自行提供的 HTTPS 地址、设备 ID 和桥接令牌。Wakey 不修改 NAS 的网络接入设置。独立的手机 API 只监听 `127.0.0.1:8787`，勿将明文端口暴露到公网。
- 管理页面通过[管理员桌面入口](https://developer.fnnas.com/docs/core-concepts/app-entry/)访问，路径为 `/app/wakey`。应用通过专用 Unix 套接字接收飞牛转交的请求并检查管理员身份。手机端口不提供管理接口。
- v0.1.0 重新开始版本编号。若从 0.4.x 至 0.6.x 的测试包迁移，请先备份 `$TRIM_PKGETC/devices.json` 和 `$TRIM_PKGETC/bridge.token`，妥善保管令牌。系统可能拒绝降级或要求重新安装。启动失败时查看 `$TRIM_PKGVAR/bridge.log`，检查端口占用、配置格式和套接字权限。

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
