<p align="center"><strong>简体中文</strong> · <a href="README.en.md" lang="en">English</a></p>

# OpenWrt 与 LuCI

路由器运行**桥接服务**，为手机发送唤醒包或转发电源指令。LuCI 只配置桥接，实际操作从手机发起。被控电脑执行电源指令需要 [Wakey Agent](../../docs/control.md)。服务由 procd 管理，默认禁用，不修改防火墙，不监听 WAN。

| LuCI 设置 | 用途 |
| --- | --- |
| Enable | 配好令牌和至少一台设备后启用桥接。 |
| Advertised HTTPS URL | 向局域网公布手机可访问的 HTTPS 地址。留空关闭发现。 |
| Trusted LAN interface | 发布公告的内网接口，默认 `br-lan`。 |
| Device ID / MAC address | 桥接内唯一的设备 ID 和目标电脑的有线网卡地址。 |
| IPv4 broadcast address / UDP port | 目标网段广播地址，默认 UDP 端口 9。 |
| Control address | 仅远程控制需要，填写 Agent 监听地址，如 `192.168.1.20:8788`。 |

## LuCI 主题

在「服务 → Wakey」添加设备并保存应用。页面跟随 [Argon](https://github.com/jerrykuku/luci-theme-argon) 的明暗模式和强调色，也支持 Bootstrap 原生控件。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/luci-argon-dark.png">
  <img src="../../docs/images/luci-argon-light.png" width="820" alt="Argon 主题下的 LuCI 桥接设置和设备列表">
</picture>

截图使用 OpenWrt 24.10.4 的 LuCI 静态资源、Argon 3.2.3 样式和模拟 UCI 配置。实际菜单取决于路由器上安装的应用。

## ARM64 安装包

用 `opkg print-architecture` 确认路由器接受的架构，按输出匹配 IPK 文件名。OpenWrt 24.10.4 的参考构建如下。不要使用强制架构安装。其他固件或 APK 包管理器应使用对应 SDK 重新打包。

| IPK 后缀 | SDK 目标示例 |
| --- | --- |
| `aarch64_generic` | `armsr/armv8`、`rockchip/armv8` |
| `aarch64_cortex-a53` | `mediatek/filogic` |
| `aarch64_cortex-a72` | `bcm27xx/bcm2711` |
| `aarch64_cortex-a76` | `bcm27xx/bcm2712` |

在安装了 SDK 构建依赖、Python 3.11+、zstd 及 Rust 的 x86_64 Linux 主机执行下列命令。脚本从 OpenWrt 官方源获取 SDK，校验 SHA-256，在临时目录编译、检查包内 ELF 架构并输出至 `target/ipk/`。路由器只运行桥接程序，控制代理安装在电脑端。

```sh
rustup target add aarch64-unknown-linux-musl
python3 scripts/package-openwrt.py mediatek/filogic
```

## 制作 x86_64 IPK

在 Linux 安装 OpenWrt SDK 所需的构建工具，解压与固件匹配的 SDK。从仓库根目录执行，确保 SDK 中没有同名的本地定制包。

```sh
umask 022
SDK=/path/to/openwrt-sdk
rustup target add x86_64-unknown-linux-musl
cargo build --release --locked -p wakey-bridge --target x86_64-unknown-linux-musl
cp -R deploy/openwrt/wakey "$SDK/package/"
install -m755 target/x86_64-unknown-linux-musl/release/wakey-bridge \
  "$SDK/package/wakey/files/wakey-bridge"
cd "$SDK"
make defconfig
make package/wakey/compile V=s
find bin -name 'wakey*.ipk'
```

Makefile 打包已经编译好的程序。CPU 架构、ABI 和 SDK 必须一致。ARM 或 MIPS 需要不同的 Rust 目标和工具链，不能使用 x86_64 的 IPK。精简 SDK 可能提示缺少 `jshn` 的构建定义，该包是运行时依赖，在目标路由器上需要可用的 `jshn` 和 `/usr/share/libubox/jshn.sh`。

## 首次启用

将 IPK 复制到路由器的 `/tmp`。以管理员在路由器执行安装，确认已生成专用的 `wakey` 用户和组。生成令牌需要 `openssl` 命令，也可以在可信电脑上生成后安全传入。已有密钥时不要覆盖。

```sh
opkg install /tmp/wakey_0.1.0-r1_x86_64.ipk
umask 077
openssl rand -hex 32 > /etc/wakey.token
chown root:wakey /etc/wakey.token
chmod 640 /etc/wakey.token
/etc/init.d/wakey enable
```

进入 LuCI 的「服务 → Wakey」，将示例 MAC、广播地址和设备 ID 改为本机网络的值，再启用并保存应用。若菜单尚未出现，重启 rpcd 并重新登录 LuCI。也可直接操作 UCI。

```sh
uci set wakey.@device[0].id='desk'
uci set wakey.@device[0].mac='02:AB:CD:EF:01:23'
uci set wakey.@device[0].broadcast='192.168.1.255'
uci set wakey.@device[0].port='9'
uci set wakey.main.enabled='1'
uci commit wakey
/etc/init.d/wakey restart
wget -qO- http://127.0.0.1:8787/healthz
logread -e wakey
```

启用后，procd 将 UCI 设备列表写入 `/var/run/wakey.json`，以 `wakey` 身份运行桥接。若配置了重复 ID 或非法地址，程序会拒绝启动。令牌变更后需要重启服务。LuCI 不展示令牌。固件升级备份可能包含 `/etc/wakey.token`，请保护备份。

按[HTTPS 配置](../../docs/deployment.md#https-和手机配置)在路由器本机部署反向代理，避免占用 LuCI 的管理端口。可以为桥接选择独立域名和独立 TLS 端口。

## 可选的局域网发现

LuCI 中填写对手机可用的 HTTPS 地址和可信接口（通常为 `br-lan`），或在 UCI 的 `config bridge 'main'` 段设置 `option public_url 'https://wake.home.arpa'` 和 `option discovery_interface 'br-lan'`。保存后重启服务。地址留空即关闭。详情见[发现协议](../../docs/deployment.md#discovery)。OpenWrt 默认构建不包含 MCP。
