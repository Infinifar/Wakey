<p align="center"><a href="README.md" lang="zh-CN">简体中文</a> · <strong>English</strong></p>

# Wakey for fnOS

Wakey runs on **fnOS 1.1.3100 or later** without Docker. The NAS hosts two components.

- **Web controller.** Administrators can manage devices, wake a computer and rotate the bridge token. Local wake needs no phone, Agent or separate HTTPS endpoint.
- **Bridge service.** The NAS sends wake packets on the local network. Android can also request lock, sleep, restart or shutdown. The NAS forwards these requests to [Wakey Agent](../../docs/control.md) on the target computer.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/fnos-dark.png">
  <img src="../../docs/images/fnos-light.png" width="720" alt="Wakey on fnOS showing saved computers, network settings, and devices recently seen by the NAS">
</picture>

## Install and add a computer

1. Choose `amd64` for 64-bit Intel or AMD hardware, or `arm64` for 64-bit ARM. In App Center, select **Manual install** (手动安装), choose the FPK, and start Wakey. Verify the source and checksum first. Files marked `unsigned` are test builds and may trigger a warning.
2. Open Wakey as an administrator. In **LAN devices** (局域网设备), identify the computer by its IP, MAC, and NAS interface. Click **Select** (选择). Check the suggested device ID, wired adapter MAC, and broadcast address before saving. The default UDP port is 9.
3. Select a saved computer or use **Switch** (切换). Check the network details, then click **Wake** (唤醒). The bridge indicator reports communication with the NAS. A successful send does not confirm that the computer has started. Use **Edit** (编辑) to change or remove a device.
4. For remote power controls, run [Wakey Agent](../../docs/control.md) on the computer. Enter its LAN address and port under **Broadcast address and remote control** (广播地址与远程控制). The phone also needs the computer’s control key. Leave the control address blank for wake only.

The interface is in Chinese and follows your system theme. The sun or moon icon changes the theme for the current page. On narrow screens, scroll the device list horizontally.

## If the computer is missing

The NAS reads recent IPv4 neighbors from `/proc/net/arp` and matches them to private subnets and interfaces. Entries can be stale and can include routers. This list is not a live scan.

Have the computer access the NAS over Ethernet, then click **Discover** (发现) or **Refresh** (刷新). If it is still missing, click **+** or **Add device** (添加设备). Manual entries default to `255.255.255.255:9`. For a NAS with several network interfaces, specify the correct subnet broadcast address, such as `192.168.1.255:9` for `192.168.1.0/24`. The NAS must be able to broadcast to the target network.

## Connect Android

- **Admin dashboard.** The [fnOS gateway](https://developer.fnnas.com/docs/core-concepts/gateway-registration/) serves `/app/wakey` through a dedicated Unix socket. Only administrators have access.
- **Phone API.** Provide your own HTTPS endpoint for `127.0.0.1:8787` on the NAS. Keep this HTTP port off the public internet. Use the HTTPS origin without the dashboard path.
- **Bridge token.** Generated on first start. Use **Bridge token** (桥接令牌) to view, copy or rotate it. After rotation, update every phone.
- **Android.** Select **Add device → Bridge**. Enter the HTTPS origin and matching device ID, then provide the token when prompted. For power actions, enable remote control and enter the target computer’s separate control key.

If startup fails, check `$TRIM_PKGVAR/bridge.log`, port availability, the configuration format and socket permissions.

## Build and test

Use Linux, Rust 1.91.1, Python 3.12, ImageMagick, and [fnpack 1.3.4](https://developer.fnnas.com/docs/cli/fnpack/). Put fnpack on your PATH or pass `--fnpack /path/to/fnpack`. The script reads the version from the fnOS manifest, checks the ELF architecture and fnOS feature, and generates the desktop icons. Run these commands from the repository root.

```sh
rustup target add --toolchain 1.91.1 x86_64-unknown-linux-musl aarch64-unknown-linux-musl
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
cargo +1.91.1 build --locked --release -p wakey-bridge --features fnos --target x86_64-unknown-linux-musl --target aarch64-unknown-linux-musl
python3 scripts/package-fnos.py amd64 target/x86_64-unknown-linux-musl/release/wakey-bridge target/packages --nosign
python3 scripts/package-fnos.py arm64 target/aarch64-unknown-linux-musl/release/wakey-bridge target/packages --nosign
```

For a matching CPU, run `python3 scripts/fnos_smoke.py path/to/package.fpk` on a Linux test host. Only test packages you built yourself. This executes package scripts and temporarily uses port 8787 on loopback. With Python Playwright and Chromium installed, run `python3 scripts/fnos_ui_smoke.py` to check the interface against sample data without contacting a NAS or waking a computer.

You can also download and extract `fnos-test-linux-amd64` or `fnos-test-linux-arm64` from a successful [CI run](https://github.com/Infinifar/Wakey/actions/workflows/ci.yml). Unsigned FPKs are for local testing only and are excluded from release assets.

## Sign for distribution

The [fnOS workflow](https://github.com/Infinifar/Wakey/actions/workflows/fnos.yml) builds, verifies, and tests the signed packages on AMD64 and ARM64 runners. Run it manually on `main` or push changes to the signing workflow or packaging scripts on `main` to get Actions artifacts. When a GitHub Release tag matches the manifest version (for example, `v0.1.0`), the workflow attaches both FPKs and SHA-256 checksums after both architectures pass. App Center submission is separate.

Set the repository Actions secrets `FNOS_PRIVATE_KEY` and `FNOS_CERTIFICATE` to the full PEM text of the private key and certificate. The certificate can also be Base64-encoded PEM or DER. Use the issued `developer.crt` file contents. A CSR or filename will fail validation. The signing step removes the temporary private key on exit. Missing credentials fail the build. To verify the signature and file digests locally, run `python3 scripts/verify-fnos.py path/to/package.fpk --cert /secure/developer.crt` with Python cryptography installed. The fnOS platform checks account ownership and revocation.

After developer verification, upload `developer.csr` under certificate management in the [Developer Center](https://developer.fnnas.com/console). Download the issued `developer.crt` and use it with the private key that generated the CSR. Upload only the CSR. Keep the private key outside the source and packaging directories.

For each architecture, replace `--nosign` in the packaging command with `--key /secure/developer.key --cert /secure/developer.crt`. Alternatively, [import the certificate](https://developer.fnnas.com/docs/quick-started/app-signing/) and omit all three options. Follow the [official test procedure](https://developer.fnnas.com/docs/quick-started/test-application/) on the target fnOS system before submitting a signed build.
