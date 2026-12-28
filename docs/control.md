# 远程关机、重启、睡眠和锁屏

唤醒靠网卡接收广播，无需 Agent。锁屏、睡眠、重启和关机需要电脑已开机、用户已登录，并运行 Wakey Agent。下面以 `desk` 为例。

## 1. 在被控电脑上设置 Agent

Windows / macOS 打开「本机控制」，Linux 打开「设置 → Wakey Agent」。

| 设置项 | 怎么填 |
| --- | --- |
| 设备 ID · `id` | `desk`，与桥接和手机一致。 |
| 监听地址 · `listen` | `192.168.1.20:8788`，填写本机固定内网 IPv4 和 TCP 端口。建议固定 DHCP 租约，防火墙仅允许桥接主机连接。 |
| 允许的操作 · `allow` | 默认仅锁屏。按需勾选锁屏、睡眠、重启、关机，未勾选的请求会被拒绝。 |
| 模拟模式 | 开启时只验证配对和权限。测试通过后先停止 Agent，再关闭模拟模式并确认启动。 |
| 控制密钥 · `control.key` | 首次保存生成，每台电脑独立。只交给自己的控制端，不写入桥接设备列表。 |

保持模拟模式，保存并启动。要随登录启动，参见[桌面启动设置](deployment.md#desktop)。

<details>
<summary>使用命令行配置 Agent</summary>

在私有目录执行 `wakey-agent --setup` 并按提示填写。程序生成 `control.key` 和 [agent.json](../deploy/desktop/agent.example.json)。示例配置如下。

```json
{"id":"desk","listen":"192.168.1.20:8788","allow":["lock"]}
```

用 `wakey-agent --dry-run` 验证。按需将 `lock`、`sleep`、`restart`、`shutdown` 加入 `allow`，停止模拟进程后，在已登录的图形会话运行 `wakey-agent --enable`。

</details>

## 2. 在桥接上填写控制地址

选中 `desk`，将控制地址设为 `192.168.1.20:8788`，与 Agent 的监听地址一致。

- **飞牛**　「编辑 → 广播地址与远程控制 → 控制地址」，保存立即生效。网页可直接唤醒，其他电源操作从手机发起。
- **OpenWrt**　LuCI 设备行填写 `Control address`，保存并应用。
- **电脑桥接**　填写设备的控制地址。Linux 添加设备时勾选「远程控制」。保存后启动或重启桥接。
- **Docker / 命令行**　为 `devices.json` 中对应的设备添加 `control` 后重启服务。替换挂载文件后用 `docker compose up -d --force-recreate`。

```json
[{"id":"desk","mac":"02:AB:CD:EF:01:23","destination":"192.168.1.255:9","control":"192.168.1.20:8788"}]
```

## 3. 从控制端验证

**Android**　添加「桥接」设备，填写自备的 HTTPS 地址和 `desk`，开启「远程控制」。点「锁屏」，核对目标后输入桥接令牌和控制密钥。使用[仅证书模式](mtls.md)时由代理代填令牌。手机会把控制密钥提交给桥接，请使用可信服务并禁止代理记录请求体。

**Linux 面板**　选择本机桥接里的 `desk`，点「锁屏」，按提示输入控制密钥。面板通过本机回环接口连接桥接。

看到模拟通过提示后，再按需开启真实操作。macOS 可能需要自动化或辅助功能权限。Linux 使用 logind，Omarchy 的 Hyprland 会话优先使用 Omarchy 锁屏。系统接受请求后仍可能因权限或电源策略而未完成。连接中断时先检查电脑状态，避免重复操作。

## 协议和测试

`POST /v1/devices/{id}/power/{shutdown|restart|sleep|lock}` 使用桥接令牌认证，请求体为 64 字节 ASCII 十六进制控制密钥。目标地址来自服务端配置。桥接与被控电脑使用 `Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s`，设备 ID 绑定到握手。握手完成后只允许一个固定操作码。没有离线队列或自动重试。桥接冷却 3 秒，电脑端冷却 10 秒。MCP 只提供列举和唤醒。

| 状态码 | 含义 |
| --- | --- |
| 200 / 202 | 模拟通过 / 系统接受了请求 |
| 401 / 403 / 404 | 桥接令牌错误 / 未授权 / 未知设备 |
| 409 / 429 | 系统拒绝 / 请求频繁 |
| 502 | 通道认证失败、电脑离线或状态未知 |

执行 `cargo build --locked --workspace` 和 `python3 scripts/control_smoke.py target/debug/wakey-bridge target/debug/wakey-agent`，测试使用临时配置、回环连接和模拟进程，不执行系统电源操作。
