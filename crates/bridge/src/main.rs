//! HTTP-to-WoL bridge. Bind to loopback behind a TLS reverse proxy.
mod config;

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

type Shared = Arc<Config>;
const COOLDOWN: Duration = Duration::from_secs(3);

enum WakeError {
    Unauthorized,
    UnknownDevice,
    CoolingDown,
    Send(std::io::Error),
}

impl IntoResponse for WakeError {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::UnknownDevice => (StatusCode::NOT_FOUND, "unknown_device"),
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

async fn wake(
    State(config): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, WakeError> {
    let mut values = headers.get_all(AUTHORIZATION).iter();
    let auth = values.next().ok_or(WakeError::Unauthorized)?;
    if values.next().is_some()
        || !bool::from(auth.as_bytes().ct_eq(config.authorization.as_bytes()))
    {
        return Err(WakeError::Unauthorized);
    }
    let device = config.devices.get(&id).ok_or(WakeError::UnknownDevice)?;
    // Serialize only sends to this device. Failed sends do not start a cooldown.
    let mut last = device.last_sent.lock().await;
    if last.is_some_and(|when| when.elapsed() < COOLDOWN) {
        return Err(WakeError::CoolingDown);
    }
    send(device).await.map_err(WakeError::Send)?;
    *last = Some(Instant::now());
    Ok(StatusCode::NO_CONTENT)
}

fn router(config: Config) -> Router {
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/v1/devices/{id}/wake", post(wake))
        .with_state(Arc::new(config))
}

fn read_setting(key: &str, default: &str) -> Result<String> {
    let path = env::var_os(key).unwrap_or_else(|| default.into());
    fs::read_to_string(&path).with_context(|| format!("cannot read {key} at {path:?}"))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let config = Config::parse(
        &read_setting("WAKEY_DEVICES", "devices.json")?,
        &read_setting("WAKEY_TOKEN_FILE", "bridge.token")?,
    )?;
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
    axum::serve(listener, router(config)).await?;
    Ok(())
}

#[cfg(test)]
mod tests;
