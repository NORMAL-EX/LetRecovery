// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 读取当前物理网卡的固定 IPv4 设置（只在正常系统端运行，只读，不改网络）。
//!
//! 只认已连接、关闭了 DHCP 的以太网和 Wi-Fi 网卡；代理、VPN、隧道和宿主机虚拟交换机按名称排除，
//! 与“接通 Wi-Fi PE”选网卡用同一份名单。网卡按出厂 MAC 记录：Wi-Fi 的随机硬件地址只在连上某个
//! 网络后才生效，新系统在 specialize 阶段看到的是出厂地址。

use lr_core::static_network::StaticNetworkConfig;

/// 当前已连接物理网卡的固定 IPv4 设置；全部自动获取、未连接或读取失败时返回 `None`。
pub fn detect_static_network() -> Option<StaticNetworkConfig> {
    let detected = detect_live();
    // The UI demo shows the option even on a machine (or Wine) without a static address.
    #[cfg(feature = "ui-demo")]
    if detected.is_none() {
        return Some(super::ui_demo::static_network());
    }
    detected
}

fn detect_live() -> Option<StaticNetworkConfig> {
    match imp::detect() {
        Ok(config) if !config.is_empty() => {
            log::info!("[STATIC NETWORK] 检测到固定 IP 设置: {}", config.summary());
            Some(config)
        }
        Ok(_) => {
            log::info!("[STATIC NETWORK] 未检测到固定 IP 设置（网卡均为自动获取或未连接）");
            None
        }
        Err(error) => {
            log::warn!("[STATIC NETWORK] 读取当前网卡设置失败，本次不迁移固定 IP: {error:#}");
            None
        }
    }
}

#[cfg(windows)]
mod imp {
    use anyhow::{bail, Result};
    use lr_core::static_network::{
        Ipv4Cidr, MacAddress, StaticIpv4Interface, StaticNetworkConfig,
        MAX_ADDRESSES_PER_INTERFACE, MAX_DNS_SERVERS_PER_INTERFACE, MAX_GATEWAYS_PER_INTERFACE,
        MAX_INTERFACES,
    };
    use std::net::Ipv4Addr;
    use windows::core::PWSTR;
    use windows::Win32::NetworkManagement::IpHelper::{
        GetAdaptersAddresses, GetIfEntry2, GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST,
        GAA_FLAG_SKIP_MULTICAST, IP_ADAPTER_ADDRESSES_LH, IP_ADAPTER_DHCP_ENABLED, MIB_IF_ROW2,
    };
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows::Win32::Networking::WinSock::{IpPrefixOriginManual, AF_INET, SOCKET_ADDRESS};

    const IF_TYPE_ETHERNET_CSMACD: u32 = 6;
    const IF_TYPE_IEEE80211: u32 = 71;
    const ERROR_BUFFER_OVERFLOW: u32 = 111;
    const ERROR_NO_DATA: u32 = 232;

    pub(super) fn detect() -> Result<StaticNetworkConfig> {
        let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
        // Microsoft recommends a 15 KB first buffer and a retry with the size it reports back.
        let mut size: u32 = 16 * 1024;
        let mut buffer: Vec<u64> = Vec::new();
        let mut result = ERROR_BUFFER_OVERFLOW;
        for _ in 0..4 {
            buffer = vec![0_u64; (size as usize).div_ceil(8)];
            result = unsafe {
                GetAdaptersAddresses(
                    u32::from(AF_INET.0),
                    flags,
                    None,
                    Some(buffer.as_mut_ptr().cast()),
                    &mut size,
                )
            };
            if result != ERROR_BUFFER_OVERFLOW {
                break;
            }
        }
        match result {
            0 => {}
            ERROR_NO_DATA => return Ok(StaticNetworkConfig::default()),
            code => bail!("GetAdaptersAddresses failed with Win32 error {code}"),
        }

        let mut interfaces: Vec<StaticIpv4Interface> = Vec::new();
        let mut current = buffer.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        while !current.is_null() {
            let adapter = unsafe { &*current };
            current = adapter.Next;
            let Some(interface) = (unsafe { static_interface(adapter) }) else {
                continue;
            };
            if interfaces
                .iter()
                .any(|existing| existing.mac == interface.mac)
            {
                continue;
            }
            if interfaces.len() == MAX_INTERFACES {
                log::warn!("[STATIC NETWORK] 固定 IP 网卡超过 {MAX_INTERFACES} 块，其余的不迁移");
                break;
            }
            interfaces.push(interface);
        }
        Ok(StaticNetworkConfig { interfaces })
    }

    /// Static IPv4 settings of one connected physical adapter, or `None` for every other adapter.
    unsafe fn static_interface(adapter: &IP_ADAPTER_ADDRESSES_LH) -> Option<StaticIpv4Interface> {
        if adapter.IfType != IF_TYPE_ETHERNET_CSMACD && adapter.IfType != IF_TYPE_IEEE80211 {
            return None;
        }
        if adapter.OperStatus != IfOperStatusUp {
            return None;
        }
        if adapter.Anonymous2.Flags & IP_ADAPTER_DHCP_ENABLED != 0 {
            return None;
        }
        let name = wide(adapter.FriendlyName);
        let description = wide(adapter.Description);
        if crate::core::tool_network::is_non_physical_adapter(&name, &description) {
            return None;
        }

        let mut addresses = Vec::new();
        let mut unicast = adapter.FirstUnicastAddress;
        while !unicast.is_null() {
            let entry = &*unicast;
            unicast = entry.Next;
            if entry.PrefixOrigin != IpPrefixOriginManual {
                continue;
            }
            let Some(address) = ipv4(&entry.Address) else {
                continue;
            };
            let cidr = Ipv4Cidr {
                address,
                prefix_length: entry.OnLinkPrefixLength,
            };
            if addresses.len() < MAX_ADDRESSES_PER_INTERFACE && !addresses.contains(&cidr) {
                addresses.push(cidr);
            }
        }
        if addresses.is_empty() {
            return None;
        }

        let mut gateways = Vec::new();
        let mut gateway = adapter.FirstGatewayAddress;
        while !gateway.is_null() {
            let entry = &*gateway;
            gateway = entry.Next;
            if let Some(address) = ipv4(&entry.Address).filter(|address| usable(*address)) {
                if gateways.len() < MAX_GATEWAYS_PER_INTERFACE && !gateways.contains(&address) {
                    gateways.push(address);
                }
            }
        }

        // A loopback DNS server belongs to local software (a DNS proxy) that the new system does
        // not have yet, so it is not carried over.
        let mut dns_servers = Vec::new();
        let mut dns = adapter.FirstDnsServerAddress;
        while !dns.is_null() {
            let entry = &*dns;
            dns = entry.Next;
            if let Some(address) = ipv4(&entry.Address).filter(|address| usable(*address)) {
                if dns_servers.len() < MAX_DNS_SERVERS_PER_INTERFACE
                    && !dns_servers.contains(&address)
                {
                    dns_servers.push(address);
                }
            }
        }

        let Some(mac) = permanent_mac(adapter) else {
            log::info!("[STATIC NETWORK] 网卡 {name} 没有可用的 MAC 地址，不迁移它的固定 IP");
            return None;
        };
        let interface = StaticIpv4Interface {
            mac,
            addresses,
            gateways,
            dns_servers,
        };
        let candidate = StaticNetworkConfig {
            interfaces: vec![interface.clone()],
        };
        if let Err(error) = candidate.validate() {
            log::warn!("[STATIC NETWORK] 网卡 {name} 的固定 IP 设置无法迁移，已跳过: {error:#}");
            return None;
        }
        log::info!(
            "[STATIC NETWORK] 网卡 {name} ({description}): {}",
            candidate.summary()
        );
        Some(interface)
    }

    /// The factory MAC address. Wi-Fi random hardware addresses apply only after joining a
    /// network; Windows Setup matches the answer file against the factory address.
    unsafe fn permanent_mac(adapter: &IP_ADAPTER_ADDRESSES_LH) -> Option<MacAddress> {
        let six = |bytes: &[u8]| {
            let mut mac = [0_u8; 6];
            mac.copy_from_slice(&bytes[..6]);
            MacAddress(mac)
        };
        let mut row = MIB_IF_ROW2 {
            InterfaceLuid: adapter.Luid,
            ..Default::default()
        };
        let permanent = (GetIfEntry2(&mut row).0 == 0 && row.PhysicalAddressLength == 6)
            .then(|| six(&row.PermanentPhysicalAddress))
            .filter(MacAddress::is_adapter_address);
        let current = (adapter.PhysicalAddressLength == 6)
            .then(|| six(&adapter.PhysicalAddress))
            .filter(MacAddress::is_adapter_address);
        permanent.or(current)
    }

    unsafe fn ipv4(address: &SOCKET_ADDRESS) -> Option<Ipv4Addr> {
        if address.lpSockaddr.is_null() || address.iSockaddrLength < 8 {
            return None;
        }
        // SOCKADDR_IN: family (u16), port (u16), then the address in network byte order.
        let bytes = std::slice::from_raw_parts(address.lpSockaddr.cast::<u8>(), 8);
        (u16::from_ne_bytes([bytes[0], bytes[1]]) == AF_INET.0)
            .then(|| Ipv4Addr::new(bytes[4], bytes[5], bytes[6], bytes[7]))
    }

    fn usable(address: Ipv4Addr) -> bool {
        !(address.is_unspecified()
            || address.is_loopback()
            || address.is_multicast()
            || address.is_broadcast()
            || address.is_link_local())
    }

    unsafe fn wide(text: PWSTR) -> String {
        if text.is_null() {
            String::new()
        } else {
            text.to_string().unwrap_or_default()
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub(super) fn detect() -> anyhow::Result<lr_core::static_network::StaticNetworkConfig> {
        Ok(Default::default())
    }
}
