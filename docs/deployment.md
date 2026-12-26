# 桥接部署与接口

先确定一台常在线、能向目标电脑所在网段广播的主机。Docker 和电脑版使用同一份配置。飞牛 NAS 用户可直接查看 [fnOS 原生包指南](../deploy/fnos/README.md)，路由器用户可直接查看 [OpenWrt 指南](../deploy/openwrt/README.md)。

## 准备设备和令牌

在仓库根目录操作。以下命令用于首次配置，已有文件时请先备份，令牌更换后需更新手机端或代理端的令牌。

```sh
umask 077
cp devices.example.json devices.json
openssl rand -hex 32 > bridge.token
```

编辑 `devices.json`。每个 ID 需唯一，允许 1–48 个英文字母、数字、下划线或短横线。`destination` 是桥接主机向局域网发包的 IPv4 地址和端口。示例地址用于 `192.168.1.0/24`，请按实际子网替换。

```json
[
  {"id": "desk", "mac": "02:AB:CD:EF:01:23", "destination": "192.168.1.255:9"}
]
```

| 环境变量 | 默认值 | 说明 |
| --- | --- | --- |
| `WAKEY_LISTEN` | `127.0.0.1:8787` | HTTP 监听地址，建议保持回环 |
| `WAKEY_DEVICES` | `devices.json` | JSON 数组文件，至少一个设备 |
| `WAKEY_TOKEN_FILE` | `bridge.token` | 内容为 32 个随机字节的十六进制文本，长度 64，区分大小写 |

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

若使用预构建离线包，可执行 `docker load -i Wakey-0.6.0-docker-linux-arm64.tar.gz` 和 `docker tag wakey:0.6.0-arm64 wakey:local`，AMD64 将两个命令中的 `arm64` 换成 `amd64`。完成设备清单与令牌设置后执行 `docker compose up -d --no-build`。不需要同时加载两个架构。

<a id="desktop"></a>
## 电脑端

Windows 提供安装版和便携版，macOS 提供原生应用，Linux 提供 Qt Quick 面板。各平台保留命令行常驻程序。直接使用命令行预编译程序时，将程序与 `devices.json`、`bridge.token` 放在同一目录，在该目录启动即可。需要从源代码构建时安装 Rust 并执行 `cargo build --locked --release -p wakey-bridge`。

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

双击安装包，在同一页选择安装位置、桌面快捷方式和登录自启。向导默认跟随 Windows 外观，点击右上角的太阳或月亮可以切换深浅色。点击语言按钮可切换简体中文、繁体中文和英文。未安装中文字体的系统会使用英文。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/windows-setup-dark.png">
  <img src="images/windows-setup.png" width="720" alt="Wakey 单页安装向导，包含安装路径、桌面快捷方式和登录自启选项">
</picture>

[查看浅色向导](images/windows-setup.png) · [查看深色向导](images/windows-setup-dark.png)

默认安装到当前用户的 `%LOCALAPPDATA%\Programs\Wakey` 并创建开始菜单快捷方式。首次安装默认不创建桌面快捷方式，也不开启登录自启。启用「登录 Windows 时打开 Wakey」只会打开应用。本机控制和唤醒桥接的自动启动需在应用右上角的「设置」中单独配置。

升级时向导会读取上次的安装目录，保留已有的登录项。卸载只移除本安装注册的登录项，保留配置和密钥。转交电脑前请自行清理这些文件。便携版需放在个人可写的私有目录。两个版本共用当前用户的登录项，移动便携版 EXE 前请先关闭登录自启。

两种版本都使用 Windows GDI 和 CPU 绘制，无需 DirectX 12。当前安装包没有 Windows 代码签名，系统可能提示发布者未知。请核对下载来源与文件校验值。

1. **本机控制** 选择设备 ID，检查自动建议的网卡地址和端口。使用 VPN 或多网卡时，确认填写实际的局域网 IP。「允许手机对本机执行」下的四个按钮用于勾选权限，默认只勾选锁屏。保持模拟模式开启，点击左侧花形按钮「保存并启动」，将控制密钥复制到手机，按[配对指南](control.md)配置桥接。测试通过后停止模拟，取消模拟模式，重新启动并确认才能执行真实操作。
2. **唤醒桥接** 填写设备 ID、目标 MAC 和网段广播地址，需要控制时再填写被控电脑的 IP 和端口。可添加多台设备。点击左侧花形按钮「唤醒」即可直接发包，无需启动桥接。右下角的「保存并启动」会在 `127.0.0.1:8787` 开启桥接。手机使用你自行提供的 HTTPS 地址和独立的桥接令牌。
3. 右上角的太阳或月亮按钮可在本次运行中切换深浅主题。文件夹按钮可打开 EXE 所在的配置目录。
4. 可以同时运行两项服务。运行时先停止对应服务再修改配置。最小化保持运行，退出程序停止两项服务。未单独授权自启时，每次重新打开都需确认真实操作。

<p>
  <img src="images/windows-bridge.png" width="49%" alt="Windows 唤醒桥接中的目标网卡、广播地址与控制地址">
  <img src="images/windows-settings.png" width="49%" alt="Windows 登录自启与服务启动选项">
</p>

**迁移旧版**　先关闭旧进程。把新版 EXE 放入原配置目录，可继续使用 `agent.json`、`control.key`、`devices.json` 和 `bridge.token`。首次保存时只生成缺少的密钥。不要在共享文件夹或同步盘里保存这些文件。不要把程序所在目录整体发给别人。

从 Windows 源码构建时使用 Rust 1.91.1 MSVC 和 Windows SDK。在 `apps/windows` 中执行 `cargo test --release --locked` 和 `cargo build --release --locked`，将生成的 `target/release/wakey-desktop.exe` 重命名为 `Wakey.exe` 即可。图形版有独立的 Cargo 工作区，Docker 和路由器构建无需安装图形依赖。

#### Windows 发布文件

[CI](https://github.com/Infinifar/Wakey/actions/workflows/ci.yml) 通过 [打包脚本](../scripts/package-windows.ps1) 把 [Inno Setup 安装引擎](../deploy/desktop/Wakey.iss) 嵌入 [Rust 向导](../apps/windows/src/setup.rs)。安装包可独立运行，支持 Inno Setup 的 `/SILENT` 和 `/VERYSILENT` 参数。两种架构都会测试深浅色渲染、中文路径、文件一致性、快捷方式、登录项、覆盖升级与卸载。GitHub 发布事件触发构建后，工作流会将四份 EXE 附加到对应版本，保留已有同名附件。使用默认 `GITHUB_TOKEN` 创建 Release 时需由发布流程直接上传。

#### 旧版和命令行用法

原 v0.4.0 ZIP 里的两个 EXE 为控制台程序。直接双击时，Agent 缺少模式参数，Bridge 在没有配置时也会退出。旧版请在 PowerShell 中切换到解压目录，再按下方步骤启动桥接，或按[配对指南](control.md)启动 Agent。若旧版提示缺少 VCRUNTIME140.dll，请从微软安装匹配架构的 Visual C++ 运行库。新版 CI 已静态链接该运行库。

以下手动配置命令在仓库根目录的 PowerShell 中执行。生成令牌后请限制文件访问权限，手动编辑设备信息再启动。使用已编译的独立程序时将最后一行改成 `.\wakey-bridge.exe`。

```powershell
Copy-Item devices.example.json devices.json
$bytes = New-Object byte[] 32
$rng = [Security.Cryptography.RandomNumberGenerator]::Create()
$rng.GetBytes($bytes)
$rng.Dispose()
$token = [BitConverter]::ToString($bytes).Replace('-', '').ToLowerInvariant()
Set-Content -Path bridge.token -Value $token -Encoding ASCII
notepad.exe devices.json
.\target\release\wakey-bridge.exe
```

若通过任务计划程序登录时启动，需将「起始于」设为配置目录，运行账户需可读这两个文件。

<a id="macos"></a>
### macOS 13 及以上

从 [GitHub Releases](https://github.com/Infinifar/Wakey/releases/latest) 下载 ZIP。在「关于本机」查看芯片，Apple Silicon 选 `Wakey-macOS-arm64.zip`，Intel 选 `Wakey-macOS-x64.zip`。解压后将 `Wakey.app` 拖入「应用程序」再打开。CI 仅使用本地临时签名（ad hoc），没有 Apple Developer ID 签名或公证。首次启动可能被 Gatekeeper 拦截。请先确认下载来源及校验值，再按系统的「隐私与安全性」提示处理，或在本机从源码构建。

- **本机控制**　填写设备 ID、局域网 IP 和端口，选择权限后点花形按钮。默认只勾选锁屏，启动时只模拟操作。按[配对指南](control.md)在手机上测试，再停止服务，关闭模拟模式并确认启动。macOS 可能请求本地网络、自动化及辅助功能权限。
- **唤醒桥接**　添加电脑，填写 MAC 和广播地址。点击「唤醒」可直接发包。要让手机连接，点右下角「保存并启动」，服务只监听 `127.0.0.1:8787`。自行配置手机可访问的 HTTPS 入口。桥接令牌与控制密钥分开生成。
- **菜单栏**　红色关闭按钮和 ⌘W 只关闭窗口。点击菜单栏的电源图标可查看两项服务的状态、唤醒设备或重新打开窗口。选择「退出 Wakey」或按 ⌘Q 才会停止两项服务。电脑睡眠时如需从外部唤醒它，请把桥接部署在另一台常开的设备上。
- **登录时启动**　点击右上角的设置图标，勾选「登录 Mac 时打开 Wakey」。若系统需要确认，请打开「系统设置 → 通用 → 登录项」允许 Wakey。保存配置后，可以分别选择启动时开启桥接和本机控制。登录项是否生效以系统设置为准。
- **配置与升级**　文件保存在 `~/Library/Application Support/Wakey/`，右上角文件夹按钮可直接打开。替换应用保留配置。从命令行版迁移时，先退出旧进程，再把已有的 `agent.json`、`control.key`、`devices.json` 和 `bridge.token` 移到这个私有目录。不要分享密钥文件。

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

默认输出到 `target/packages/`。CI 分别在两种架构上检查窗口、签名和可执行文件，发布新的 GitHub Release 时会在检查通过后附加两份 ZIP。旧版 Release 的附件保持不变。

### Linux 与 macOS 命令行版

Linux 预编译包内的 `bin/` 含桥接与可选的电脑控制代理，支持 ARM64 和 AMD64。需要桌面界面时参见 [Omarchy 4.6 安装说明](omarchy.md)。macOS 命令行包分别为 `wakey-macos-arm64.tar.gz` 和 `wakey-macos-x64.tar.gz`。远程控制需另行[配对并授权](control.md)。

```sh
./target/release/wakey-bridge
```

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

POST 不需要请求体。只向本地配置中的固定目标发一个 102 字节的包。下列测试会向配置的真实网段发送唤醒请求，请仅在自己的设备上运行。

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

桥接公告默认关闭。请先配置手机能访问、证书校验可通过的 HTTPS 反向代理，再将以下设置添加到 Docker Compose 的 `.env`。电脑端可设置同名环境变量并重启进程。网卡名应与运行服务的宿主机一致。

```dotenv
WAKEY_PUBLIC_URL=https://wake.home.arpa:8443
WAKEY_DISCOVERY_INTERFACE=eth0
```

执行 `docker compose up -d --build`。`WAKEY_PUBLIC_URL` 只接受 HTTPS 源地址，不能包含路径、凭据、查询或片段。在选定的可信局域网接口上，每个设备发布一条 `_wakey._tcp.local.` 记录。TXT 含 `v=1`、`origin` 与 `id`。同一网络中的其他成员可以看到地址和设备 ID。只在可信网段启用，切勿选择 WAN。清空 URL 后重建容器即可停用。MCP 进程不发布公告。

手机也会查找 `_workstation._tcp.` 和 `_smb._tcp.`。仅在服务提供合法的 `mac` TXT 字段或工作站名称含 `[MAC]` 后缀时填充 MAC。手动确认目标网卡以及广播地址。mDNS 通常不跨 VLAN，访客隔离、多播过滤、休眠和未发布服务都会导致列表不完整。保留手动录入入口。

Docker 也支持独立的 [MCP stdio 入口](mcp.md)。
