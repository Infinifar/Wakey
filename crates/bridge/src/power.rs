//! Explicitly paired devices only. The control key is supplied over HTTPS,
//! never stored in the device list or transmitted as plaintext on the LAN.
use crate::{Shared, WakeError, authorize};
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use std::time::{Duration, Instant};
use wakey_control::{Action, Outcome, parse_key, request};

pub async fn power(
    State(config): State<Shared>,
    headers: HeaderMap,
    Path((id, action)): Path<(String, Action)>,
    body: Bytes,
) -> Result<StatusCode, WakeError> {
    authorize(&config, &headers)?;
    let device = config.devices.get(&id).ok_or(WakeError::UnknownDevice)?;
    let addr = device.control.ok_or(WakeError::Disabled)?;
    let key = std::str::from_utf8(&body)
        .ok()
        .and_then(|s| parse_key(s).ok())
        .ok_or(WakeError::Disabled)?;
    let mut last = device
        .last_control
        .try_lock()
        .map_err(|_| WakeError::CoolingDown)?;
    if last.is_some_and(|when| when.elapsed() < Duration::from_secs(3)) {
        return Err(WakeError::CoolingDown);
    }
    *last = Some(Instant::now());
    match request(addr, &id, &key, action).await {
        Ok(Outcome::Accepted) => Ok(StatusCode::ACCEPTED),
        Ok(Outcome::Simulated) => Ok(StatusCode::OK),
        Ok(Outcome::Disabled) => Err(WakeError::Disabled),
        Ok(Outcome::Busy) => Err(WakeError::CoolingDown),
        Ok(Outcome::Failed) => Err(WakeError::Rejected),
        Err(_) => Err(WakeError::Unconfirmed),
    }
}
