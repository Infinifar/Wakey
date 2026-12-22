//! Read the kernel's existing IPv4 neighbor cache. Never probe hosts or scan a subnet.
use if_addrs::{IfAddr, Ifv4Addr};
use serde::Serialize;
use std::{collections::BTreeSet, fs, net::Ipv4Addr};
use wakey_wol::Mac;

#[derive(Serialize, Ord, PartialOrd, Eq, PartialEq, Debug)]
pub(super) struct Neighbor {
    ip: Ipv4Addr,
    mac: String,
    interface: String,
    broadcast: Ipv4Addr,
}

type Lan = (String, Ifv4Addr);

fn parse(table: &str, lans: &[Lan]) -> BTreeSet<Neighbor> {
    let mut items = BTreeSet::new();
    for line in table.lines().skip(1) {
        let mut fields = line.split_ascii_whitespace();
        let (Some(addr), Some(hw), Some(flags), Some(mac), Some(_), Some(interface)) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) else {
            continue;
        };
        let Ok(ip) = addr.parse::<Ipv4Addr>() else {
            continue;
        };
        let complete =
            u32::from_str_radix(flags.trim_start_matches("0x"), 16).is_ok_and(|f| f & 2 != 0);
        if hw != "0x1" || !complete || !ip.is_private() || mac.parse::<Mac>().is_err() {
            continue;
        }
        let lan = lans
            .iter()
            .filter(|(name, net)| {
                let mask = u32::from(net.netmask);
                let subnet = u32::from(net.ip) & mask;
                name == interface
                    && net.prefixlen < 31
                    && net.ip != ip
                    && (u32::from(ip) & mask) == subnet
                    && u32::from(ip) != subnet
                    && net.broadcast.is_some_and(|b| b != ip)
            })
            .max_by_key(|(_, net)| net.prefixlen);
        if let Some((_, net)) = lan {
            items.insert(Neighbor {
                ip,
                mac: mac.to_ascii_uppercase(),
                interface: interface.into(),
                broadcast: net.broadcast.expect("checked broadcast"),
            });
        }
    }
    items
}

pub(super) fn discover() -> std::io::Result<BTreeSet<Neighbor>> {
    let lans: Vec<_> = if_addrs::get_if_addrs()?
        .into_iter()
        .filter_map(|nic| match nic.addr {
            IfAddr::V4(net) if net.ip.is_private() && net.broadcast.is_some() => {
                Some((nic.name, net))
            }
            _ => None,
        })
        .collect();
    Ok(parse(&fs::read_to_string("/proc/net/arp")?, &lans))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_unicast_entries_on_matching_lan_only() {
        let lan = (
            "br0".into(),
            Ifv4Addr {
                ip: "192.168.10.2".parse().unwrap(),
                netmask: "255.255.254.0".parse().unwrap(),
                broadcast: Some("192.168.11.255".parse().unwrap()),
                prefixlen: 23,
            },
        );
        let table = "IP address HW type Flags HW address Mask Device
192.168.11.4 0x1 0x2 02:ab:00:00:00:01 * br0
192.168.11.4 0x1 0x2 02:ab:00:00:00:01 * br0
192.168.11.5 0x1 0x0 02:ab:00:00:00:02 * br0
192.168.11.6 0x1 0x2 00:00:00:00:00:00 * br0
192.168.10.2 0x1 0x2 02:ab:00:00:00:03 * br0
192.168.11.7 0x1 0x2 ff:ff:ff:ff:ff:ff * br0
192.168.11.8 0x1 0x2 02:ab:00:00:00:04 * eth0
192.168.12.4 0x1 0x2 02:ab:00:00:00:05 * br0";
        let results = parse(table, &[lan]);
        assert_eq!(results.len(), 1);
        let item = results.first().unwrap();
        assert_eq!(item.broadcast.to_string(), "192.168.11.255");
        assert_eq!(item.mac, "02:AB:00:00:00:01");
    }
}
