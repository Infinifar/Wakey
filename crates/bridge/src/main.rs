//! Command-line bridge and optional Docker MCP entry point.
use anyhow::{Context, Result};
use serde_json::json;
use std::{env, fs, net::SocketAddr};
use wakey_bridge::{Config, serve};
use wakey_control::console;

fn read_setting(key: &str, default: &str) -> Result<String> {
    let path = env::var_os(key).unwrap_or_else(|| default.into());
    fs::read_to_string(&path).with_context(|| format!("cannot read {key} at {path:?}"))
}

fn setup() -> Result<()> {
    anyhow::ensure!(
        env::var_os("WAKEY_DEVICES").is_none() && env::var_os("WAKEY_TOKEN_FILE").is_none(),
        "setup requires the default devices.json and bridge.token paths"
    );
    eprintln!("Wakey · 常开桥接主机  {}", env::current_dir()?.display());
    if !std::path::Path::new("devices.json").try_exists()? {
        let id = console::prompt("目标设备 ID", "desk")?;
        let mac = console::prompt("目标网卡 MAC", "填写真实 MAC")?;
        let destination = console::prompt("目标网段的 IPv4 广播地址和端口", "192.168.1.255:9")?;
        let control = console::prompt("可选，被控电脑的 IP:端口，如 192.168.1.20:8788", "")?;
        let mut entry = json!({"id": id, "mac": mac, "destination": destination});
        if !control.is_empty() {
            entry["control"] = json!(control);
        }
        let list = json!([entry]).to_string();
        Config::parse_devices(&list)?;
        console::save_new("devices.json", &list)?;
    }
    console::ensure_secret("bridge.token")
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    console::finish(run().await)
}

async fn run() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    #[cfg(all(feature = "fnos", target_os = "linux"))]
    if args == ["--fnos"] {
        return wakey_bridge::fnos::run().await;
    }
    let setup_only = args == ["--setup"];
    let check = args == ["--check-config"];
    if setup_only
        || (console::interactive()
            && env::var_os("WAKEY_DEVICES").is_none()
            && env::var_os("WAKEY_TOKEN_FILE").is_none())
    {
        setup()?;
    }
    let devices = read_setting("WAKEY_DEVICES", "devices.json")?;
    #[cfg(feature = "mcp")]
    if args == ["mcp"] {
        return wakey_bridge::serve_mcp(Config::parse_devices(&devices)?).await;
    }
    anyhow::ensure!(
        args.is_empty() || check || setup_only,
        "usage: wakey-bridge [--setup | --check-config]"
    );
    let config = Config::parse(&devices, &read_setting("WAKEY_TOKEN_FILE", "bridge.token")?)?;
    if check || setup_only {
        return Ok(());
    }
    if console::interactive() {
        eprintln!("手机请连接 HTTPS 反向代理。按 Ctrl+C 停止桥接。");
    }
    let address: SocketAddr = env::var("WAKEY_LISTEN")
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse()
        .context("invalid WAKEY_LISTEN")?;
    serve(config, address, |_| {}).await
}
