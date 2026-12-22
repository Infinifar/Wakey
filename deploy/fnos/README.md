# Wakey · 飞牛 fnOS

在常开的 NAS 上运行原生 Rust 桥接。安装时无需输入设备、网络参数或令牌。管理员可在飞牛桌面打开 Wakey，管理多台电脑并直接发送唤醒包。应用使用[飞牛统一网关](https://developer.fnnas.com/docs/core-concepts/gateway-registration/)，需要 **fnOS 1.1.3100 或更高版本**。无需 Docker、root 权限或额外共享目录。

## 安装和添加设备

1. Intel 和 AMD 的 64 位 NAS 选 `amd64`，64 位 ARM NAS 选 `arm64`。在「应用中心 → 手动安装」中选择匹配的 FPK，安装后启动。带 `unsigned` 的包仅供本地调试，系统可能提示未经验证。请核对来源和校验值。
2. 用管理员账号打开桌面上的 **Wakey**。在「局域网设备」里按 IPv4、MAC 和 NAS 网卡识别目标，点击「选择」。应用会建议设备 ID，填入 MAC 和相应网段的广播地址，默认使用 UDP 9。请核对目标电脑的有线网卡，确认后保存。
3. 「我的设备」中点击「唤醒」。提示已发送表示 NAS 已发出唤醒包，电脑能否开机还取决于主板、网卡供电和网络是否允许广播。点击铅笔图标可修改或移除设备，保存立即生效。
4. 若要通过手机关机或重启，在电脑上运行 [Wakey Agent](../../docs/control.md)，在「广播地址与远程控制」里填写该电脑的控制地址，例如 `192.168.1.20:8788`。手机另需对应的控制密钥。只唤醒时留空。

## 找不到 MAC 时

列表从 NAS 的 `/proc/net/arp` 读取最近的 IPv4 邻居，按网卡和私有网段匹配，排除无效地址。它不会扫描网段。记录可能过期，列表也可能包含路由器等设备，不能据此判断电脑是否在线。

先让目标电脑通过有线网络访问一次 NAS，再点「刷新」。若设备已关机较久、隔着路由器或系统不允许读取记录，可用「手动添加」。可在展开的设置里指定广播地址，例如 `192.168.1.0/24` 对应 `192.168.1.255:9`。手动添加默认使用 `255.255.255.255:9`，多网卡 NAS 建议明确指定目标网段。NAS 需能向目标所在网络广播。

## 手机连接与升级

- 首次启动自动生成桥接令牌。在右上角「桥接令牌」中显示或复制。重新生成后旧令牌立即失效，需要更新所有手机。
- Android 客户端的「添加设备 → 桥接」使用你自行提供的 HTTPS 地址、设备 ID 和桥接令牌。Wakey 不修改 NAS 的网络接入设置。独立的手机 API 只监听 `127.0.0.1:8787`，勿将明文端口暴露到公网。
- 管理页面通过[管理员桌面入口](https://developer.fnnas.com/docs/core-concepts/app-entry/)访问，路径为 `/app/wakey`。应用通过专用 Unix 套接字接收飞牛转交的请求并检查管理员身份。手机端口不提供管理接口。
- 从 0.4.0 升级时保留 `$TRIM_PKGETC/devices.json` 和 `$TRIM_PKGETC/bridge.token`。请使用升级方式，避免卸载时清空配置。启动失败时查看 `$TRIM_PKGVAR/bridge.log`，检查端口占用、配置格式和套接字权限。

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

在架构匹配的 Linux 测试机上执行 `python3 scripts/fnos_smoke.py 路径.fpk`。只用于自己构建的包，测试会执行包内脚本并临时占用回环端口 8787。CI 只测试本地调试包，不发布未签名 FPK。

正式分发前请按[飞牛应用签名指南](https://developer.fnnas.com/docs/quick-started/app-signing/)申请有效开发者证书，移除 `--nosign`，使用已导入的证书或传入 `--key /secure/developer.key --cert /secure/developer.crt`。私钥保存在源码和打包目录之外。签名后按[官方测试流程](https://developer.fnnas.com/docs/quick-started/test-application/)在目标 fnOS 上复测。
