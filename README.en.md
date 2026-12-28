<p align="center"><a href="README.md" lang="zh-CN">简体中文</a> · <strong>English</strong></p>

<h1 align="center">
  <a href="docs/images/launcher.png"><img src="docs/images/launcher.png" width="80" alt="Wakey’s winking power button"></a><br>
  Wakey
</h1>

<p align="center">Wake a computer from Android, your NAS or another computer. Enable Wakey Agent on the target computer to lock, sleep, restart or shut it down.</p>

<p align="center">
  <a href="https://github.com/Infinifar/Wakey/releases/latest"><strong>Download</strong></a> ·
  <a href="docs/android.md">Android guide</a> ·
  <a href="docs/deployment.md">Set up a bridge</a> ·
  <a href="docs/control.md">Pair a computer</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/power-en-dark.png">
    <img src="docs/images/power-en-light.png" width="162" alt="Android dashboard showing the selected bridge and four power controls">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/windows-computer-en-dark.png">
    <img src="docs/images/windows-computer-en-light.png" width="608" alt="Windows permissions for remote actions, with test mode enabled">
  </picture>
</p>

<details>
<summary>More screenshots · Local wake, Windows setup, macOS, Linux, fnOS, and OpenWrt</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/home-en-dark.png">
    <img src="docs/images/home-en-light.png" width="188" alt="Local Wake-on-LAN on Android with the broadcast address and MAC address">
  </picture>
  <img src="docs/images/windows-setup-en.png" width="582" alt="Windows setup with install location, desktop shortcut, and sign-in options">
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/macos-computer.png">
    <img src="docs/images/macos-bridge.png" width="389" alt="Wakey for macOS with local controls and a wake bridge">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/omarchy-en-night.png">
    <img src="docs/images/omarchy-en-latte.png" width="381" alt="Omarchy panel on Linux showing the device list and Wake-on-LAN settings">
  </picture>
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/fnos-dark.png">
    <img src="docs/images/fnos-light.png" width="312" alt="fnOS dashboard with computers recently seen on the network">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/luci-argon-dark.png">
    <img src="docs/images/luci-argon-light.png" width="458" alt="OpenWrt bridge settings in LuCI with the Argon theme">
  </picture>
</p>

Screenshots use sample devices and network settings. The macOS and fnOS screenshots show the Chinese interface.

</details>

## Roles and downloads

A **controller** sends a request. A **bridge** broadcasts a wake packet on the target network or forwards a power command. **Wakey Agent** runs on the target computer and executes only the actions you allow.

| Platform | Role | Download and setup |
| --- | --- | --- |
| [Android 12–17](docs/android.md) | Controller only. Wake directly on the LAN or connect to multiple bridges. | [Signed APK for v0.1.0](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/Wakey-0.1.0-release.apk) |
| [fnOS](deploy/fnos/README.en.md) | Bridge and web controller. Manage devices and wake them in the dashboard. Android can send power commands through the NAS to paired computers. | Signed FPK [AMD64](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/wakey-fnos-amd64-0.1.0.fpk) / [ARM64](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/wakey-fnos-arm64-0.1.0.fpk) |
| [Docker](docs/deployment.md#docker) | Headless bridge. The separate [MCP entry point](docs/mcp.md) can only list and wake devices. | AMD64 / ARM64 · Docker Compose |
| [OpenWrt](deploy/openwrt/README.en.md) | Router bridge. LuCI handles configuration only. | IPK for your router architecture |
| [Windows](docs/deployment.md#windows) | Direct wake, optional bridge and local Agent. Start each service independently. | Installer [x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64-Setup.exe) / [ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64-Setup.exe) · Portable [x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64.exe) / [ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64.exe) |
| [macOS 13+](docs/deployment.md#macos) | Direct wake, optional bridge and local Agent. Runs in the menu bar. | [Apple silicon](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-macOS-arm64.zip) / [Intel](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-macOS-x64.zip) |
| [Linux](docs/linux.md) | The panel wakes and controls computers through its local bridge. It can also start a local Agent. | AppImage, DEB, [Arch / Omarchy](docs/omarchy.md) |

## What to configure

- **Wake on the same LAN.** Enable Wake-on-LAN in the target’s firmware and network adapter. In Android’s local mode or the fnOS dashboard, select the wired MAC address and subnet broadcast address. The default UDP port is 9. No Agent is required.
- **Wake from another network.** Run one bridge on an always-on host on the target subnet. Provide an HTTPS endpoint, then enter its URL, device ID and bridge token on Android. An fnOS bridge is sufficient on its own.
- **Control a running computer.** Start Wakey Agent on that computer. Match the device ID and enter its listening address in the bridge’s `control` field. Enable remote control on Android and enter the computer’s control key. Test **Lock** in simulation first.

[Settings reference](docs/deployment.md#settings) · [Android settings](docs/android.md) · [Pairing](docs/control.md) · [Mutual TLS](docs/mtls.md)

[All downloads and checksums](https://github.com/Infinifar/Wakey/releases/latest) · [Architecture](docs/architecture.md) · [Development](docs/development.md) · [MIT license](LICENSE)
