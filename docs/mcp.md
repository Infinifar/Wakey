# Docker MCP 服务

AI 助手可通过本机 MCP 客户端按需启动容器，列出设备或发送唤醒包。此入口不提供关机、重启、睡眠或锁屏功能，也不需要在电脑上运行 Wakey Agent。

使用与目标电脑在同一广播域的 Linux Docker 主机。默认入口运行手机使用的 HTTP 桥接服务，传入 `mcp` 时只处理标准输入输出。两种入口可独立运行。

## 配置一次

1. 参考[部署说明](deployment.md)设置 `devices.json`。建议为 MCP 单独准备一份只包含允许唤醒设备的文件。MCP 不需要 `bridge.token`。
2. 在仓库根目录执行 `docker compose build bridge`，得到 `wakey:local`。也可执行 `docker build -t wakey:local -f deploy/docker/Dockerfile .`。
3. 将 [mcp.example.json](../deploy/docker/mcp.example.json) 的 `wakey` 条目合并到支持 stdio 的 MCP 客户端。将文件路径换成 Docker 主机上的绝对路径，`1000:1000` 换成能读取该文件的非特权 UID 和 GID。使用 `id -u` 和 `id -g` 查看。
4. 在客户端启用该工具，询问“列出可唤醒的设备”。核对返回的 ID，再明确指定设备，例如“唤醒 desk”。

MCP 客户端通过 `docker run --rm -i` 创建一个会话。不要分配 TTY。输入流关闭时进程退出并由 Docker 删除容器。支持延迟启动的客户端可在首次使用时启动。另一些客户端在连接时启动，会一直保持会话。修改设备文件后需重连。MCP 不在网络上开监听端口，也不需要提供桥接令牌。

| 工具 | 输入 | 返回 |
| --- | --- | --- |
| `list_devices` | `{}` | 按字典序排列的设备 ID，不返回 MAC、IP 或凭据 |
| `wake_device` | `{"id":"desk"}` | 发送结果，未知 ID 和冷却期间会报错。发包成功不保证已开机 |

MCP 使用按行分隔的 JSON-RPC 2.0，支持初始化、版本协商、`ping`、`tools/list` 和 `tools/call`，单条消息最多 64 KiB。只接受设备 ID，拒绝自选目标地址、MAC 和其他参数。每个进程内同一设备成功发送后冷却 3 秒。不同进程之间不共享冷却状态。

## 信任边界

只让受信任的本机客户端启动固定命令，建议保留唤醒工具的操作确认。Docker 控制权限很高。不要为了使用这个工具对外暴露 Docker API、挂载 Docker 套接字或向 AI 助手开放任意命令执行。host 网络仅供向物理局域网发包，不能替代访问控制。OpenWrt 和桌面默认构建均不启用 `mcp` 特性。

## 回环测试

`cargo build --locked --features mcp` 后运行 `python3 scripts/mcp_smoke.py target/debug/wakey-bridge`。测试在本机创建临时设备列表，检查初始化、列举、无效输入、通知、限流、EOF 退出和实际 UDP 包内容。
