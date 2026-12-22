# Wakey · 飞牛 fnOS

在常开的 NAS 上运行原生 Rust 桥接，负责发送唤醒包并转发已配对的电源操作。无需 Docker、root 权限或额外共享目录。应用中心提供安装向导、设置和启停按钮，无独立 Web 桌面。NAS 要能向目标电脑所在网段广播。

## 本地测试

1. Intel 和 AMD 的 64 位 NAS 选 `amd64`，64 位 ARM NAS 选 `arm64`。在「应用中心 → 手动安装」选择匹配的 FPK。带 `unsigned` 的包只供本地调试，系统可能提示应用未经验证。请先核对来源和校验值。
2. 在可信终端执行 `openssl rand -hex 32`，将结果保存到密码管理器并填入「桥接令牌」。它与每台电脑的控制密钥相互独立。
3. 输入设备 ID、目标有线网卡的 MAC 和该网段的广播地址。比如 `192.168.1.0/24` 通常填写 `192.168.1.255:9`。只需要唤醒时，控制地址留空。需要关机等操作时，在目标电脑上运行 [Wakey Agent](../../docs/control.md)，并填入对应地址，例如 `192.168.1.20:8788`。
4. 可在「附加设备 JSON」中填写更多设备。示例见下方。提交后由桥接校验完整列表，设备 ID 不可重复。应用设置中令牌留空会沿用原值。
5. 桥接仅监听 NAS 本机的 `127.0.0.1:8787`。在 NAS 上用 `curl -fsS http://127.0.0.1:8787/healthz` 检查，正常返回 `ok`。配置本机 HTTPS 反向代理，将独立域名转发到 `http://127.0.0.1:8787`，保留请求路径和 Authorization 头。建议开启 [mTLS](../../docs/mtls.md)。
6. 在手机上选「添加设备 → 桥接」，填写 HTTPS 域名、设备 ID 和桥接令牌。远程控制还需设备专用密钥。请勿将内网明文端口直接转发到公网。

附加设备使用逗号分隔的 JSON 对象，省略外层方括号。下面的单个示例可按实际网段替换。

```json
{"id":"office","mac":"02:AB:CD:EF:01:24","destination":"192.168.1.255:9"}
```

配置保存在 `$TRIM_PKGETC`，每次启动的日志为 `$TRIM_PKGVAR/bridge.log`。启动失败时请先检查端口占用和向导输入。升级沿用已有配置。初次实机安装后，请验证重启和改配置，再用休眠的测试电脑验证网卡及物理广播。

## 从源码构建

构建机需 Linux、Rust 1.91.1、Python 3.12、ImageMagick 和 [fnpack 1.3.4](https://developer.fnnas.com/docs/cli/fnpack/)。请将 fnpack 放入 PATH，或用 `--fnpack /path/to/fnpack` 指定。打包脚本读取 Cargo 工作区版本，检查 ELF 架构，并从安装向导生成配置向导。以下命令在仓库根目录执行。

```sh
rustup target add --toolchain 1.91.1 x86_64-unknown-linux-musl aarch64-unknown-linux-musl
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
cargo +1.91.1 build --locked --release -p wakey-bridge --target x86_64-unknown-linux-musl --target aarch64-unknown-linux-musl
python3 scripts/package-fnos.py amd64 target/x86_64-unknown-linux-musl/release/wakey-bridge target/packages --nosign
python3 scripts/package-fnos.py arm64 target/aarch64-unknown-linux-musl/release/wakey-bridge target/packages --nosign
```

在架构匹配的 Linux 测试机上执行 `python3 scripts/fnos_smoke.py 路径.fpk`。只用于自己构建的包，测试会执行包内脚本并临时占用回环端口 8787。CI 只测试本地调试包，不发布未签名 FPK。

正式分发前请按[飞牛应用签名指南](https://developer.fnnas.com/docs/quick-started/app-signing/)申请有效开发者证书，移除 `--nosign`，使用已导入的证书或传入 `--key /secure/developer.key --cert /secure/developer.crt`。私钥保存在源码和打包目录之外。签名后按[官方测试流程](https://developer.fnnas.com/docs/quick-started/test-application/)在目标 fnOS 上复测。
