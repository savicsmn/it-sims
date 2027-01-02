//! Kode validasi logika jaringan lengkap sesuai SPESIFIKASI-AI.md Bagian 11.
//!
//! Semua 15 aturan validasi wajib diimplementasikan secara murni (tanpa Bevy UI)
//! dan menerima IP/VLAN bebas yang logis — tidak pernah mencocokkan string
//! template. Fungsi M1 (`check_dns_reachable`, `validate_router_form`,
//! `validate_router_config`) tetap dipertahankan.

use std::collections::{HashMap, HashSet};
use std::net::Ipv4Addr;
use std::str::FromStr;

use super::model::{
    InterfaceConfig, Ipv4Cidr, KNOWN_DNS_SERVERS, LinkMedia, LinkStatus, NetworkNode, NetworkState,
    NodeKind, PortMode, RouterConfig, UPSTREAM_GATEWAY, is_private_ipv4, upstream_cidr,
};

/// Daftar kode pelanggaran validasi config bebas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValidationCode {
    IpFormat,
    IpConflict,
    SubnetOverlap,
    GatewayInSubnet,
    GatewayReachable,
    DnsReachable,
    VlanMatch,
    DhcpPool,
    RouteNextHop,
    RoutingLoop,
    NatRequired,
    QosLimit,
    ApChannel,
    FiberAttenuation,
    DeviceCapacity,
}

impl ValidationCode {
    /// Semua kode validasi wajib, urut sesuai tabel Bagian 11.
    pub const ALL: [ValidationCode; 15] = [
        Self::IpFormat,
        Self::IpConflict,
        Self::SubnetOverlap,
        Self::GatewayInSubnet,
        Self::GatewayReachable,
        Self::DnsReachable,
        Self::VlanMatch,
        Self::DhcpPool,
        Self::RouteNextHop,
        Self::RoutingLoop,
        Self::NatRequired,
        Self::QosLimit,
        Self::ApChannel,
        Self::FiberAttenuation,
        Self::DeviceCapacity,
    ];

    /// Kode stabil untuk data/test/log (bukan teks UI).
    pub const fn code(self) -> &'static str {
        match self {
            Self::IpFormat => "IP_FORMAT",
            Self::IpConflict => "IP_CONFLICT",
            Self::SubnetOverlap => "SUBNET_OVERLAP",
            Self::GatewayInSubnet => "GATEWAY_IN_SUBNET",
            Self::GatewayReachable => "GATEWAY_REACHABLE",
            Self::DnsReachable => "DNS_REACHABLE",
            Self::VlanMatch => "VLAN_MATCH",
            Self::DhcpPool => "DHCP_POOL",
            Self::RouteNextHop => "ROUTE_NEXT_HOP",
            Self::RoutingLoop => "ROUTING_LOOP",
            Self::NatRequired => "NAT_REQUIRED",
            Self::QosLimit => "QOS_LIMIT",
            Self::ApChannel => "AP_CHANNEL",
            Self::FiberAttenuation => "FIBER_ATTENUATION",
            Self::DeviceCapacity => "DEVICE_CAPACITY",
        }
    }

    /// Kunci i18n judul singkat.
    pub const fn title_key(self) -> &'static str {
        match self {
            Self::IpFormat => "validate.ip_format.title",
            Self::IpConflict => "validate.ip_conflict.title",
            Self::SubnetOverlap => "validate.subnet_overlap.title",
            Self::GatewayInSubnet => "validate.gateway_in_subnet.title",
            Self::GatewayReachable => "validate.gateway_reachable.title",
            Self::DnsReachable => "validate.dns_reachable.title",
            Self::VlanMatch => "validate.vlan_match.title",
            Self::DhcpPool => "validate.dhcp_pool.title",
            Self::RouteNextHop => "validate.route_next_hop.title",
            Self::RoutingLoop => "validate.routing_loop.title",
            Self::NatRequired => "validate.nat_required.title",
            Self::QosLimit => "validate.qos_limit.title",
            Self::ApChannel => "validate.ap_channel.title",
            Self::FiberAttenuation => "validate.fiber_attenuation.title",
            Self::DeviceCapacity => "validate.device_capacity.title",
        }
    }

    pub const fn explain_key(self) -> &'static str {
        match self {
            Self::IpFormat => "validate.ip_format.explain",
            Self::IpConflict => "validate.ip_conflict.explain",
            Self::SubnetOverlap => "validate.subnet_overlap.explain",
            Self::GatewayInSubnet => "validate.gateway_in_subnet.explain",
            Self::GatewayReachable => "validate.gateway_reachable.explain",
            Self::DnsReachable => "validate.dns_reachable.explain",
            Self::VlanMatch => "validate.vlan_match.explain",
            Self::DhcpPool => "validate.dhcp_pool.explain",
            Self::RouteNextHop => "validate.route_next_hop.explain",
            Self::RoutingLoop => "validate.routing_loop.explain",
            Self::NatRequired => "validate.nat_required.explain",
            Self::QosLimit => "validate.qos_limit.explain",
            Self::ApChannel => "validate.ap_channel.explain",
            Self::FiberAttenuation => "validate.fiber_attenuation.explain",
            Self::DeviceCapacity => "validate.device_capacity.explain",
        }
    }

    pub const fn fix_key(self) -> &'static str {
        match self {
            Self::IpFormat => "validate.ip_format.fix",
            Self::IpConflict => "validate.ip_conflict.fix",
            Self::SubnetOverlap => "validate.subnet_overlap.fix",
            Self::GatewayInSubnet => "validate.gateway_in_subnet.fix",
            Self::GatewayReachable => "validate.gateway_reachable.fix",
            Self::DnsReachable => "validate.dns_reachable.fix",
            Self::VlanMatch => "validate.vlan_match.fix",
            Self::DhcpPool => "validate.dhcp_pool.fix",
            Self::RouteNextHop => "validate.route_next_hop.fix",
            Self::RoutingLoop => "validate.routing_loop.fix",
            Self::NatRequired => "validate.nat_required.fix",
            Self::QosLimit => "validate.qos_limit.fix",
            Self::ApChannel => "validate.ap_channel.fix",
            Self::FiberAttenuation => "validate.fiber_attenuation.fix",
            Self::DeviceCapacity => "validate.device_capacity.fix",
        }
    }
}

/// Alasan DNS tidak terjangkau, dipakai untuk memilih penjelasan mentor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnsUnreachableReason {
    /// Tidak ada server DNS yang dikenal di alamat itu.
    NoServer,
    /// Server dikenal, tetapi tidak ada rute dari router.
    NoRoute,
}

/// Detail tambahan untuk memilih paragraf penjelasan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueDetail {
    General,
    DnsNoServer,
    DnsNoRoute,
}

/// Satu pelanggaran validasi. Field berisi ID stabil (`lan`, `dns`, node/iface).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub code: ValidationCode,
    pub field: &'static str,
    pub node_id: String,
    pub params: Vec<(&'static str, String)>,
    pub detail: IssueDetail,
}

impl ValidationIssue {
    pub fn new(code: ValidationCode, field: &'static str) -> Self {
        Self {
            code,
            field,
            node_id: String::new(),
            params: Vec::new(),
            detail: IssueDetail::General,
        }
    }

    pub fn for_node(mut self, node_id: impl Into<String>) -> Self {
        self.node_id = node_id.into();
        self
    }

    pub fn with_param(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.params.push((name, value.into()));
        self
    }

    pub fn with_detail(mut self, detail: IssueDetail) -> Self {
        self.detail = detail;
        self
    }
}

// ============================================================================
// Validasi penuh NetworkState (15 aturan wajib Bagian 11)
// ============================================================================

/// Jalankan seluruh 15 aturan validasi pada graf `NetworkState`.
pub fn validate_network(state: &NetworkState) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    check_ip_format(state, &mut issues);
    check_ip_conflict(state, &mut issues);
    check_subnet_overlap(state, &mut issues);
    check_gateway_in_subnet(state, &mut issues);
    check_gateway_reachable(state, &mut issues);
    check_dns_servers(state, &mut issues);
    check_vlan_match(state, &mut issues);
    check_dhcp_pools(state, &mut issues);
    check_route_next_hop(state, &mut issues);
    check_routing_loops(state, &mut issues);
    check_nat_required(state, &mut issues);
    check_qos_limits(state, &mut issues);
    check_ap_channels(state, &mut issues);
    check_fiber_attenuation(state, &mut issues);
    check_device_capacity(state, &mut issues);
    issues
}

/// 1. `IP_FORMAT`: IPv4 valid, prefix /8–/30 untuk LAN, bukan network/broadcast.
pub fn check_ip_format(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        for iface in &node.interfaces {
            if !iface.enabled {
                continue;
            }
            if let Some(cidr) = iface.ip
                && !cidr.is_usable_lan()
            {
                issues.push(
                    ValidationIssue::new(ValidationCode::IpFormat, "ip")
                        .for_node(&node.id)
                        .with_param("node", &node.id)
                        .with_param("iface", &iface.name)
                        .with_param("value", cidr.to_string()),
                );
            }
        }
    }
}

/// 2. `IP_CONFLICT`: Tidak ada dua interface aktif IP sama di broadcast domain (VLAN) sama.
pub fn check_ip_conflict(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    let mut seen: HashMap<(u16, Ipv4Addr), (&str, &str)> = HashMap::new();
    for node in &state.nodes {
        for iface in &node.interfaces {
            if !iface.enabled {
                continue;
            }
            if let Some(cidr) = iface.ip {
                let key = (iface.vlan, cidr.addr());
                if let Some((other_node, other_iface)) = seen.insert(key, (&node.id, &iface.name)) {
                    issues.push(
                        ValidationIssue::new(ValidationCode::IpConflict, "ip")
                            .for_node(&node.id)
                            .with_param("ip", cidr.addr().to_string())
                            .with_param("vlan", iface.vlan.to_string())
                            .with_param("a", format!("{other_node}:{other_iface}"))
                            .with_param("b", format!("{}:{}", node.id, iface.name)),
                    );
                }
            }
        }
    }
}

/// 3. `SUBNET_OVERLAP`: Subnet interface berbeda pada router yang sama tidak tumpang tindih.
pub fn check_subnet_overlap(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        if !matches!(node.kind, NodeKind::Router | NodeKind::Backbone) {
            continue;
        }
        let active: Vec<&InterfaceConfig> = node
            .interfaces
            .iter()
            .filter(|i| i.enabled && i.ip.is_some())
            .collect();
        for i in 0..active.len() {
            for j in (i + 1)..active.len() {
                let (Some(a), Some(b)) = (active[i].ip, active[j].ip) else {
                    continue;
                };
                if a.overlaps(b) {
                    issues.push(
                        ValidationIssue::new(ValidationCode::SubnetOverlap, "ip")
                            .for_node(&node.id)
                            .with_param("node", &node.id)
                            .with_param("lan", a.to_string())
                            .with_param("upstream", b.to_string()),
                    );
                }
            }
        }
    }
}

/// 4. `GATEWAY_IN_SUBNET`: Gateway harus berada di subnet host dan bukan IP host itu sendiri.
pub fn check_gateway_in_subnet(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        for iface in &node.interfaces {
            if !iface.enabled {
                continue;
            }
            if let (Some(cidr), Some(gw)) = (iface.ip, iface.gateway)
                && (!cidr.contains(gw) || gw == cidr.addr())
            {
                issues.push(
                    ValidationIssue::new(ValidationCode::GatewayInSubnet, "gateway")
                        .for_node(&node.id)
                        .with_param("node", &node.id)
                        .with_param("ip", cidr.to_string())
                        .with_param("gateway", gw.to_string()),
                );
            }
        }
    }
}

/// 5. `GATEWAY_REACHABLE`: Gateway harus IP node yang ada & jalur link menuju ke sana UP.
pub fn check_gateway_reachable(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        for iface in &node.interfaces {
            if !iface.enabled {
                continue;
            }
            let Some(gw) = iface.gateway else {
                continue;
            };
            let Some((gw_node, _)) = state.find_by_ip(gw) else {
                issues.push(
                    ValidationIssue::new(ValidationCode::GatewayReachable, "gateway")
                        .for_node(&node.id)
                        .with_param("node", &node.id)
                        .with_param("gateway", gw.to_string()),
                );
                continue;
            };
            if gw_node.id != node.id && !has_up_path(state, &node.id, &gw_node.id) {
                issues.push(
                    ValidationIssue::new(ValidationCode::GatewayReachable, "gateway")
                        .for_node(&node.id)
                        .with_param("node", &node.id)
                        .with_param("gateway", gw.to_string()),
                );
            }
        }
    }
}

/// 6. `DNS_REACHABLE`: Semua DNS yang dikonfigurasi harus benar-benar ada dan terjangkau.
pub fn check_dns_servers(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    let known_dns: Vec<Ipv4Addr> = state
        .nodes
        .iter()
        .filter(|n| n.is_dns_server())
        .flat_map(|n| n.interfaces.iter())
        .filter(|i| i.enabled)
        .filter_map(|i| i.ip.map(Ipv4Cidr::addr))
        .collect();

    for node in &state.nodes {
        for iface in &node.interfaces {
            if !iface.enabled || iface.dns.is_empty() {
                continue;
            }
            let Some(lan) = iface.ip else {
                continue;
            };
            let has_default_route = has_upstream_route(state, node);
            for &dns in &iface.dns {
                let is_known = known_dns.contains(&dns);
                if !is_known {
                    issues.push(
                        ValidationIssue::new(ValidationCode::DnsReachable, "dns")
                            .for_node(&node.id)
                            .with_param("dns", dns.to_string())
                            .with_param("lan", lan.to_string())
                            .with_detail(IssueDetail::DnsNoServer),
                    );
                    continue;
                }
                let in_same_subnet = lan.contains(dns);
                let direct_ok = in_same_subnet
                    && state
                        .find_by_ip(dns)
                        .is_some_and(|(target, _)| has_up_path(state, &node.id, &target.id));
                let routed_ok = !is_private_ipv4(dns) && has_default_route;
                if !direct_ok && !routed_ok {
                    issues.push(
                        ValidationIssue::new(ValidationCode::DnsReachable, "dns")
                            .for_node(&node.id)
                            .with_param("dns", dns.to_string())
                            .with_param("lan", lan.to_string())
                            .with_detail(IssueDetail::DnsNoRoute),
                    );
                }
            }
        }
    }
}

/// 7. `VLAN_MATCH`: VLAN ID valid (1–4094), access↔access sama, trunk membawa VLAN ujung lain.
pub fn check_vlan_match(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        for iface in &node.interfaces {
            if !(1..=4094).contains(&iface.vlan) {
                issues.push(
                    ValidationIssue::new(ValidationCode::VlanMatch, "vlan")
                        .for_node(&node.id)
                        .with_param("node", &node.id)
                        .with_param("vlan", iface.vlan.to_string()),
                );
            }
        }
    }

    for link in &state.links {
        if link.status == LinkStatus::Down {
            continue;
        }
        let (Some(a_node), Some(b_node)) = (state.node(&link.from), state.node(&link.to)) else {
            continue;
        };
        let (Some(a_if), Some(b_if)) = (
            a_node.interface(&link.from_iface),
            b_node.interface(&link.to_iface),
        ) else {
            continue;
        };
        if !a_if.enabled || !b_if.enabled {
            continue;
        }
        let ok = match (a_if.mode, b_if.mode) {
            (PortMode::Access, PortMode::Access) => a_if.vlan == b_if.vlan,
            (PortMode::Access, PortMode::Trunk) => b_if.allowed_vlans.contains(&a_if.vlan),
            (PortMode::Trunk, PortMode::Access) => a_if.allowed_vlans.contains(&b_if.vlan),
            (PortMode::Trunk, PortMode::Trunk) => a_if
                .allowed_vlans
                .iter()
                .any(|v| b_if.allowed_vlans.contains(v)),
        };
        if !ok {
            issues.push(
                ValidationIssue::new(ValidationCode::VlanMatch, "vlan")
                    .for_node(&a_node.id)
                    .with_param(
                        "a",
                        format!("{}:{} (VLAN {})", a_node.id, a_if.name, a_if.vlan),
                    )
                    .with_param(
                        "b",
                        format!("{}:{} (VLAN {})", b_node.id, b_if.name, b_if.vlan),
                    )
                    .with_param("link", &link.id),
            );
        }
    }
}

/// 8. `DHCP_POOL`: start < end, di dalam subnet, tidak mencakup IP interface/gateway/statis.
pub fn check_dhcp_pools(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        for iface in &node.interfaces {
            let (Some(pool), Some(cidr)) = (&iface.dhcp_pool, iface.ip) else {
                continue;
            };
            let start_u = u32::from(pool.start);
            let end_u = u32::from(pool.end);
            let invalid_order = start_u >= end_u;
            let outside_subnet = !cidr.contains(pool.start) || !cidr.contains(pool.end);
            let covers_iface = (start_u..=end_u).contains(&u32::from(cidr.addr()));
            let covers_gw = iface
                .gateway
                .is_some_and(|gw| (start_u..=end_u).contains(&u32::from(gw)));
            let covers_static = pool
                .static_ips
                .iter()
                .any(|ip| (start_u..=end_u).contains(&u32::from(*ip)));

            if invalid_order || outside_subnet || covers_iface || covers_gw || covers_static {
                issues.push(
                    ValidationIssue::new(ValidationCode::DhcpPool, "dhcp_pool")
                        .for_node(&node.id)
                        .with_param("node", &node.id)
                        .with_param("pool", format!("{}-{}", pool.start, pool.end))
                        .with_param("subnet", cidr.to_string()),
                );
            }
        }
    }
}

/// 9. `ROUTE_NEXT_HOP`: Next-hop route statis harus berada di subnet terhubung & link UP.
pub fn check_route_next_hop(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        let connected_subnets: Vec<Ipv4Cidr> = node
            .interfaces
            .iter()
            .filter(|i| i.enabled)
            .filter_map(|i| i.ip)
            .collect();

        for iface in &node.interfaces {
            for route in &iface.routes {
                let in_connected = connected_subnets.iter().any(|s| s.contains(route.next_hop));
                let target_up = state
                    .find_by_ip(route.next_hop)
                    .is_some_and(|(t, _)| t.id == node.id || has_up_link(state, &node.id, &t.id));
                if !in_connected || !target_up {
                    issues.push(
                        ValidationIssue::new(ValidationCode::RouteNextHop, "routes")
                            .for_node(&node.id)
                            .with_param("node", &node.id)
                            .with_param("dst", route.destination.to_string())
                            .with_param("next_hop", route.next_hop.to_string()),
                    );
                }
            }
        }
    }
}

/// 10. `ROUTING_LOOP`: Deteksi siklus A→B→A (atau lebih panjang) untuk prefix tujuan sama.
pub fn check_routing_loops(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    // Kumpulkan edge: (node_id, destination) -> next_node_id
    let mut table: HashMap<(&str, Ipv4Cidr), &str> = HashMap::new();
    for node in &state.nodes {
        for iface in &node.interfaces {
            for route in &iface.routes {
                if let Some((next_node, _)) = state.find_by_ip(route.next_hop) {
                    table.insert((&node.id, route.destination), &next_node.id);
                }
            }
        }
    }

    let mut reported: HashSet<(String, Ipv4Cidr)> = HashSet::new();
    for &(start_node, dst) in table.keys() {
        let mut visited: Vec<&str> = Vec::new();
        let mut current = start_node;
        while let Some(&next) = table.get(&(current, dst)) {
            if visited.contains(&next) {
                let key = (start_node.to_string(), dst);
                if reported.insert(key) {
                    issues.push(
                        ValidationIssue::new(ValidationCode::RoutingLoop, "routes")
                            .for_node(start_node)
                            .with_param("node", start_node)
                            .with_param("dst", dst.to_string())
                            .with_param("next", next),
                    );
                }
                break;
            }
            visited.push(current);
            current = next;
        }
    }
}

/// 11. `NAT_REQUIRED`: LAN privat menuju internet wajib NAT di router tepi (kecuali pakai IP publik).
pub fn check_nat_required(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    if state.uses_public_ip {
        return;
    }
    let has_internet = state.nodes.iter().any(|n| n.kind == NodeKind::Internet);
    if !has_internet {
        return;
    }
    for node in &state.nodes {
        if node.kind != NodeKind::Router || node.uses_public_ip {
            continue;
        }
        let has_private_lan = node
            .interfaces
            .iter()
            .any(|i| i.enabled && i.ip.is_some_and(Ipv4Cidr::is_private_ip) && i.gateway.is_none());
        let has_nat = node.interfaces.iter().any(|i| i.enabled && i.nat);
        let connects_upstream = node
            .interfaces
            .iter()
            .any(|i| i.enabled && (!i.routes.is_empty() || i.gateway.is_some()));
        if has_private_lan && connects_upstream && !has_nat {
            issues.push(
                ValidationIssue::new(ValidationCode::NatRequired, "nat")
                    .for_node(&node.id)
                    .with_param("node", &node.id),
            );
        }
    }
}

/// 12. `QOS_LIMIT`: Total jaminan bandwidth QoS pada interface <= kapasitas link.
pub fn check_qos_limits(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        for iface in &node.interfaces {
            if iface.qos.is_empty() {
                continue;
            }
            let total_guaranteed: u64 =
                iface.qos.iter().map(|q| u64::from(q.guaranteed_mbps)).sum();
            let capacity = state
                .links
                .iter()
                .find(|l| {
                    (l.from == node.id && l.from_iface == iface.name)
                        || (l.to == node.id && l.to_iface == iface.name)
                })
                .map_or(node.capacity.max_throughput_mbps, |l| l.capacity_mbps);
            if total_guaranteed > u64::from(capacity) {
                issues.push(
                    ValidationIssue::new(ValidationCode::QosLimit, "qos")
                        .for_node(&node.id)
                        .with_param("node", &node.id)
                        .with_param("total", total_guaranteed.to_string())
                        .with_param("capacity", capacity.to_string()),
                );
            }
        }
    }
}

/// 13. `AP_CHANNEL`: AP berdekatan pada 2.4 GHz tidak boleh bertabrakan channel (selisih < 5).
pub fn check_ap_channels(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    let mut reported: HashSet<(String, String)> = HashSet::new();
    for node in &state.nodes {
        let Some(ap_a) = node.interfaces.iter().find_map(|i| i.ap.as_ref()) else {
            continue;
        };
        if !ap_a.band_24ghz {
            continue;
        }
        for adj_id in &node.adjacent_ap_ids {
            let Some(other) = state.node(adj_id) else {
                continue;
            };
            let Some(ap_b) = other.interfaces.iter().find_map(|i| i.ap.as_ref()) else {
                continue;
            };
            if !ap_b.band_24ghz {
                continue;
            }
            let diff = ap_a.channel.abs_diff(ap_b.channel);
            if diff < 5 {
                let mut pair = [node.id.clone(), other.id.clone()];
                pair.sort();
                let key = (pair[0].clone(), pair[1].clone());
                if reported.insert(key) {
                    issues.push(
                        ValidationIssue::new(ValidationCode::ApChannel, "ap_channel")
                            .for_node(&node.id)
                            .with_param("a", format!("{} (ch {})", node.id, ap_a.channel))
                            .with_param("b", format!("{} (ch {})", other.id, ap_b.channel)),
                    );
                }
            }
        }
    }
}

/// 14. `FIBER_ATTENUATION`: Redaman <= batas profil PON dan konektor harus bersih.
pub fn check_fiber_attenuation(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for link in &state.links {
        if link.media != LinkMedia::Fiber {
            continue;
        }
        let from_node = state.node(&link.from);
        let to_node = state.node(&link.to);
        let max_db = from_node
            .and_then(|n| n.interface(&link.from_iface))
            .and_then(|i| i.pon_profile.as_ref())
            .or_else(|| {
                to_node
                    .and_then(|n| n.interface(&link.to_iface))
                    .and_then(|i| i.pon_profile.as_ref())
            })
            .map_or(28.0_f32, |p| p.max_attenuation_db);

        let dirty = from_node.is_some_and(|n| !n.connector_clean)
            || to_node.is_some_and(|n| !n.connector_clean);

        if link.attenuation_db > max_db || dirty {
            issues.push(
                ValidationIssue::new(ValidationCode::FiberAttenuation, "fiber")
                    .for_node(&link.from)
                    .with_param("link", &link.id)
                    .with_param("db", format!("{:.1}", link.attenuation_db))
                    .with_param("max_db", format!("{:.1}", max_db)),
            );
        }
    }
}

/// 15. `DEVICE_CAPACITY`: Pelanggan aktif, port aktif, dan throughput <= kapasitas model.
pub fn check_device_capacity(state: &NetworkState, issues: &mut Vec<ValidationIssue>) {
    for node in &state.nodes {
        let active_ports = node.interfaces.iter().filter(|i| i.enabled).count() as u32;
        let throughput: u64 = state
            .links_of(&node.id)
            .into_iter()
            .filter(|l| l.status != LinkStatus::Down)
            .map(|l| u64::from(l.traffic_mbps))
            .sum();

        if node.active_clients > node.capacity.max_clients {
            issues.push(
                ValidationIssue::new(ValidationCode::DeviceCapacity, "capacity")
                    .for_node(&node.id)
                    .with_param("node", &node.id)
                    .with_param("used", node.active_clients.to_string())
                    .with_param("max", node.capacity.max_clients.to_string()),
            );
        } else if active_ports > node.capacity.max_ports {
            issues.push(
                ValidationIssue::new(ValidationCode::DeviceCapacity, "capacity")
                    .for_node(&node.id)
                    .with_param("node", &node.id)
                    .with_param("used", active_ports.to_string())
                    .with_param("max", node.capacity.max_ports.to_string()),
            );
        } else if throughput > u64::from(node.capacity.max_throughput_mbps) {
            issues.push(
                ValidationIssue::new(ValidationCode::DeviceCapacity, "capacity")
                    .for_node(&node.id)
                    .with_param("node", &node.id)
                    .with_param("used", throughput.to_string())
                    .with_param("max", node.capacity.max_throughput_mbps.to_string()),
            );
        }
    }
}

// ============================================================================
// Helper graf internal
// ============================================================================

/// True bila ada link langsung berstatus UP/Degraded antara dua node.
fn has_up_link(state: &NetworkState, a: &str, b: &str) -> bool {
    state.links.iter().any(|l| {
        l.status != LinkStatus::Down && ((l.from == a && l.to == b) || (l.from == b && l.to == a))
    })
}

/// True bila ada jalur BFS dari `src` ke `dst` melalui link yang tidak DOWN.
pub fn has_up_path(state: &NetworkState, src: &str, dst: &str) -> bool {
    if src == dst {
        return true;
    }
    let mut visited: HashSet<&str> = HashSet::new();
    let mut queue = vec![src];
    visited.insert(src);
    while let Some(cur) = queue.pop() {
        for link in state.links_of(cur) {
            if link.status == LinkStatus::Down {
                continue;
            }
            let Some((peer, _, _)) = link.peer_of(cur) else {
                continue;
            };
            if peer == dst {
                return true;
            }
            if visited.insert(peer) {
                queue.push(peer);
            }
        }
    }
    false
}

/// True bila node memiliki gateway/route aktif menuju node internet.
fn has_upstream_route(state: &NetworkState, node: &NetworkNode) -> bool {
    let has_default = node.interfaces.iter().any(|i| {
        i.enabled && (i.gateway.is_some() || i.routes.iter().any(|r| r.destination.prefix() == 0))
    });
    if !has_default {
        return false;
    }
    state
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Internet)
        .any(|inet| has_up_path(state, &node.id, &inet.id))
}

// ============================================================================
// Fungsi kompatibilitas Milestone 1 (form router ringkas)
// ============================================================================

/// Apakah `dns` benar-benar resolver yang ada dan terjangkau dari router.
pub fn check_dns_reachable(
    dns: Ipv4Addr,
    lan: Ipv4Cidr,
    known_dns: &[Ipv4Addr],
    upstream_up: bool,
) -> Result<(), DnsUnreachableReason> {
    if !known_dns.contains(&dns) {
        return Err(DnsUnreachableReason::NoServer);
    }
    if lan.contains(dns) {
        return Ok(());
    }
    if dns.is_private() {
        return Err(DnsUnreachableReason::NoRoute);
    }
    if upstream_up {
        Ok(())
    } else {
        Err(DnsUnreachableReason::NoRoute)
    }
}

/// Validasi isian form router tepi ringkas (M1).
pub fn validate_router_form(
    lan_text: &str,
    dns_text: &str,
) -> Result<RouterConfig, Vec<ValidationIssue>> {
    let mut issues = Vec::new();

    let lan = match Ipv4Cidr::from_str(lan_text) {
        Ok(cidr) => {
            if cidr.is_usable_lan() {
                Some(cidr)
            } else {
                issues.push(
                    ValidationIssue::new(ValidationCode::IpFormat, "lan")
                        .with_param("value", lan_text.trim()),
                );
                None
            }
        }
        Err(_) => {
            issues.push(
                ValidationIssue::new(ValidationCode::IpFormat, "lan")
                    .with_param("value", lan_text.trim()),
            );
            None
        }
    };

    let dns = match Ipv4Addr::from_str(dns_text.trim()) {
        Ok(ip) => Some(ip),
        Err(_) => {
            issues.push(
                ValidationIssue::new(ValidationCode::IpFormat, "dns")
                    .with_param("value", dns_text.trim()),
            );
            None
        }
    };

    if let Some(lan) = lan {
        let upstream = upstream_cidr();
        if lan.overlaps(upstream) {
            issues.push(
                ValidationIssue::new(ValidationCode::SubnetOverlap, "lan")
                    .with_param("lan", lan.to_string())
                    .with_param("upstream", upstream.to_string()),
            );
        }
        if let Some(dns) = dns
            && let Err(reason) = check_dns_reachable(dns, lan, &KNOWN_DNS_SERVERS, true)
        {
            let detail = match reason {
                DnsUnreachableReason::NoServer => IssueDetail::DnsNoServer,
                DnsUnreachableReason::NoRoute => IssueDetail::DnsNoRoute,
            };
            issues.push(
                ValidationIssue::new(ValidationCode::DnsReachable, "dns")
                    .with_param("dns", dns.to_string())
                    .with_param("lan", lan.to_string())
                    .with_detail(detail),
            );
        }
    }

    match (issues.is_empty(), lan, dns) {
        (true, Some(lan), Some(dns)) => Ok(RouterConfig {
            lan,
            gateway: UPSTREAM_GATEWAY,
            dns,
        }),
        _ => {
            if issues.is_empty() {
                issues.push(ValidationIssue::new(ValidationCode::IpFormat, "lan"));
            }
            Err(issues)
        }
    }
}

/// Validasi config yang sudah tersusun (dipakai dashboard/simulasi M1).
pub fn validate_router_config(config: &RouterConfig) -> Result<(), ValidationIssue> {
    if !config.lan.is_usable_lan() {
        return Err(ValidationIssue::new(ValidationCode::IpFormat, "lan")
            .with_param("value", config.lan.to_string()));
    }
    let upstream = upstream_cidr();
    if config.lan.overlaps(upstream) {
        return Err(ValidationIssue::new(ValidationCode::SubnetOverlap, "lan")
            .with_param("lan", config.lan.to_string())
            .with_param("upstream", upstream.to_string()));
    }
    if let Err(reason) = check_dns_reachable(config.dns, config.lan, &KNOWN_DNS_SERVERS, true) {
        let detail = match reason {
            DnsUnreachableReason::NoServer => IssueDetail::DnsNoServer,
            DnsUnreachableReason::NoRoute => IssueDetail::DnsNoRoute,
        };
        return Err(ValidationIssue::new(ValidationCode::DnsReachable, "dns")
            .with_param("dns", config.dns.to_string())
            .with_param("lan", config.lan.to_string())
            .with_detail(detail));
    }
    Ok(())
}
