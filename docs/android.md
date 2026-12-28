# Android 控制端

手机负责发指令，可直接唤醒同网段电脑或连接多个桥接。手机不提供桥接服务，也不运行被控端 Agent。

从 [GitHub Releases](https://github.com/Infinifar/Wakey/releases/latest) 下载 `-release.apk`，支持 Android 12–17（API 31–37）。用 `apksigner verify --print-certs Wakey-0.1.0-release.apk` 核对发布证书 SHA-256 指纹 `68014ff749ec4b796a2522a358ddc71fe787ce1c500053a4df2663dc600b1cbe`。

## 添加设备

<p align="center">
  <img src="images/home-zh.png" width="232" alt="局域网直发，显示目标网卡和广播地址">
  <img src="images/bridge-en.png" width="225" alt="英文版桥接首页，显示所属服务、设备 ID 和 mTLS 认证">
</p>

点击「＋」手动添加，或点「发现」查找局域网公告。设备名称仅在本机显示，可以自定义。保存前请核对网卡和地址。

| 模式 | 设置项 | 填写方法 |
| --- | --- | --- |
| 局域网直发 | 目标 MAC 地址 | 电脑启用网络唤醒的有线网卡 MAC。 |
| 局域网直发 | IPv4 广播地址、UDP 端口 | 按目标网段填写，如 `192.168.1.255` 和 `9`。使用 VPN 时请核对建议值。 |
| 局域网直发 | 设备 IPv4 | 可选。填电脑 IP 才能点「检测」，防火墙可能拦截。 |
| 桥接 | 桥接地址、设备 ID | 如 `https://wake.example.com` 和 `desk`。只填 HTTPS 主机和可选端口，ID 与桥接记录一致。 |
| 桥接 | 桥接令牌 | 首次操作时按提示输入。从桥接的「桥接令牌」或 `bridge.token` 获取，勿放进 URL。 |
| 桥接 | 远程控制 | 需要锁屏、睡眠、重启或关机时开启。先[配对电脑](control.md)，再按提示输入该机的控制密钥。 |
| TLS 认证 | 客户端证书、证书密码 | 启用 mTLS 时导入含私钥的 P12/PFX。证书无密码时留空。 |
| TLS 认证 | 私有 CA | 仅当桥接使用私有 CA 签发的网站证书时，导入签发方的 CA 公钥证书。 |
| TLS 认证 | 仅用客户端证书 | 仅在 [HTTPS 代理](mtls.md)强制验证客户端证书并注入桥接令牌时开启。远程控制仍需提供控制密钥。 |

**切换与状态**　点设备卡或「切换」。直发设备单列，桥接设备按服务地址和端口分组。不同桥接可使用相同 ID。「已发包」只说明唤醒包已发送。桥接模式下「检测」检查桥接服务。

**发现与权限**　「发现」监听 DNS-SD 公告最多 12 秒。未发布服务的设备请手动添加。Android 17 首次发现、直发或连接本地桥接时会申请[本地网络权限](https://developer.android.com/privacy-and-security/local-network-permission)，可在系统应用设置中授权。

## 设置

- **语言**　跟随系统或手动选择 13 种语言之一。Android 13 起同步系统应用语言。
- **图标跟随系统配色**　开启后首页和桌面图标使用系统强调色。启动器的主题图标设置也会影响桌面配色。
- **备份设置**　导出设备参数、认证方式、当前选择、语言和图标配色。JSON 含网络信息，请妥善保存。令牌、控制密钥、证书、私钥和密码不导出。
- **恢复设置**　选择不超过 1 MiB 的可信备份。确认后追加设备并应用备份的选择和偏好，重复导入会产生副本。按需重新输入凭据、导入证书。

令牌和控制密钥仅在当前会话按设备暂存。证书与桥接地址绑定，更换地址时需移除或重新导入证书。

## 源码导航

相对于 `apps/android/app/src/main/java/io/github/infinifar/wakey/` 的路径如下。

| 目录 | 负责内容 |
| --- | --- |
| `core/` | 路由、校验、Magic Packet、HTTPS、mTLS 与状态检测 |
| `data/` | 设备资料编解码、按服务分组、选中状态及会话凭据 |
| `discovery/` | 网络信息、DNS-SD 生命周期和公告解析 |
| `settings/` | 语言、备份格式、文件选择和恢复确认 |
| `ui/` | 首页、图形、选择器和设备编辑 |
| `WakeyActivity.kt` | 主题、权限及页面间操作 |

国际化资源位于 `res/values*/strings.xml`。新增语言时同步更新 `res/xml/locales_config.xml` 和 `settings/Language.kt`，运行 `python3 scripts/check-locales.py` 校验键和占位符。
