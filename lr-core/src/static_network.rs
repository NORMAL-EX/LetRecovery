// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! Carry the current system's static IPv4 settings into the newly installed Windows.
//!
//! The normal endpoint reads the live static configuration of each physical adapter (addresses
//! with prefix length, default gateways, DNS servers) and keys it by the adapter's MAC address.
//! The answer-file renderer writes only Microsoft's documented `Microsoft-Windows-TCPIP` and
//! `Microsoft-Windows-DNS-Client` specialize components with that MAC address as `Identifier`, so
//! Windows Setup configures the same adapter before the first logon. An adapter that does not
//! exist in the new system is left alone; the settings are never applied to another adapter.
//!
//! The authenticated install configuration carries the settings as one JSON line
//! (`StaticNetworkJson=`). Strict PE parsers reject unknown keys, so the normal endpoint writes
//! the line only for a PE WIM that declares [`PE_STATIC_NETWORK_CAPABILITY`].

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;
use std::net::Ipv4Addr;

/// Capability line of `handoff-capabilities.txt` for a PE helper that accepts
/// `StaticNetworkJson=` in the authenticated install configuration.
pub const PE_STATIC_NETWORK_CAPABILITY: &str = "static-network-v1";

/// Key of the optional line in the `[Advanced]` section of the authenticated install config.
pub const CONFIG_KEY: &str = "StaticNetworkJson";

pub const MAX_INTERFACES: usize = 8;
pub const MAX_ADDRESSES_PER_INTERFACE: usize = 8;
pub const MAX_GATEWAYS_PER_INTERFACE: usize = 4;
pub const MAX_DNS_SERVERS_PER_INTERFACE: usize = 4;

const CONFIG_VERSION: u8 = 1;
const MAX_CONFIG_VALUE_BYTES: usize = 8 * 1024;

/// Hardware address of an Ethernet or Wi-Fi adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MacAddress(pub [u8; 6]);

impl MacAddress {
    /// Accepts `00-15-5D-02-16-00`, `00:15:5d:02:16:00` or `00155D021600`.
    pub fn parse(text: &str) -> Result<Self> {
        let digits: String = text
            .trim()
            .chars()
            .filter(|character| !matches!(character, '-' | ':'))
            .collect();
        if digits.len() != 12 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            bail!("invalid MAC address: {text}");
        }
        let mut bytes = [0_u8; 6];
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&digits[index * 2..index * 2 + 2], 16)
                .with_context(|| format!("invalid MAC address: {text}"))?;
        }
        Ok(Self(bytes))
    }

    /// Unicast address of one adapter: not all-zero, not broadcast and not a group address.
    pub fn is_adapter_address(&self) -> bool {
        self.0 != [0; 6] && self.0 != [0xff; 6] && self.0[0] & 0x01 == 0
    }
}

impl fmt::Display for MacAddress {
    /// The `XX-XX-XX-XX-XX-XX` form used by Windows and by the answer-file `Identifier`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [b0, b1, b2, b3, b4, b5] = self.0;
        write!(
            formatter,
            "{b0:02X}-{b1:02X}-{b2:02X}-{b3:02X}-{b4:02X}-{b5:02X}"
        )
    }
}

/// One IPv4 address with its on-link prefix length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ipv4Cidr {
    pub address: Ipv4Addr,
    pub prefix_length: u8,
}

impl Ipv4Cidr {
    pub fn parse(text: &str) -> Result<Self> {
        let (address, prefix) = text
            .trim()
            .split_once('/')
            .with_context(|| format!("IPv4 address has no prefix length: {text}"))?;
        let address: Ipv4Addr = address
            .parse()
            .with_context(|| format!("invalid IPv4 address: {text}"))?;
        let prefix_length: u8 = prefix
            .parse()
            .with_context(|| format!("invalid IPv4 prefix length: {text}"))?;
        Ok(Self {
            address,
            prefix_length,
        })
    }

    /// Dotted subnet mask, for logs and UI text.
    pub fn subnet_mask(&self) -> Ipv4Addr {
        let bits = match self.prefix_length {
            0 => 0,
            length if length >= 32 => u32::MAX,
            length => u32::MAX << (32 - u32::from(length)),
        };
        Ipv4Addr::from(bits)
    }

    fn validate(&self) -> Result<()> {
        if !(1..=32).contains(&self.prefix_length) {
            bail!(
                "IPv4 prefix length outside 1..=32: {}/{}",
                self.address,
                self.prefix_length
            );
        }
        if !is_assignable_unicast(self.address) {
            bail!("not an assignable IPv4 unicast address: {}", self.address);
        }
        // /31 point-to-point links and /32 host routes have no network or broadcast address.
        if self.prefix_length <= 30 {
            let mask = u32::from(self.subnet_mask());
            let host = u32::from(self.address) & !mask;
            if host == 0 || host == !mask {
                bail!(
                    "{}/{} is the network or broadcast address of its subnet",
                    self.address,
                    self.prefix_length
                );
            }
        }
        Ok(())
    }
}

impl fmt::Display for Ipv4Cidr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.address, self.prefix_length)
    }
}

/// Static IPv4 settings of one adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticIpv4Interface {
    pub mac: MacAddress,
    pub addresses: Vec<Ipv4Cidr>,
    pub gateways: Vec<Ipv4Addr>,
    pub dns_servers: Vec<Ipv4Addr>,
}

impl StaticIpv4Interface {
    fn validate(&self) -> Result<()> {
        if !self.mac.is_adapter_address() {
            bail!("not an adapter MAC address: {}", self.mac);
        }
        if self.addresses.is_empty() {
            bail!("adapter {} has no static IPv4 address", self.mac);
        }
        if self.addresses.len() > MAX_ADDRESSES_PER_INTERFACE
            || self.gateways.len() > MAX_GATEWAYS_PER_INTERFACE
            || self.dns_servers.len() > MAX_DNS_SERVERS_PER_INTERFACE
        {
            bail!("adapter {} has too many static IPv4 entries", self.mac);
        }
        let mut seen = HashSet::new();
        for address in &self.addresses {
            address.validate()?;
            if !seen.insert(address.address) {
                bail!("duplicate IPv4 address {} on {}", address.address, self.mac);
            }
        }
        for (kind, list) in [
            ("gateway", &self.gateways),
            ("DNS server", &self.dns_servers),
        ] {
            let mut seen = HashSet::new();
            for address in list {
                if !is_assignable_unicast(*address) {
                    bail!("invalid {kind} {address} on {}", self.mac);
                }
                if !seen.insert(*address) {
                    bail!("duplicate {kind} {address} on {}", self.mac);
                }
            }
        }
        Ok(())
    }
}

/// Static IPv4 settings of every adapter that should keep them in the new system.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StaticNetworkConfig {
    pub interfaces: Vec<StaticIpv4Interface>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireConfig {
    version: u8,
    interfaces: Vec<WireInterface>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireInterface {
    mac: String,
    addresses: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    gateways: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    dns_servers: Vec<String>,
}

impl StaticNetworkConfig {
    pub fn is_empty(&self) -> bool {
        self.interfaces.is_empty()
    }

    pub fn validate(&self) -> Result<()> {
        if self.interfaces.is_empty() {
            bail!("static network configuration has no adapter");
        }
        if self.interfaces.len() > MAX_INTERFACES {
            bail!("static network configuration has more than {MAX_INTERFACES} adapters");
        }
        let mut macs = HashSet::new();
        for interface in &self.interfaces {
            interface.validate()?;
            if !macs.insert(interface.mac) {
                bail!("duplicate adapter {}", interface.mac);
            }
        }
        Ok(())
    }

    /// Single-line value of `StaticNetworkJson=`; the inverse of [`Self::from_config_value`].
    pub fn to_config_value(&self) -> Result<String> {
        self.validate()?;
        let wire = WireConfig {
            version: CONFIG_VERSION,
            interfaces: self
                .interfaces
                .iter()
                .map(|interface| WireInterface {
                    mac: interface.mac.to_string(),
                    addresses: interface
                        .addresses
                        .iter()
                        .map(ToString::to_string)
                        .collect(),
                    gateways: interface.gateways.iter().map(ToString::to_string).collect(),
                    dns_servers: interface
                        .dns_servers
                        .iter()
                        .map(ToString::to_string)
                        .collect(),
                })
                .collect(),
        };
        let value = serde_json::to_string(&wire).context("serialize static network settings")?;
        if value.len() > MAX_CONFIG_VALUE_BYTES {
            bail!("static network settings are too large");
        }
        Ok(value)
    }

    pub fn from_config_value(value: &str) -> Result<Self> {
        let value = value.trim();
        if value.len() > MAX_CONFIG_VALUE_BYTES {
            bail!("static network settings are too large");
        }
        let wire: WireConfig =
            serde_json::from_str(value).context("parse static network settings")?;
        if wire.version != CONFIG_VERSION {
            bail!(
                "unsupported static network settings version {}",
                wire.version
            );
        }
        let parse_addresses = |values: &[String]| -> Result<Vec<Ipv4Addr>> {
            values
                .iter()
                .map(|value| {
                    value
                        .trim()
                        .parse::<Ipv4Addr>()
                        .with_context(|| format!("invalid IPv4 address: {value}"))
                })
                .collect()
        };
        let mut interfaces = Vec::with_capacity(wire.interfaces.len());
        for interface in &wire.interfaces {
            interfaces.push(StaticIpv4Interface {
                mac: MacAddress::parse(&interface.mac)?,
                addresses: interface
                    .addresses
                    .iter()
                    .map(|value| Ipv4Cidr::parse(value))
                    .collect::<Result<_>>()?,
                gateways: parse_addresses(&interface.gateways)?,
                dns_servers: parse_addresses(&interface.dns_servers)?,
            });
        }
        let config = Self { interfaces };
        config.validate()?;
        Ok(config)
    }

    /// One line per adapter for logs: MAC, addresses, gateways and DNS servers.
    pub fn summary(&self) -> String {
        self.interfaces
            .iter()
            .map(|interface| {
                let join = |values: Vec<String>| {
                    if values.is_empty() {
                        "-".to_string()
                    } else {
                        values.join(",")
                    }
                };
                format!(
                    "{} ip={} gw={} dns={}",
                    interface.mac,
                    join(
                        interface
                            .addresses
                            .iter()
                            .map(ToString::to_string)
                            .collect()
                    ),
                    join(interface.gateways.iter().map(ToString::to_string).collect()),
                    join(
                        interface
                            .dns_servers
                            .iter()
                            .map(ToString::to_string)
                            .collect()
                    ),
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// First address of every adapter, in order, for short UI captions.
    pub fn primary_addresses(&self) -> Vec<Ipv4Addr> {
        self.interfaces
            .iter()
            .filter_map(|interface| interface.addresses.first().map(|cidr| cidr.address))
            .collect()
    }

    /// `Microsoft-Windows-TCPIP` and `Microsoft-Windows-DNS-Client` components for the
    /// specialize pass. `architecture` is the answer-file processor architecture (`amd64`,
    /// `x86` or `arm64`).
    pub fn render_specialize_components(&self, architecture: &str) -> Result<String> {
        use std::fmt::Write as _;

        self.validate()?;
        if !matches!(architecture, "amd64" | "x86" | "arm64") {
            bail!("unsupported answer-file architecture: {architecture}");
        }
        let header = |name: &str| {
            format!(
                r#"
        <component name="{name}" processorArchitecture="{architecture}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <Interfaces>"#
            )
        };
        const FOOTER: &str = "\n            </Interfaces>\n        </component>";

        let mut tcpip = header("Microsoft-Windows-TCPIP");
        let mut dns = String::new();
        for interface in &self.interfaces {
            let identifier = interface.mac;
            let _ = write!(
                tcpip,
                r#"
                <Interface wcm:action="add">
                    <Ipv4Settings>
                        <DhcpEnabled>false</DhcpEnabled>
                    </Ipv4Settings>
                    <Identifier>{identifier}</Identifier>
                    <UnicastIpAddresses>"#
            );
            for (index, address) in interface.addresses.iter().enumerate() {
                let _ = write!(
                    tcpip,
                    r#"
                        <IpAddress wcm:action="add" wcm:keyValue="{}">{address}</IpAddress>"#,
                    index + 1
                );
            }
            tcpip.push_str("\n                    </UnicastIpAddresses>");
            if !interface.gateways.is_empty() {
                tcpip.push_str("\n                    <Routes>");
                for (index, gateway) in interface.gateways.iter().enumerate() {
                    let _ = write!(
                        tcpip,
                        r#"
                        <Route wcm:action="add">
                            <Identifier>{}</Identifier>
                            <NextHopAddress>{gateway}</NextHopAddress>
                            <Prefix>0.0.0.0/0</Prefix>
                        </Route>"#,
                        index + 1
                    );
                }
                tcpip.push_str("\n                    </Routes>");
            }
            tcpip.push_str("\n                </Interface>");

            if !interface.dns_servers.is_empty() {
                dns.push_str(
                    r#"
                <Interface wcm:action="add">
                    <DNSServerSearchOrder>"#,
                );
                for (index, server) in interface.dns_servers.iter().enumerate() {
                    let _ = write!(
                        dns,
                        r#"
                        <IpAddress wcm:action="add" wcm:keyValue="{}">{server}</IpAddress>"#,
                        index + 1
                    );
                }
                let _ = write!(
                    dns,
                    r#"
                    </DNSServerSearchOrder>
                    <Identifier>{identifier}</Identifier>
                </Interface>"#
                );
            }
        }
        tcpip.push_str(FOOTER);
        if !dns.is_empty() {
            tcpip.push_str(&header("Microsoft-Windows-DNS-Client"));
            tcpip.push_str(&dns);
            tcpip.push_str(FOOTER);
        }
        Ok(tcpip)
    }
}

/// Address that may be configured on an adapter, used as a gateway or as a DNS server.
fn is_assignable_unicast(address: Ipv4Addr) -> bool {
    let [first, ..] = address.octets();
    !(address.is_unspecified()
        || address.is_loopback()
        || address.is_multicast()
        || address.is_broadcast()
        || address.is_link_local()
        || first == 0
        || first >= 240)
}

/// Insert specialize-pass components into an answer file generated by LetRecovery.
///
/// The components join the existing `specialize` settings; an answer file without that pass
/// gets one in front of `oobeSystem` (or before the closing root element).
pub fn insert_specialize_components(unattend_xml: &str, components: &str) -> Result<String> {
    const SPECIALIZE: &str = r#"<settings pass="specialize">"#;
    const OOBE_SYSTEM: &str = r#"<settings pass="oobeSystem">"#;
    const ROOT_END: &str = "</unattend>";

    match unattend_xml.matches(SPECIALIZE).count() {
        0 => {}
        1 => {
            let at = unattend_xml.find(SPECIALIZE).unwrap_or_default() + SPECIALIZE.len();
            return Ok(format!(
                "{}{components}{}",
                &unattend_xml[..at],
                &unattend_xml[at..]
            ));
        }
        _ => bail!("answer file has more than one specialize pass"),
    }
    let at = unattend_xml
        .find(OOBE_SYSTEM)
        .or_else(|| unattend_xml.rfind(ROOT_END))
        .context("answer file has no oobeSystem pass or unattend root")?;
    Ok(format!(
        "{}{SPECIALIZE}{components}\n    </settings>\n    {}",
        &unattend_xml[..at],
        &unattend_xml[at..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> StaticNetworkConfig {
        StaticNetworkConfig {
            interfaces: vec![StaticIpv4Interface {
                mac: MacAddress::parse("00-15-5d-02-16-00").unwrap(),
                addresses: vec![Ipv4Cidr::parse("192.168.110.10/24").unwrap()],
                gateways: vec!["192.168.110.1".parse().unwrap()],
                dns_servers: vec!["202.102.24.68".parse().unwrap()],
            }],
        }
    }

    /// Minimal well-formedness check: every element that opens also closes, in order.
    fn assert_balanced(xml: &str) {
        let mut stack = Vec::new();
        let mut rest = xml;
        while let Some(start) = rest.find('<') {
            let end = rest[start..].find('>').expect("unterminated tag") + start;
            let tag = &rest[start + 1..end];
            rest = &rest[end + 1..];
            if tag.starts_with('?') || tag.starts_with('!') || tag.ends_with('/') {
                continue;
            }
            if let Some(name) = tag.strip_prefix('/') {
                assert_eq!(stack.pop().as_deref(), Some(name), "mismatched </{name}>");
            } else {
                stack.push(tag.split_whitespace().next().unwrap().to_string());
            }
        }
        assert!(stack.is_empty(), "unclosed elements: {stack:?}");
    }

    #[test]
    fn config_value_round_trips_and_stays_on_one_line() {
        let config = sample();
        let value = config.to_config_value().unwrap();
        assert!(!value.contains(['\r', '\n']));
        assert!(value.contains("\"00-15-5D-02-16-00\""));
        assert!(value.contains("\"192.168.110.10/24\""));
        assert_eq!(
            StaticNetworkConfig::from_config_value(&value).unwrap(),
            config
        );
    }

    #[test]
    fn subnet_mask_follows_prefix_length() {
        assert_eq!(
            Ipv4Cidr::parse("192.168.110.10/24").unwrap().subnet_mask(),
            Ipv4Addr::new(255, 255, 255, 0)
        );
        assert_eq!(
            Ipv4Cidr::parse("10.1.2.3/8").unwrap().subnet_mask(),
            Ipv4Addr::new(255, 0, 0, 0)
        );
        assert_eq!(
            Ipv4Cidr::parse("10.1.2.3/32").unwrap().subnet_mask(),
            Ipv4Addr::BROADCAST
        );
    }

    #[test]
    fn rejects_values_that_cannot_be_an_adapter_configuration() {
        let reject = |edit: fn(&mut StaticNetworkConfig)| {
            let mut config = sample();
            edit(&mut config);
            assert!(config.validate().is_err());
            assert!(config.to_config_value().is_err());
        };
        reject(|config| config.interfaces.clear());
        reject(|config| config.interfaces[0].mac = MacAddress([0; 6]));
        reject(|config| config.interfaces[0].mac = MacAddress([0x01, 0, 0x5e, 0, 0, 1]));
        reject(|config| config.interfaces[0].addresses.clear());
        reject(|config| {
            config.interfaces[0].addresses[0] = Ipv4Cidr::parse("127.0.0.1/8").unwrap()
        });
        reject(|config| {
            config.interfaces[0].addresses[0] = Ipv4Cidr::parse("169.254.3.4/16").unwrap()
        });
        reject(|config| {
            config.interfaces[0].addresses[0] = Ipv4Cidr::parse("192.168.110.0/24").unwrap()
        });
        reject(|config| {
            config.interfaces[0].addresses[0] = Ipv4Cidr::parse("192.168.110.255/24").unwrap()
        });
        reject(|config| config.interfaces[0].addresses[0].prefix_length = 0);
        reject(|config| config.interfaces[0].addresses[0].prefix_length = 33);
        reject(|config| config.interfaces[0].gateways[0] = "224.0.0.1".parse().unwrap());
        reject(|config| config.interfaces[0].dns_servers[0] = "127.0.0.1".parse().unwrap());
        reject(|config| {
            let copy = config.interfaces[0].clone();
            config.interfaces.push(copy);
        });
        reject(|config| {
            config.interfaces[0].dns_servers =
                (1..=5).map(|last| Ipv4Addr::new(8, 8, 8, last)).collect();
        });
    }

    #[test]
    fn point_to_point_and_host_prefixes_are_valid() {
        let mut config = sample();
        config.interfaces[0].addresses = vec![
            Ipv4Cidr::parse("10.0.0.0/31").unwrap(),
            Ipv4Cidr::parse("10.0.1.255/32").unwrap(),
        ];
        config.interfaces[0].gateways.clear();
        config.interfaces[0].dns_servers.clear();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn parser_rejects_unknown_fields_versions_and_garbage() {
        let value = sample().to_config_value().unwrap();
        assert!(StaticNetworkConfig::from_config_value(
            &value.replace("\"version\":1", "\"version\":2")
        )
        .is_err());
        assert!(StaticNetworkConfig::from_config_value(
            &value.replace("\"addresses\"", "\"metric\":1,\"addresses\"")
        )
        .is_err());
        assert!(StaticNetworkConfig::from_config_value("not json").is_err());
        assert!(StaticNetworkConfig::from_config_value("").is_err());
        assert!(StaticNetworkConfig::from_config_value(&value.replace("/24", "")).is_err());
    }

    #[test]
    fn renders_documented_tcpip_and_dns_components_keyed_by_mac() {
        let mut config = sample();
        config.interfaces[0]
            .addresses
            .push(Ipv4Cidr::parse("192.168.110.11/24").unwrap());
        let xml = config.render_specialize_components("amd64").unwrap();
        assert_balanced(&xml);
        assert!(xml.contains(
            r#"<component name="Microsoft-Windows-TCPIP" processorArchitecture="amd64""#
        ));
        assert!(xml.contains(
            r#"<component name="Microsoft-Windows-DNS-Client" processorArchitecture="amd64""#
        ));
        assert_eq!(
            xml.matches("<Identifier>00-15-5D-02-16-00</Identifier>")
                .count(),
            2
        );
        assert!(xml.contains("<DhcpEnabled>false</DhcpEnabled>"));
        assert!(xml.contains(
            r#"<IpAddress wcm:action="add" wcm:keyValue="1">192.168.110.10/24</IpAddress>"#
        ));
        assert!(xml.contains(
            r#"<IpAddress wcm:action="add" wcm:keyValue="2">192.168.110.11/24</IpAddress>"#
        ));
        assert!(xml.contains("<NextHopAddress>192.168.110.1</NextHopAddress>"));
        assert!(xml.contains("<Prefix>0.0.0.0/0</Prefix>"));
        assert!(xml
            .contains(r#"<IpAddress wcm:action="add" wcm:keyValue="1">202.102.24.68</IpAddress>"#));
    }

    #[test]
    fn omits_routes_and_dns_component_when_the_adapter_has_none() {
        let mut config = sample();
        config.interfaces[0].gateways.clear();
        config.interfaces[0].dns_servers.clear();
        let xml = config.render_specialize_components("x86").unwrap();
        assert_balanced(&xml);
        assert!(!xml.contains("<Routes>"));
        assert!(!xml.contains("Microsoft-Windows-DNS-Client"));
        assert!(config.render_specialize_components("amd64\"><x").is_err());
    }

    #[test]
    fn inserts_into_the_existing_specialize_pass_or_creates_one() {
        let components = sample().render_specialize_components("amd64").unwrap();
        let with_specialize = r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend">
    <settings pass="specialize">
        <component name="Microsoft-Windows-Deployment"></component>
    </settings>
    <settings pass="oobeSystem"></settings>
</unattend>"#;
        let merged = insert_specialize_components(with_specialize, &components).unwrap();
        assert_balanced(&merged);
        assert_eq!(merged.matches(r#"<settings pass="specialize">"#).count(), 1);
        assert!(
            merged.find("Microsoft-Windows-TCPIP").unwrap()
                < merged.find("Microsoft-Windows-Deployment").unwrap()
        );

        let without_specialize = r#"<unattend xmlns="urn:schemas-microsoft-com:unattend">
    <settings pass="windowsPE"></settings>
    <settings pass="oobeSystem"></settings>
</unattend>"#;
        let created = insert_specialize_components(without_specialize, &components).unwrap();
        assert_balanced(&created);
        assert!(
            created.find(r#"<settings pass="specialize">"#).unwrap()
                < created.find(r#"<settings pass="oobeSystem">"#).unwrap()
        );

        assert!(insert_specialize_components("<not-an-answer-file/>", &components).is_err());
    }

    #[test]
    fn summary_and_primary_addresses_describe_every_adapter() {
        let config = sample();
        assert_eq!(
            config.summary(),
            "00-15-5D-02-16-00 ip=192.168.110.10/24 gw=192.168.110.1 dns=202.102.24.68"
        );
        assert_eq!(
            config.primary_addresses(),
            vec![Ipv4Addr::new(192, 168, 110, 10)]
        );
    }
}
