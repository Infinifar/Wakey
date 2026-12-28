<p align="center"><a href="README.md" lang="zh-CN">简体中文</a> · <strong>English</strong></p>

# Wakey for OpenWrt and LuCI

OpenWrt runs the **bridge service**. LuCI configures it. Android initiates wake or power requests, and [Wakey Agent](../../docs/control.md) executes authorized power actions on the computer. The procd service starts disabled, leaves the firewall unchanged and does not listen on WAN.

| LuCI field | Purpose |
| --- | --- |
| Enable | Start the bridge after configuring its token and at least one device. |
| Advertised HTTPS URL | Phone-facing URL for LAN announcements. Leave blank to disable discovery. |
| Trusted LAN interface | Interface for announcements, usually `br-lan`. |
| Device ID / MAC address | A unique ID on this bridge and the target’s wired MAC address. |
| IPv4 broadcast address / UDP port | Target subnet broadcast address and wake port, usually 9. |
| Control address | Optional Agent endpoint such as `192.168.1.20:8788`. Leave blank for wake only. |

## LuCI themes

Open **Services → Wakey**, add your devices, and select **Save & Apply**. The page follows [Argon](https://github.com/jerrykuku/luci-theme-argon) light and dark modes and accent colors. It also supports Bootstrap’s native controls.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/images/luci-argon-dark.png">
  <img src="../../docs/images/luci-argon-light.png" width="820" alt="Bridge settings and device list in LuCI with the Argon theme">
</picture>

The screenshots use LuCI assets from OpenWrt 24.10.4, Argon 3.2.3, and sample UCI data. Your menus depend on the installed packages.

## ARM64 packages

Run `opkg print-architecture` on the router and match its output to the IPK filename. These builds target OpenWrt 24.10.4. Never force an architecture mismatch. For other firmware or the APK package manager, rebuild with the matching SDK.

| IPK suffix | Example SDK targets |
| --- | --- |
| `aarch64_generic` | `armsr/armv8`, `rockchip/armv8` |
| `aarch64_cortex-a53` | `mediatek/filogic` |
| `aarch64_cortex-a72` | `bcm27xx/bcm2711` |
| `aarch64_cortex-a76` | `bcm27xx/bcm2712` |

Run the following on an x86_64 Linux host with the OpenWrt SDK build dependencies, Python 3.11+, zstd, and Rust. The script downloads the official SDK, verifies its SHA-256 digest, builds in a temporary directory, checks the packaged ELF architecture, and writes the IPK to `target/ipk/`. The router runs the bridge. Install Wakey Agent on the computer you want to control.

```sh
rustup target add aarch64-unknown-linux-musl
python3 scripts/package-openwrt.py mediatek/filogic
```

## Build an x86_64 IPK

Install the OpenWrt SDK prerequisites on Linux and unpack the SDK for your firmware. Start in the repository root. Check that the SDK has no existing custom package named `wakey`.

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

The Makefile packages a prebuilt binary. Match the CPU architecture, ABI, and SDK. ARM and MIPS require their own Rust targets and toolchains. Some minimal SDKs warn about a missing build definition for `jshn`. The router needs both `jshn` and `/usr/share/libubox/jshn.sh` at runtime.

## First launch

Copy the matching IPK to `/tmp` on the router. Run the install command as an administrator, substituting your package filename, then verify that the `wakey` user and group exist. Generate a token with OpenSSL on the router or transfer one securely from a trusted computer. **Skip token generation if you already have a token.**

```sh
opkg install /tmp/wakey_0.1.0-r1_x86_64.ipk
umask 077
openssl rand -hex 32 > /etc/wakey.token
chown root:wakey /etc/wakey.token
chmod 640 /etc/wakey.token
/etc/init.d/wakey enable
```

In **Services → Wakey**, replace the sample MAC, broadcast address, and device ID. Enable the bridge and select **Save & Apply**. If the menu is missing, restart rpcd and sign back in to LuCI. You can also configure the bridge with UCI.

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

When enabled, procd writes the UCI device list to `/var/run/wakey.json` and runs the bridge as `wakey`. Duplicate IDs or invalid addresses prevent startup. Restart the service after changing the token. LuCI does not display it, but firmware backups may include `/etc/wakey.token`. Keep those backups private.

For phone access, [configure HTTPS](../../docs/deployment.md#https-和手机配置) on the router. Use a separate hostname or TLS port to avoid conflicts with the LuCI management interface.

## Optional LAN discovery

In LuCI, enter an HTTPS URL reachable from your phone and a trusted LAN interface, typically `br-lan`. Alternatively, set `option public_url 'https://wake.home.arpa'` and `option discovery_interface 'br-lan'` in the UCI section `config bridge 'main'`. Save and restart the service. Clear the URL to disable discovery. See the [discovery protocol](../../docs/deployment.md#discovery) for details. The default OpenWrt build excludes MCP.
