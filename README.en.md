<p align="center"><a href="README.md" lang="zh-CN">简体中文</a> · <strong>English</strong></p>

<h1 align="center">
  <a href="docs/images/launcher.png"><img src="docs/images/launcher.png" width="80" alt="Wakey’s winking power button"></a><br>
  Wakey
</h1>

<p align="center">Wake your computer from your phone, at home or away. With Wakey Agent, you can also lock it, put it to sleep, restart it, or shut it down.</p>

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

## Quick start

- **Wake a computer on your network.** Enable Wake-on-LAN in the computer’s firmware and network adapter settings. Connect your Android phone to the same LAN. Tap **Discover** to find a device, or tap **+** and enter its MAC and broadcast addresses. Save the device and tap **Wake**. No bridge is required.
- **Wake a computer remotely.** [Run a bridge](docs/deployment.md) on an always-on NAS, router, or another computer on the target subnet. On your phone, choose **Bridge** and enter its HTTPS URL, device ID, and token. You can also use [mutual TLS](docs/mtls.md).
- **Control a running computer.** Start Wakey Agent on the target computer and choose which actions to allow. [Pair it with your bridge and phone](docs/control.md), then try **Lock** in test mode before enabling real actions.

**Packet sent** means Wakey sent the request. To check whether the computer responds, enter its IP address in **Local network** mode and tap **Check**. In **Bridge** mode, this checks only the bridge.

## Downloads and setup

| Platform | Packages and guides |
| --- | --- |
| [Android 12–17](docs/android.md) | [Signed APK for v0.1.0](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/Wakey-0.1.0-release.apk) · Group devices by bridge, back up settings, and choose from 13 languages. |
| [Windows](docs/deployment.md#windows) | Installer [x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64-Setup.exe) / [ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64-Setup.exe) · Portable [x64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-x64.exe) / [ARM64](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-Windows-arm64.exe) |
| [macOS 13+](docs/deployment.md#macos) | [Apple silicon](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-macOS-arm64.zip) / [Intel](https://github.com/Infinifar/Wakey/releases/latest/download/Wakey-macOS-x64.zip) · Runs in the menu bar. |
| [Linux](docs/linux.md) | AMD64 / ARM64 · AppImage, DEB, Arch packages, and AUR build files · [Omarchy installation and AUR](docs/omarchy.md) |
| [Docker](docs/deployment.md#docker) | AMD64 / ARM64 · Deploy with Docker Compose or let an AI agent [wake a device via MCP](docs/mcp.md). |
| [fnOS](deploy/fnos/README.en.md) | AMD64 / ARM64 · Select a device to fill in its MAC and broadcast addresses. Signed FPKs for [AMD64](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/wakey-fnos-amd64-0.1.0.fpk) / [ARM64](https://github.com/Infinifar/Wakey/releases/download/v0.1.0/wakey-fnos-arm64-0.1.0.fpk). |
| [OpenWrt](deploy/openwrt/README.en.md) | Choose the IPK for your router’s architecture. LuCI supports Argon’s light and dark themes. |

The fnOS and OpenWrt guides are available in English. Other guides are in Simplified Chinese.

[All downloads and checksums](https://github.com/Infinifar/Wakey/releases/latest) · [Architecture](docs/architecture.md) · [Development](docs/development.md) · [MIT license](LICENSE)
