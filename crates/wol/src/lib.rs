//! Wake-on-LAN packet encoding, independent of network I/O and runtimes.
use std::{fmt, str::FromStr};

/// A nonzero, unicast Ethernet address.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Mac([u8; 6]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidMac;

impl fmt::Display for InvalidMac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a nonzero unicast MAC such as 02:AB:CD:EF:01:23")
    }
}

impl std::error::Error for InvalidMac {}

impl FromStr for Mac {
    type Err = InvalidMac;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let separator = if value.contains(':') { ':' } else { '-' };
        let mut parts = value.split(separator);
        let mut bytes = [0; 6];
        for byte in &mut bytes {
            let part = parts.next().ok_or(InvalidMac)?;
            if part.len() != 2 || !part.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(InvalidMac);
            }
            *byte = u8::from_str_radix(part, 16).map_err(|_| InvalidMac)?;
        }
        if parts.next().is_some() || bytes == [0; 6] || bytes[0] & 1 != 0 {
            return Err(InvalidMac);
        }
        Ok(Self(bytes))
    }
}

impl Mac {
    /// Six sync bytes followed by sixteen copies of the target address.
    pub fn magic_packet(self) -> [u8; 102] {
        let mut packet = [0xff; 102];
        for address in packet[6..].chunks_exact_mut(6) {
            address.copy_from_slice(&self.0);
        }
        packet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_wire_format() {
        let mac = "02:AB:cd:EF:01:23".parse::<Mac>().unwrap();
        assert_eq!(mac, "02-ab-cd-ef-01-23".parse().unwrap());
        let packet = mac.magic_packet();
        assert_eq!(&packet[..6], &[0xff; 6]);
        assert_eq!(&packet[6..], [2, 171, 205, 239, 1, 35].repeat(16));
    }

    #[test]
    fn rejects_malformed_and_non_device_addresses() {
        for bad in [
            "",
            "00:00:00:00:00:00",
            "FF:FF:FF:FF:FF:FF",
            "01:23:45:67:89:ab",
            "02:ab:cd:ef:01",
            "02:ab:cd:ef:01:23:45",
            "02:ab-cd:ef:01:23",
            "0:ab:cd:ef:01:23",
            "+2:ab:cd:ef:01:23",
            "😺:01:02:03:04:05",
        ] {
            assert_eq!(bad.parse::<Mac>(), Err(InvalidMac), "{bad}");
        }
    }
}
