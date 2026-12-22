//! Single-command Noise session between a bridge and a paired desktop.
//! Both sides bind the configured device ID into the handshake. No early data,
//! command strings, queued jobs, retries, or persistent sessions.
pub mod console;

use anyhow::{Result, bail, ensure};
use serde::Deserialize;
use snow::{Builder, TransportState};
use std::{net::SocketAddrV4, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum Action {
    Shutdown = 1,
    Restart = 2,
    Sleep = 3,
    Lock = 4,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Outcome {
    Accepted = 1,
    Disabled = 2,
    Busy = 3,
    Failed = 4,
    Simulated = 5,
}

pub fn parse_key(text: &str) -> Result<[u8; 32]> {
    ensure!(
        text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit()),
        "expected 64 hex digits"
    );
    let mut key = [0u8; 32];
    for (i, slot) in key.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16)?;
    }
    ensure!(key.iter().any(|&x| x != 0), "empty key");
    Ok(key)
}

pub fn valid_id(id: &str) -> bool {
    (1..=48).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

pub fn private_endpoint(addr: SocketAddrV4) -> bool {
    (addr.ip().is_private() || addr.ip().is_loopback()) && addr.port() >= 1024
}

pub struct Session {
    socket: TcpStream,
    channel: TransportState,
}

impl Session {
    async fn handshake(
        mut socket: TcpStream,
        id: &str,
        key: &[u8; 32],
        client: bool,
    ) -> Result<Self> {
        ensure!(valid_id(id), "invalid device id");
        socket.set_nodelay(true)?;
        let context = format!("wakey-control-v1:{id}");
        let builder = Builder::new("Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s".parse()?)
            .prologue(context.as_bytes())?
            .psk(0, key)?;
        let mut state = if client {
            builder.build_initiator()?
        } else {
            builder.build_responder()?
        };
        // NNpsk0 with empty payloads: ephemeral X25519 key and 16-byte tag.
        let mut frame = [0; 48];
        while !state.is_handshake_finished() {
            if state.is_my_turn() {
                let len = state.write_message(&[], &mut frame)?;
                ensure!(len == frame.len(), "unexpected handshake length");
                socket.write_all(&frame).await?;
            } else {
                socket.read_exact(&mut frame).await?;
                ensure!(
                    state.read_message(&frame, &mut [])? == 0,
                    "unexpected payload"
                );
            }
        }
        Ok(Self {
            socket,
            channel: state.into_transport_mode()?,
        })
    }

    async fn write(&mut self, byte: u8) -> Result<()> {
        let mut frame = [0; 17];
        let len = self.channel.write_message(&[byte], &mut frame)?;
        self.socket.write_all(&frame[..len]).await?;
        Ok(())
    }

    async fn read(&mut self) -> Result<u8> {
        let mut frame = [0; 17];
        self.socket.read_exact(&mut frame).await?;
        let mut data = [0; 1];
        ensure!(
            self.channel.read_message(&frame, &mut data)? == 1,
            "invalid message"
        );
        Ok(data[0])
    }

    pub async fn receive(socket: TcpStream, id: &str, key: &[u8; 32]) -> Result<(Self, Action)> {
        timeout(Duration::from_secs(3), async {
            let mut s = Self::handshake(socket, id, key, false).await?;
            let action = match s.read().await? {
                1 => Action::Shutdown,
                2 => Action::Restart,
                3 => Action::Sleep,
                4 => Action::Lock,
                _ => bail!("invalid action"),
            };
            Ok((s, action))
        })
        .await?
    }

    pub async fn respond(mut self, result: Outcome) -> Result<()> {
        timeout(Duration::from_secs(1), self.write(result as u8)).await?
    }
}

pub async fn request(
    addr: SocketAddrV4,
    id: &str,
    key: &[u8; 32],
    action: Action,
) -> Result<Outcome> {
    ensure!(private_endpoint(addr), "expected private IPv4 endpoint");
    timeout(Duration::from_secs(6), async {
        let socket = TcpStream::connect(addr).await?;
        let mut s = Session::handshake(socket, id, key, true).await?;
        s.write(action as u8).await?;
        match s.read().await? {
            1 => Ok(Outcome::Accepted),
            2 => Ok(Outcome::Disabled),
            3 => Ok(Outcome::Busy),
            4 => Ok(Outcome::Failed),
            5 => Ok(Outcome::Simulated),
            _ => bail!("invalid reply"),
        }
    })
    .await?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_keys_and_endpoints() {
        assert!(parse_key(&"ab".repeat(32)).is_ok());
        for key in ["00".repeat(32), "a".repeat(63), "é".repeat(32)] {
            assert!(parse_key(&key).is_err());
        }
        for addr in [
            "0.0.0.0:8788",
            "10.0.0.1:0",
            "192.168.1.1:80",
            "8.8.8.8:8788",
        ] {
            assert!(!private_endpoint(addr.parse().unwrap()));
        }
    }
}
