# 桥接部署与接口

手机在同一局域网内可[直接唤醒](android.md)。异地使用时，在目标网段的常开设备上选一种桥接即可。可用[飞牛](../deploy/fnos/README.md)、[OpenWrt](../deploy/openwrt/README.md)、[Docker](#docker) 或[电脑](#desktop)。目标电脑睡眠后无法为自己提供桥接。

<a id="settings"></a>
## 设置项速查

示例中，电脑 `desk` 的内网地址是 `192.168.1.20/24`，桥接运行在另一台常开的主机上。

| 设置项 | 在哪里填 | 示例与用途 |
| --- | --- | --- |
| 设备名称 | 手机 | 自定义显示名，如「书房电脑」，仅供识别。 |
| 设备 ID · `id` | 桥接、手机桥接模式、Agent | `desk`，三处一致。同一桥接内唯一，区分大小写，限 1–48 个英文字母、数字、`-` 或 `_`。 |
| 目标 MAC · `mac` | 桥接或手机直发 | `02:AB:CD:EF:01:23`，填待唤醒电脑的有线网卡地址。 |
| 广播地址与 UDP 端口 · `destination` | 桥接或手机直发 | `192.168.1.255:9`，按目标网段的掩码计算，默认端口 9。 |
| 设备 IPv4 | 手机直发，可选 | `192.168.1.20`，仅用于「检测」。 |
| 桥接地址 | 手机桥接模式 | `https://wake.example.com`，指向自备的 [HTTPS 入口](#https-和手机配置)，可带端口，不带路径。 |
| 桥接令牌 · `bridge.token` | 桥接生成或手动配置，手机按提示输入 | 一个桥接共用一个令牌。仅证书模式由代理验证证书并代填令牌。 |
| 监听地址 · `listen` | 被控电脑，仅远程控制 | `192.168.1.20:8788`，Agent 监听的本机内网 IPv4 和 TCP 端口。 |
| 控制地址 · `control` | 桥接，仅远程控制 | 与 Agent 的 `listen` 一致。仅唤醒时界面留空，JSON 省略此字段。 |
| 控制密钥 · `control.key` | 被控电脑生成，控制端输入 | 每台电脑独立，用于验证电源操作请求。不要复用桥接令牌。 |

「桥接在线」表示服务可达。「已发包」表示唤醒包已发送。两者都不能确认目标电脑已开机。

## Docker 与命令行配置

在仓库根目录首次配置时执行。已有配置请勿覆盖。飞牛和桌面图形版可直接在界面添加设备。

```sh
umask 077
cp devices.example.json devices.json
openssl rand -hex 32 > bridge.token
```

按上表填写 `devices.json`。仅唤醒时使用以下格式，远程控制见[配对示例](control.md)。

```json
[
  {"id": "desk", "mac": "02:AB:CD:EF:01:23", "destination": "192.168.1.255:9"}
]
```

| 环境变量 | 默认值 | 说明 |
| --- | --- | --- |
| `WAKEY_LISTEN` | `127.0.0.1:8787` | HTTP 监听地址，建议保持回环 |
| `WAKEY_DEVICES` | `devices.json` | JSON 数组文件，至少一个设备 |
| `WAKEY_TOKEN_FILE` | `bridge.token` | 32 个随机字节编码为 64 个十六进制字符，区分大小写 |
| `WAKEY_PUBLIC_URL` | 空 | 向局域网公布的 HTTPS 地址，留空关闭[自动发现](#discovery)。 |
| `WAKEY_DISCOVERY_INTERFACE` | 空 | 发布公告的可信网卡，如 `eth0`。启用发现时填写。 |

上表为命令行默认值。Docker Compose 将设备清单和令牌只读挂载到 `/etc/wakey/`。`WAKEY_UID` 和 `WAKEY_GID` 指定容器用户，需能读取两个文件。

令牌不能放入 URL、镜像或版本库。配置变更后要重启服务。Docker 使用单文件绑定挂载，替换文件后用 `docker compose up -d --force-recreate` 重新创建容器。

<a id="docker"></a>
## Linux Docker

使用原生 Linux Docker Engine 的 host 网络访问实际广播域。Docker Desktop 或 rootless 网络可能无法广播到物理局域网，遇到这种情况可使用原生程序。下列命令按普通用户拥有配置文件的场景设置容器 UID 和 GID。

```sh
printf 'WAKEY_UID=%s\nWAKEY_GID=%s\n' "$(id -u)" "$(id -g)" > .env
docker compose config -q
docker compose up -d --build
docker compose logs bridge
curl --fail http://127.0.0.1:8787/healthz
```

默认镜像以 `65532:65532` 运行。若由 root 管理，请给该 UID 只读配置和令牌的权限，保留 Compose 默认用户。镜像没有内置令牌、端口映射或 TLS 服务。

## ARM64 与 AMD64

Dockerfile 使用 BuildKit 的构建机架构编译，按目标架构选用 Rust musl 标准库和内置链接器。镜像只包含静态桥接程序，保留非特权用户、HTTP 与 stdio MCP 两种入口。执行下列命令之一在本地生成相应架构镜像。未设置平台的 Compose 默认按宿主机构建。

```sh
docker buildx build --load --platform linux/arm64 -t wakey:local -f deploy/docker/Dockerfile .
docker buildx build --load --platform linux/amd64 -t wakey:local -f deploy/docker/Dockerfile .
```

若使用预构建离线包，可执行 `docker load -i Wakey-0.1.0-docker-linux-arm64.tar.gz` 和 `docker tag wakey:0.1.0-arm64 wakey:local`，AMD64 将两个命令中的 `arm64` 换成 `amd64`。完成设备清单与令牌设置后执行 `docker compose up -d --no-build`。不需要同时加载两个架构。

<a id="desktop"></a>
## 电脑端

- **本机控制（Agent）**　允许其他设备控制这台电脑。填本机 ID 和监听地址，勾选允许的操作。默认只允许锁屏，模拟模式只验证请求。详见[配对步骤](control.md)。
- **唤醒桥接（Bridge）**　为同网段的电脑发包和转发指令。填写目标 ID、MAC 和广播地址。已有常开桥接时，可只运行 Agent。
- **控制面板**　Windows、macOS 可直接唤醒。Linux 面板连接本机桥接，可发起唤醒及已授权的电源操作。

### 桌面启动设置

点击主窗口右上角的滑杆图标进入「设置」。点左上角返回，保留原先的设备选择和未保存的编辑。启动设置与当前运行状态分开，修改启动项不会立即停止正在运行的服务。

| 开关 | 生效时机 |
| --- | --- |
| 登录时打开 Wakey | 该用户登录图形桌面后打开应用。登录前不会启动 Agent。 |
| 启动本机控制 | 下次打开 Wakey 时读取这台电脑的配置和配对密钥，默认只模拟。 |
| 自启时允许真实操作 | 再次确认后，下次打开时允许配对设备执行已勾选的操作，可能导致数据丢失。 |
| 启动唤醒桥接 | 下次打开 Wakey 时用已保存的设备列表启动桥接。已有常开的 NAS 桥接时可关闭。 |

先保存对应服务的配置，再开启服务的启动选项。启动设置写在配置目录的 `startup.json`。修改本机控制配置、更换密钥或关闭本机控制自启后，原有的自动执行授权失效。需要立即停用远程控制时，请停止当前 Agent 并关闭自启。只想唤醒电脑时，无需启用被控电脑的 Agent。

<a id="windows"></a>
### Windows 10/11 x64 与 Windows 11 ARM64

| 设备 | 安装向导 | 免安装 |
| --- | --- | --- |
| Intel / AMD | `Wakey-Windows-x64-Setup.exe` | `Wakey-Windows-x64.exe` |
| Windows 11 ARM | `Wakey-Windows-arm64-Setup.exe` | `Wakey-Windows-arm64.exe` |

安装向导默认跟随系统外观，可切换深浅色和简体中文、繁体中文、英文。安装版和便携版都使用 GDI 绘制，无需 DirectX 12。EXE 未做 Windows 代码签名，请先核对下载来源和校验值。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/windows-setup-dark.png">
  <img src="images/windows-setup.png" width="720" alt="Wakey 单页安装向导，包含安装路径、桌面快捷方式和登录自启选项">
</picture>

| 设置项 | 作用 |
| --- | --- |
| 安装位置 | 默认 `%LOCALAPPDATA%\Programs\Wakey`。配置和密钥与 EXE 同目录，便携版也要放在个人可写的私有目录。 |
| 桌面快捷方式 | 默认关闭。安装版自动创建开始菜单入口。 |
| 登录 Windows 时打开 Wakey | 默认关闭。只负责打开应用，两项后台服务在「设置」中单独启用。移动便携版前先关闭此项。 |

在「唤醒桥接」中点「唤醒」可直接发包。要给手机提供桥接，点「保存并启动」。要让手机控制本机，打开「本机控制」按[配对步骤](control.md)设置。

最小化后服务继续运行。修改服务配置前先停止对应服务，退出应用会停止两项服务。卸载保留配置和密钥，转交电脑前请自行清理。

<p>
  <img src="images/windows-bridge.png" width="49%" alt="Windows 唤醒桥接中的目标网卡、广播地址与控制地址">
  <img src="images/windows-settings.png" width="49%" alt="Windows 登录自启与服务启动选项">
</p>

<details>
<summary>Windows 构建与静默安装</summary>

使用 Rust 1.91.1 MSVC 和 Windows SDK，在 `apps/windows` 中执行 `cargo test --release --locked` 和 `cargo build --release --locked`。[打包脚本](../scripts/package-windows.ps1)将 [Inno Setup](../deploy/desktop/Wakey.iss) 嵌入 [Rust 向导](../apps/windows/src/setup.rs)。静默安装可用 `/SILENT` 或 `/VERYSILENT`。

</details>

<a id="macos"></a>
### macOS 13 及以上

从 [GitHub Releases](https://github.com/Infinifar/Wakey/releases/latest) 下载 ZIP。在「关于本机」查看芯片，Apple Silicon 选 `Wakey-macOS-arm64.zip`，Intel 选 `Wakey-macOS-x64.zip`。解压后将 `Wakey.app` 拖入「应用程序」再打开。CI 仅使用本地临时签名（ad hoc），没有 Apple Developer ID 签名或公证。首次启动可能被 Gatekeeper 拦截。请先确认下载来源及校验值，再按系统的「隐私与安全性」提示处理，或在本机从源码构建。

- **本机控制**　按[配对步骤](control.md)设置，按系统提示授予本地网络、自动化或辅助功能权限。
- **唤醒桥接**　点「唤醒」直接发包。要给手机提供桥接，点「保存并启动」并配置 HTTPS 入口。
- **菜单栏**　⌘W 关闭窗口，服务继续运行。菜单栏电源图标可查看服务状态、唤醒电脑或打开窗口。⌘Q 退出并停止两项服务。
- **登录项**　开启「登录 Mac 时打开 Wakey」后，按提示在「系统设置 → 通用 → 登录项」中允许。
- **配置目录**　点击文件夹按钮打开 `~/Library/Application Support/Wakey/`。请勿分享密钥。

<p>
  <img src="images/macos-computer.png" width="49%" alt="macOS 本机控制权限与模拟模式">
  <img src="images/macos-settings.png" width="49%" alt="macOS 登录项与服务启动选项">
</p>

#### 从源码打包

在安装了 Xcode 和 rustup 的 Mac 上，从仓库根目录执行下列命令。构建单个架构时只需相应的 Rust 目标。

```sh
rustup toolchain install 1.91.1 --profile minimal
rustup target add --toolchain 1.91.1 aarch64-apple-darwin x86_64-apple-darwin
bash scripts/package-macos.sh arm64
bash scripts/package-macos.sh x64
```

默认输出到 `target/packages/`。CI 检查窗口、签名及可执行文件后，将两份 ZIP 附加到对应的 Release。

### 命令行桥接

Linux 和 macOS 的命令行压缩包包含 `wakey-bridge` 与 `wakey-agent`。在私有目录内执行 `wakey-bridge --setup`，按提示生成设备配置和令牌。用 `wakey-bridge --check-config` 校验，再运行 `wakey-bridge` 启动服务。也可按上文手动配置。从源码构建时运行 `cargo build --locked --release -p wakey-bridge`。

Linux 也可按当前用户安装 systemd 服务。以下命令假设已完成本地构建和首次配置。

```sh
install -Dm755 target/release/wakey-bridge ~/.local/bin/wakey-bridge
install -Dm600 devices.json ~/.config/wakey/devices.json
install -Dm600 bridge.token ~/.config/wakey/bridge.token
install -Dm644 deploy/desktop/wakey.service ~/.config/systemd/user/wakey.service
systemctl --user daemon-reload
systemctl --user enable --now wakey
```

用户服务随用户会话启动，注销后可能停止。常开主机还需关闭自动睡眠。

## HTTPS 和手机配置

启用双向认证时请先阅读 [Android mTLS 配置](mtls.md)。下列步骤用于常规 HTTPS 令牌模式。

1. 在桥接主机运行 Caddy 或等效反向代理，参考 [Caddy 配置](../deploy/docker/Caddyfile.example)。将域名换成自己控制且手机能解析的域名，使用设备信任的证书。优先限制在 VPN 内访问。设置入口的访问频率限制，避免记录 `Authorization` 请求头。
2. 在手机「添加设备 → 桥接」中输入名称、`https://wake.example.com` 和 `desk`。地址允许指定端口，不带路径、查询参数或用户信息。
3. 点击「唤醒」，首次按提示粘贴 `bridge.token` 中的令牌。令牌失效时重新输入。清空进程后需再次输入。

## HTTP v1

| 请求 | 权限 | 成功 |
| --- | --- | --- |
| `GET /healthz` | 无 | `200`，纯文本 `ok` |
| `POST /v1/devices/{id}/wake` | `Authorization: Bearer <64 hex digits>` | `204`，无响应体 |
| `POST /v1/devices/{id}/power/{action}` | 桥接令牌 + 请求体中的控制密钥 | `200` 模拟通过，`202` 系统接受请求，见[控制协议](control.md) |

唤醒请求无需请求体，桥接只向配置中的固定目标发一个 102 字节的包。下列测试会向配置的真实网段发送唤醒请求，请仅在自己的设备上运行。

```sh
printf 'Authorization: Bearer %s\n' "$(cat bridge.token)" | \
  curl -i -X POST -H @- http://127.0.0.1:8787/v1/devices/desk/wake
```

业务错误返回 JSON，例如 `{"error":"unknown_device"}`。

| HTTP | 错误码 | 处理 |
| --- | --- | --- |
| 401 | `unauthorized` | 检查令牌、请求头和代理转发配置 |
| 404 | `unknown_device` | 检查 ID 及大小写 |
| 429 | `cooldown` | 同一设备成功发包后需等待 3 秒 |
| 502 | `send_failed` | 检查主机路由、网络权限和 UDP 目的地址 |

`204` 无法证明目标机开机。健康检查只说明桥接进程可响应。

<a id="discovery"></a>
## 局域网自动发现

桥接公告默认关闭。请先配置手机能访问、证书校验可通过的 HTTPS 反向代理，再将以下设置添加到 Docker Compose 的 `.env`。使用 `wakey-bridge` 命令行程序时可设置同名环境变量并重启。网卡名应与运行服务的宿主机一致。

```dotenv
WAKEY_PUBLIC_URL=https://wake.home.arpa:8443
WAKEY_DISCOVERY_INTERFACE=eth0
```

执行 `docker compose up -d --build`。`WAKEY_PUBLIC_URL` 只接受 HTTPS 源地址，不能包含路径、凭据、查询或片段。在选定的可信局域网接口上，每个设备发布一条 `_wakey._tcp.local.` 记录。TXT 含 `v=1`、`origin` 与 `id`。同一网络中的其他成员可以看到地址和设备 ID。只在可信网段启用，切勿选择 WAN。清空 URL 后重建容器即可停用。MCP 进程不发布公告。

手机也会查找 `_workstation._tcp.` 和 `_smb._tcp.`。仅在服务提供合法的 `mac` TXT 字段或工作站名称含 `[MAC]` 后缀时填充 MAC。手动确认目标网卡以及广播地址。mDNS 通常不跨 VLAN，访客隔离、多播过滤、休眠和未发布服务都会导致列表不完整。保留手动录入入口。

Docker 也支持独立的 [MCP stdio 入口](mcp.md)。
