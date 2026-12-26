# 远程关机、重启、睡眠和锁屏

唤醒仍然通过 WoL 完成。远程控制需要运行中的电脑、常在线的桥接程序及其 HTTPS 入口。仅有 MAC 地址不能关机。控制默认关闭。手机通过 HTTPS 向可信桥接提交设备专用密钥，桥接只会连接预先配置的内网地址。请使用自己的受信任桥接并开启 [mTLS](mtls.md)，不要让代理记录请求体。

## 1. 在目标电脑配对

使用 [Windows 或 macOS 图形版](deployment.md#desktop)时，在「本机控制」中设置设备 ID、监听地址和权限，点击「保存并启动」。使用新版 [Linux 面板](linux.md)时，点击右上角的设置图标，在 Wakey Agent 卡片中填写这些参数并启动。首次保存会生成控制密钥，可直接复制到手机，再进入下方第 2 步。切换真实操作时请先停止服务，关闭模拟模式并确认重新启动。

需要登录后自动接收手机控制时，先完成配对测试，再进入「设置」，开启登录时打开 Wakey 和「启动本机控制」。默认会以模拟模式启动。只有单独开启「自启时允许真实操作」并确认授权后，手机才能在后续登录时直接执行允许的操作。请勿向他人提供控制密钥。

使用命令行版时，把 `wakey-agent` 或 `wakey-agent.exe` 与 [agent.json 示例](../deploy/desktop/agent.example.json) 放在同一私有目录，将示例重命名为 `agent.json`。建议给网卡设置 DHCP 保留地址。监听地址必须是指定的内网 IPv4 和非特权端口。仅允许桥接主机访问 TCP 8788。每台电脑使用独立随机密钥，不能复用桥接令牌。

```json
{"id":"desk","listen":"192.168.1.20:8788","allow":["lock"]}
```

在这个目录执行一次密钥生成命令。已有 `control.key` 时不要覆盖，以免其他客户端失效。使用安全渠道将 64 位十六进制密钥交给自己的手机，文件不放入版本库、命令行参数或同步盘。

Linux 和 macOS：

```sh
umask 077
test -e control.key || openssl rand -hex 32 > control.key
./wakey-agent --dry-run
```

Windows PowerShell：

```powershell
if (-not (Test-Path control.key)) {
    $bytes = New-Object byte[] 32
    $rng = [Security.Cryptography.RandomNumberGenerator]::Create()
    $rng.GetBytes($bytes)
    $rng.Dispose()
    [IO.File]::WriteAllText((Join-Path $PWD 'control.key'), [BitConverter]::ToString($bytes).Replace('-', ''))
}
.\wakey-agent.exe --dry-run
```

## 2. 在桥接设置固定目标

在 Docker 或电脑桥接的 `devices.json` 中，为对应设备添加 `control` 地址。OpenWrt 在 LuCI 的设备行填写 Desktop control endpoint。修改后重启桥接。专用控制密钥无需写到桥接配置里。

```json
[{"id":"desk","mac":"02:AB:CD:EF:01:23","destination":"192.168.1.255:9","control":"192.168.1.20:8788"}]
```

## 3. 从手机验证

在桥接设备编辑页打开「远程控制」，保存后点「锁屏」。核对设备名、ID 和服务地址，再输入桥接令牌（仅证书模式可省略）及专用控制密钥。模拟模式会明确显示未执行操作。密钥仅在当前会话按设备暂存，不进入设置备份。

确认配对无误后，按需把 `shutdown`、`restart`、`sleep`、`lock` 加入目标电脑的 `allow`。退出模拟进程，改用 `./wakey-agent --enable` 或 `.\wakey-agent.exe --enable` 在**当前登录用户的图形会话**中运行。停止该进程或删除桥接中的 `control` 地址并重启桥接即可停用。不要把代理装进 Docker 或路由器来控制其他电脑。

- Linux 使用 systemd。Omarchy 4.6 在 Hyprland 会话中优先调用 `omarchy-shell lock lock`，其他桌面由 logind 请求锁屏。系统策略可能拒绝关机或休眠。
- Windows 10/11 使用系统关机工具、锁屏 API 和睡眠 API。macOS 通过 System Events 请求操作，需按系统提示授予自动化权限，模拟系统锁屏快捷键时还需辅助功能权限。
- 每条请求均需确认。系统接受请求后仍可能因未保存文件、权限或电源策略而未完成。关机或休眠有时先于响应发生。未收到确认时请先核对电脑状态，避免重复操作。

## 协议和测试

`POST /v1/devices/{id}/power/{shutdown|restart|sleep|lock}` 使用现有桥接身份校验，请求体为 64 字节 ASCII 十六进制控制密钥。目标地址来自服务端配置。桥接与客户端电脑使用 `Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s`，设备 ID 绑定到握手。握手完成后只允许一个固定操作码。没有离线队列或自动重试。桥接冷却 3 秒，电脑端冷却 10 秒。MCP 仍仅提供列举和唤醒。

| 状态码 | 含义 |
| --- | --- |
| 200 / 202 | 模拟通过 / 系统接受了请求 |
| 401 / 403 / 404 | 桥接令牌错误 / 未授权 / 未知设备 |
| 409 / 429 | 系统拒绝 / 请求频繁 |
| 502 | 通道认证失败、电脑离线或状态未知 |

执行 `cargo build --locked --workspace` 和 `python3 scripts/control_smoke.py target/debug/wakey-bridge target/debug/wakey-agent`，测试使用临时配置、回环连接和模拟进程，不执行系统电源操作。
