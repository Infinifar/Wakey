//! HTTP-to-WoL bridge. Bind to loopback behind a TLS reverse proxy.
mod config;
mod discovery;
#[cfg(feature = "mcp")]
mod mcp;
mod power;

use std::{
    env, fs,
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use config::Config;
use serde_json::json;
use subtle::ConstantTimeEq;
use tokio::net::{TcpListener, UdpSocket};
use wakey_control::console;

type Shared = Arc<Config>;
const COOLDOWN: Duration = Duration::from_secs(3);

enum WakeError {
    Unauthorized,
    UnknownDevice,
    Disabled,
    Unconfirmed,
    Rejected,
    CoolingDown,
    Send(std::io::Error),
}

impl IntoResponse for WakeError {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::UnknownDevice => (StatusCode::NOT_FOUND, "unknown_device"),
            Self::Disabled => (StatusCode::FORBIDDEN, "control_disabled"),
            Self::Unconfirmed => (StatusCode::BAD_GATEWAY, "control_unconfirmed"),
            Self::Rejected => (StatusCode::CONFLICT, "control_rejected"),
            Self::CoolingDown => (StatusCode::TOO_MANY_REQUESTS, "cooldown"),
            Self::Send(error) => {
                eprintln!("UDP send failed: {error}");
                (StatusCode::BAD_GATEWAY, "send_failed")
            }
        };
        (status, Json(json!({"error": code}))).into_response()
    }
}

async fn send(device: &config::Device) -> std::io::Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await?;
    socket.set_broadcast(true)?;
    socket
        .send_to(&device.mac.magic_packet(), device.destination)
        .await?;
    Ok(())
}

fn authorize(config: &Config, headers: &HeaderMap) -> Result<(), WakeError> {
    let mut values = headers.get_all(AUTHORIZATION).iter();
    let auth = values.next().ok_or(WakeError::Unauthorized)?;
    if values.next().is_some()
        || !bool::from(auth.as_bytes().ct_eq(config.authorization.as_bytes()))
    {
        return Err(WakeError::Unauthorized);
    }
    Ok(())
}

async fn wake(
    State(config): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, WakeError> {
    authorize(&config, &headers)?;
    let device = config.devices.get(&id).ok_or(WakeError::UnknownDevice)?;
    wake_device(device).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn wake_device(device: &config::Device) -> Result<(), WakeError> {
    // Serialize only sends to this device. Failed sends do not start a cooldown.
    let mut last = device.last_sent.lock().await;
    if last.is_some_and(|when| when.elapsed() < COOLDOWN) {
        return Err(WakeError::CoolingDown);
    }
    send(device).await.map_err(WakeError::Send)?;
    *last = Some(Instant::now());
    Ok(())
}

fn router(config: Config) -> Router {
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/v1/devices/{id}/wake", post(wake))
        .route(
            "/v1/devices/{id}/power/{action}",
            post(power::power).layer(axum::extract::DefaultBodyLimit::max(64)),
        )
        .with_state(Arc::new(config))
}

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
        return mcp::serve(Config::parse_devices(&devices)?).await;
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
    let listener = TcpListener::bind(address)
        .await
        .context("cannot bind HTTP listener")?;
    eprintln!(
        "Wakey listening on {} ({} devices)",
        listener.local_addr()?,
        config.devices.len()
    );
    let _announcer = discovery::start(&config).context("cannot configure DNS-SD")?;
    axum::serve(listener, router(config)).await?;
    Ok(())
}

#[cfg(test)]
mod tests;
