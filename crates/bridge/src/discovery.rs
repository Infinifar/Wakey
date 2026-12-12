//! Opt-in DNS-SD announcements on a trusted interface. Never advertise HTTP,
//! tokens, MAC addresses or the UDP destinations of the configured devices.
use anyhow::{Context, Result, ensure};
use axum::http::uri::Authority;
use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};
use std::{env, hash::Hasher};

use crate::config::Config;

fn advertised_port(origin: &str) -> Result<u16> {
    let host = origin
        .strip_prefix("https://")
        .context("expected an HTTPS origin")?;
    ensure!(
        origin.len() <= 248 && !host.contains(['@', '/', '?', '#']),
        "use a bare HTTPS origin"
    );
    let authority = host.parse::<Authority>()?;
    ensure!(!authority.host().is_empty(), "missing bridge hostname");
    let suffix = &host[authority.host().len()..];
    let port = if suffix.is_empty() {
        443
    } else {
        suffix
            .strip_prefix(':')
            .context("invalid port")?
            .parse::<u16>()?
    };
    ensure!(port > 0, "invalid port");
    Ok(port)
}

fn announcement(origin: &str, id: &str, interface: &str) -> Result<ServiceInfo> {
    let port = advertised_port(origin)?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    hash.write(origin.as_bytes());
    let fingerprint = hash.finish();
    let host = format!("wakey-{fingerprint:016x}.local.");
    // Instance names are unique per service type on the LAN. Leave room for
    // a 48-byte device ID and an 8-digit origin suffix in the 63-byte label.
    let instance = format!("Wakey {id} {:08x}", fingerprint as u32);
    let txt = [("v", "1"), ("origin", origin), ("id", id)];
    let mut service = ServiceInfo::new("_wakey._tcp.local.", &instance, &host, "", port, &txt[..])?
        .enable_addr_auto();
    service.set_interfaces(vec![IfKind::Name(interface.to_owned())]);
    Ok(service)
}

pub fn start(config: &Config) -> Result<Option<ServiceDaemon>> {
    let origin = env::var("WAKEY_PUBLIC_URL").unwrap_or_default();
    if origin.is_empty() {
        return Ok(None);
    }
    let interface = env::var("WAKEY_DISCOVERY_INTERFACE").unwrap_or_default();
    ensure!(
        !interface.trim().is_empty(),
        "set WAKEY_DISCOVERY_INTERFACE to a trusted LAN interface"
    );
    let daemon = ServiceDaemon::new()?;
    daemon.disable_interface(IfKind::All)?;
    daemon.enable_interface(IfKind::Name(interface.clone()))?;
    for id in config.devices.keys() {
        daemon.register(announcement(&origin, id, &interface)?)?;
    }
    eprintln!("Wakey DNS-SD enabled on {interface}");
    Ok(Some(daemon))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_records_have_only_the_public_endpoint_and_device_id() {
        let record = announcement("https://wake.home.arpa:8443", "desk", "br-lan").unwrap();
        assert_eq!(record.get_port(), 8443);
        assert_eq!(record.get_properties().len(), 3);
        assert_eq!(
            record.get_property_val_str("origin"),
            Some("https://wake.home.arpa:8443")
        );
        assert_eq!(record.get_property_val_str("id"), Some("desk"));
        assert_eq!(record.get_property_val_str("v"), Some("1"));
        assert_eq!(advertised_port("https://wake.home.arpa").unwrap(), 443);
    }

    #[test]
    fn same_id_on_different_servers_has_distinct_instance_names() {
        let id = "a".repeat(48);
        let a = announcement("https://a.local", &id, "eth0").unwrap();
        let b = announcement("https://b.local", &id, "eth0").unwrap();
        assert_ne!(a.get_fullname(), b.get_fullname());
        assert!(a.get_fullname().split('.').next().unwrap().len() <= 63);
    }

    #[test]
    fn never_publish_credentials_http_or_query_strings() {
        for url in [
            "http://wake.lan",
            "https://u:p@wake.example",
            "https://wake.example/#secret",
            "https://wake.example?token=x",
            "https://",
            "https://host:0",
            "https://host:65536",
        ] {
            assert!(advertised_port(url).is_err());
        }
    }
}
