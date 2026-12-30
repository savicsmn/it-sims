//! Simulasi jaringan deterministik sesuai SPESIFIKASI-AI.md Bagian 10.
//!
//! Mendukung `ping`, `traceroute`, `resolve_dns`, `traffic`, dan
//! `customer_online` pada graf `NetworkState`, tanpa koneksi jaringan nyata.
//! Fungsi M1 (`DnsSimulation`, `simulate_client`, `test_router_form`,
//! `describe_simulation`) tetap dipertahankan.

use std::collections::{HashMap, HashSet, VecDeque};
use std::net::Ipv4Addr;

use super::model::{
    INTRANET_HOST, INTRANET_IP, KNOWN_DNS_SERVERS, LinkMedia, LinkStatus, NetworkNode,
    NetworkState, NodeKind, PortMode, RouterConfig, UPSTREAM_GATEWAY, is_private_ipv4,
};
use super::validate::{ValidationIssue, check_dns_reachable, validate_router_form};

// ============================================================================
// Simulasi Milestone 1 (kompatibilitas form router ringkas)
// ============================================================================

/// Hasil uji dari sudut pandang klien di LAN (M1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsSimulation {
    pub ping_gateway_ok: bool,
    pub ping_dns_ok: bool,
    pub resolve_ok: bool,
    pub web_ok: bool,
    pub resolved_ip: Option<Ipv4Addr>,
}

impl DnsSimulation {
    /// Insiden DNS dianggap selesai bila klien bisa membuka intranet.
    pub fn success(&self) -> bool {
        self.web_ok
    }
}

/// Simulasikan klien untuk config router ringkas (M1).
pub fn simulate_client(config: &RouterConfig) -> DnsSimulation {
    let upstream_up = config.gateway == UPSTREAM_GATEWAY;
    let ping_gateway_ok = upstream_up;
    let dns_reachable =
        check_dns_reachable(config.dns, config.lan, &KNOWN_DNS_SERVERS, upstream_up).is_ok();
    let resolve_ok = ping_gateway_ok && dns_reachable;

    DnsSimulation {
        ping_gateway_ok,
        ping_dns_ok: dns_reachable,
        resolve_ok,
        web_ok: resolve_ok,
        resolved_ip: resolve_ok.then_some(INTRANET_IP),
    }
}

/// Validasi isian form lalu jalankan simulasi; dipakai tombol Uji M1.
pub fn test_router_form(
    lan_text: &str,
    dns_text: &str,
) -> Result<DnsSimulation, Vec<ValidationIssue>> {
    let config = validate_router_form(lan_text, dns_text)?;
    Ok(simulate_client(&config))
}

/// Ringkasan untuk log/debug tanpa i18n.
pub fn describe_simulation(simulation: &DnsSimulation) -> String {
    format!(
        "gw={} dns={} resolve({INTRANET_HOST})={} web={}",
        ok(simulation.ping_gateway_ok),
        ok(simulation.ping_dns_ok),
        ok(simulation.resolve_ok),
        ok(simulation.web_ok),
    )
}

fn ok(value: bool) -> &'static str {
    if value { "OK" } else { "GAGAL" }
}

// ============================================================================
// Simulasi graf penuh (Milestone 2 — SPESIFIKASI-AI.md Bagian 10)
// ============================================================================

/// Alasan kegagalan ping / traceroute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PingFailReason {
    SourceNotFound,
    NoInterface,
    NoRoute,
    BadGateway,
    LinkDown,
    VlanMismatch,
    IpConflict,
    HostUnreachable,
    PacketLoss,
}

impl PingFailReason {
    pub const fn explain_key(self) -> &'static str {
        match self {
            Self::SourceNotFound => "sim.reason.source_not_found",
            Self::NoInterface => "sim.reason.no_interface",
            Self::NoRoute => "sim.reason.no_route",
            Self::BadGateway => "sim.reason.bad_gateway",
            Self::LinkDown => "sim.reason.link_down",
            Self::VlanMismatch => "sim.reason.vlan_mismatch",
            Self::IpConflict => "sim.reason.ip_conflict",
            Self::HostUnreachable => "sim.reason.host_unreachable",
            Self::PacketLoss => "sim.reason.packet_loss",
        }
    }
}

/// Hasil simulasi `ping(src, dst)`.
#[derive(Debug, Clone, PartialEq)]
pub struct PingResult {
    pub ok: bool,
    pub src: String,
    pub dst: Ipv4Addr,
    pub target_node: Option<String>,
    pub hops: usize,
    pub rtt_ms: Option<f32>,
    pub reason: Option<PingFailReason>,
}

/// Satu hop dalam hasil `traceroute`.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceHop {
    pub index: u8,
    pub node_id: String,
    pub ip: Option<Ipv4Addr>,
    pub rtt_ms: Option<f32>,
    pub ok: bool,
    pub reason: Option<PingFailReason>,
}

/// Hasil simulasi `traceroute(src, dst)`.
#[derive(Debug, Clone, PartialEq)]
pub struct TracerouteResult {
    pub src: String,
    pub dst: Ipv4Addr,
    pub hops: Vec<TraceHop>,
    pub reached: bool,
    pub fail_reason: Option<PingFailReason>,
}

/// Alasan kegagalan resolusi DNS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DnsFailReason {
    NoDnsConfigured,
    DnsUnreachable,
    NotDnsServer,
    DomainNotFound,
}

impl DnsFailReason {
    pub const fn explain_key(self) -> &'static str {
        match self {
            Self::NoDnsConfigured => "sim.dns_reason.none",
            Self::DnsUnreachable => "sim.dns_reason.unreachable",
            Self::NotDnsServer => "sim.dns_reason.not_server",
            Self::DomainNotFound => "sim.dns_reason.not_found",
        }
    }
}

/// Hasil simulasi `resolve_dns(src, domain)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsResult {
    pub ok: bool,
    pub domain: String,
    pub server: Option<Ipv4Addr>,
    pub resolved_ip: Option<Ipv4Addr>,
    pub fail_reason: Option<DnsFailReason>,
}

/// Status beban trafik per link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrafficState {
    Normal,
    Congested,
    Overloaded,
    Down,
}

impl TrafficState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::Congested => "CONGESTED",
            Self::Overloaded => "OVERLOADED",
            Self::Down => "DOWN",
        }
    }
}

/// Statistik trafik satu link.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkTraffic {
    pub link_id: String,
    pub from: String,
    pub to: String,
    pub media: LinkMedia,
    pub traffic_mbps: u32,
    pub capacity_mbps: u32,
    pub utilization_pct: f32,
    pub latency_ms: f32,
    pub packet_loss_pct: f32,
    pub state: TrafficState,
}

/// Status koneksi pelanggan ("online" end-to-end).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomerStatus {
    pub node_id: String,
    pub physical_up: bool,
    pub ip_valid: bool,
    pub gateway_ok: bool,
    pub route_to_internet: bool,
    pub nat_ok: bool,
    pub dns_ok: bool,
    pub online: bool,
}

/// Hitung path terpendek (node_id list) dan cek apakah ada masalah L1/L2 di tiap hop.
fn find_path(
    state: &NetworkState,
    src_id: &str,
    dst_id: &str,
) -> (Vec<String>, Option<PingFailReason>, String) {
    if src_id == dst_id {
        return (vec![src_id.to_string()], None, src_id.to_string());
    }

    // Pertama coba jalur sehat (link UP/Degraded + VLAN cocok).
    if let Some(path) = bfs_path(state, src_id, dst_id, true) {
        return (path, None, dst_id.to_string());
    }

    // Bila tidak ada jalur sehat, cari jalur fisik apa adanya untuk diagnosa penyebab.
    if let Some(path) = bfs_path(state, src_id, dst_id, false) {
        for win in path.windows(2) {
            let (a, b) = (&win[0], &win[1]);
            if let Some(link) = state.link_between(a, b) {
                if link.status == LinkStatus::Down {
                    return (path.clone(), Some(PingFailReason::LinkDown), a.clone());
                }
                if !link_vlan_ok(state, link) {
                    return (path.clone(), Some(PingFailReason::VlanMismatch), a.clone());
                }
            }
        }
        return (
            path,
            Some(PingFailReason::HostUnreachable),
            src_id.to_string(),
        );
    }

    (
        vec![src_id.to_string()],
        Some(PingFailReason::NoRoute),
        src_id.to_string(),
    )
}

fn bfs_path(
    state: &NetworkState,
    src: &str,
    dst: &str,
    require_healthy: bool,
) -> Option<Vec<String>> {
    let mut visited: HashSet<&str> = HashSet::new();
    let mut parent: HashMap<&str, &str> = HashMap::new();
    let mut queue: VecDeque<&str> = VecDeque::new();
    visited.insert(src);
    queue.push_back(src);

    while let Some(cur) = queue.pop_front() {
        if cur == dst {
            let mut path = vec![dst.to_string()];
            let mut node = dst;
            while let Some(&prev) = parent.get(node) {
                path.push(prev.to_string());
                node = prev;
            }
            path.reverse();
            return Some(path);
        }
        for link in state.links_of(cur) {
            if require_healthy && (link.status == LinkStatus::Down || !link_vlan_ok(state, link)) {
                continue;
            }
            let Some((peer, _, _)) = link.peer_of(cur) else {
                continue;
            };
            if visited.insert(peer) {
                parent.insert(peer, cur);
                queue.push_back(peer);
            }
        }
    }
    None
}

fn link_vlan_ok(state: &NetworkState, link: &super::model::NetworkLink) -> bool {
    let (Some(a_node), Some(b_node)) = (state.node(&link.from), state.node(&link.to)) else {
        return false;
    };
    let (Some(a_if), Some(b_if)) = (
        a_node.interface(&link.from_iface),
        b_node.interface(&link.to_iface),
    ) else {
        return false;
    };
    if !a_if.enabled || !b_if.enabled {
        return false;
    }
    match (a_if.mode, b_if.mode) {
        (PortMode::Access, PortMode::Access) => a_if.vlan == b_if.vlan,
        (PortMode::Access, PortMode::Trunk) => b_if.allowed_vlans.contains(&a_if.vlan),
        (PortMode::Trunk, PortMode::Access) => a_if.allowed_vlans.contains(&b_if.vlan),
        (PortMode::Trunk, PortMode::Trunk) => a_if
            .allowed_vlans
            .iter()
            .any(|v| b_if.allowed_vlans.contains(v)),
    }
}

fn has_ip_conflict_for(state: &NetworkState, node: &NetworkNode) -> bool {
    for iface in &node.interfaces {
        if !iface.enabled {
            continue;
        }
        let Some(cidr) = iface.ip else {
            continue;
        };
        let count = state
            .nodes
            .iter()
            .flat_map(|n| n.interfaces.iter())
            .filter(|other| {
                other.enabled
                    && other.vlan == iface.vlan
                    && other.ip.is_some_and(|c| c.addr() == cidr.addr())
            })
            .count();
        if count > 1 {
            return true;
        }
    }
    false
}

fn link_latency_and_loss(link: &super::model::NetworkLink) -> (f32, f32, TrafficState) {
    if link.status == LinkStatus::Down {
        return (0.0, 100.0, TrafficState::Down);
    }
    let util = link.utilization_pct();
    if util > 100.0 {
        let overload = util - 100.0;
        let latency = link.base_latency_ms * 4.0 + overload * 0.8;
        let loss = (overload * 0.5).clamp(5.0, 80.0);
        (latency, loss, TrafficState::Overloaded)
    } else if util > 90.0 {
        let extra = (util - 90.0) * 1.5;
        let latency = link.base_latency_ms * 2.0 + extra;
        (latency, 0.0, TrafficState::Congested)
    } else {
        let latency = link.base_latency_ms * (1.0 + util / 200.0);
        let state = if link.status == LinkStatus::Degraded {
            TrafficState::Congested
        } else {
            TrafficState::Normal
        };
        (latency, 0.0, state)
    }
}

/// Simulasi `ping(src, dst)` dari node sumber ke IP tujuan.
///
/// DNS bukan urusan ping IP: selama jalur fisik, VLAN, subnet, gateway, dan
/// tidak ada konflik IP, ping ke IP tetap berhasil meskipun DNS salah.
pub fn ping(state: &NetworkState, src_id: &str, dst_ip: Ipv4Addr) -> PingResult {
    let Some(src_node) = state.node(src_id) else {
        return PingResult {
            ok: false,
            src: src_id.to_string(),
            dst: dst_ip,
            target_node: None,
            hops: 0,
            rtt_ms: None,
            reason: Some(PingFailReason::SourceNotFound),
        };
    };

    let Some(src_iface) = src_node
        .interfaces
        .iter()
        .find(|i| i.enabled && i.ip.is_some())
    else {
        return PingResult {
            ok: false,
            src: src_id.to_string(),
            dst: dst_ip,
            target_node: None,
            hops: 0,
            rtt_ms: None,
            reason: Some(PingFailReason::NoInterface),
        };
    };
    let src_cidr = src_iface.ip.expect("checked is_some");

    if has_ip_conflict_for(state, src_node) {
        return PingResult {
            ok: false,
            src: src_id.to_string(),
            dst: dst_ip,
            target_node: None,
            hops: 0,
            rtt_ms: None,
            reason: Some(PingFailReason::IpConflict),
        };
    }

    // Cek gateway jika tujuan berada di luar subnet langsung.
    let same_subnet = src_cidr.contains(dst_ip);
    if !same_subnet {
        let gw_ok = match src_iface.gateway {
            Some(gw) => src_cidr.contains(gw) && gw != src_cidr.addr(),
            None => src_iface
                .routes
                .iter()
                .any(|r| r.destination.contains(dst_ip)),
        };
        if !gw_ok {
            let reason = if src_iface.gateway.is_some() {
                PingFailReason::BadGateway
            } else {
                PingFailReason::NoRoute
            };
            return PingResult {
                ok: false,
                src: src_id.to_string(),
                dst: dst_ip,
                target_node: None,
                hops: 0,
                rtt_ms: None,
                reason: Some(reason),
            };
        }
    }

    let Some((dst_node, _)) = state.find_by_ip(dst_ip) else {
        return PingResult {
            ok: false,
            src: src_id.to_string(),
            dst: dst_ip,
            target_node: None,
            hops: 0,
            rtt_ms: None,
            reason: Some(PingFailReason::HostUnreachable),
        };
    };

    if has_ip_conflict_for(state, dst_node) {
        return PingResult {
            ok: false,
            src: src_id.to_string(),
            dst: dst_ip,
            target_node: Some(dst_node.id.clone()),
            hops: 0,
            rtt_ms: None,
            reason: Some(PingFailReason::IpConflict),
        };
    }

    let (path, fail, _) = find_path(state, src_id, &dst_node.id);
    if let Some(reason) = fail {
        return PingResult {
            ok: false,
            src: src_id.to_string(),
            dst: dst_ip,
            target_node: Some(dst_node.id.clone()),
            hops: path.len().saturating_sub(1),
            rtt_ms: None,
            reason: Some(reason),
        };
    }

    let mut total_rtt = 0.0_f32;
    for win in path.windows(2) {
        if let Some(link) = state.link_between(&win[0], &win[1]) {
            let (lat, loss, _) = link_latency_and_loss(link);
            total_rtt += lat * 2.0;
            if loss >= 50.0 {
                return PingResult {
                    ok: false,
                    src: src_id.to_string(),
                    dst: dst_ip,
                    target_node: Some(dst_node.id.clone()),
                    hops: path.len().saturating_sub(1),
                    rtt_ms: None,
                    reason: Some(PingFailReason::PacketLoss),
                };
            }
        }
    }

    PingResult {
        ok: true,
        src: src_id.to_string(),
        dst: dst_ip,
        target_node: Some(dst_node.id.clone()),
        hops: path.len().saturating_sub(1),
        rtt_ms: Some((total_rtt * 10.0).round() / 10.0),
        reason: None,
    }
}

/// Simulasi `traceroute(src, dst)`: daftar hop berurutan, berhenti di hop bermasalah.
pub fn traceroute(state: &NetworkState, src_id: &str, dst_ip: Ipv4Addr) -> TracerouteResult {
    let Some((dst_node, _)) = state.find_by_ip(dst_ip) else {
        let ping_res = ping(state, src_id, dst_ip);
        return TracerouteResult {
            src: src_id.to_string(),
            dst: dst_ip,
            hops: vec![TraceHop {
                index: 1,
                node_id: src_id.to_string(),
                ip: state.node(src_id).and_then(NetworkNode::primary_ip),
                rtt_ms: None,
                ok: false,
                reason: ping_res.reason,
            }],
            reached: false,
            fail_reason: ping_res.reason,
        };
    };

    let (path, path_fail, fail_node) = find_path(state, src_id, &dst_node.id);
    let mut hops = Vec::new();
    let mut acc_rtt = 0.0_f32;
    let mut reached = false;
    let mut fail_reason = path_fail;

    for (idx, node_id) in path.iter().enumerate() {
        let node = state.node(node_id);
        let ip = node.and_then(NetworkNode::primary_ip);
        if idx > 0
            && let Some(link) = state.link_between(&path[idx - 1], node_id)
        {
            let (lat, _, _) = link_latency_and_loss(link);
            acc_rtt += lat * 2.0;
        }
        let stopped_here = path_fail.is_some() && *node_id == fail_node;
        hops.push(TraceHop {
            index: (idx + 1) as u8,
            node_id: node_id.clone(),
            ip,
            rtt_ms: (!stopped_here).then_some((acc_rtt * 10.0).round() / 10.0),
            ok: !stopped_here,
            reason: stopped_here.then_some(path_fail).flatten(),
        });
        if stopped_here {
            break;
        }
        if *node_id == dst_node.id && path_fail.is_none() {
            reached = true;
            fail_reason = None;
        }
    }

    TracerouteResult {
        src: src_id.to_string(),
        dst: dst_ip,
        hops,
        reached,
        fail_reason,
    }
}

/// Simulasi `resolve_dns(src, domain)` memakai resolver DNS milik node sumber.
pub fn resolve_dns(state: &NetworkState, src_id: &str, domain: &str) -> DnsResult {
    let Some(src_node) = state.node(src_id) else {
        return DnsResult {
            ok: false,
            domain: domain.to_string(),
            server: None,
            resolved_ip: None,
            fail_reason: Some(DnsFailReason::DnsUnreachable),
        };
    };
    let dns_ip = src_node
        .interfaces
        .iter()
        .filter(|i| i.enabled)
        .find_map(|i| i.dns.first().copied());
    let Some(server) = dns_ip else {
        return DnsResult {
            ok: false,
            domain: domain.to_string(),
            server: None,
            resolved_ip: None,
            fail_reason: Some(DnsFailReason::NoDnsConfigured),
        };
    };

    let ping_res = ping(state, src_id, server);
    if !ping_res.ok {
        return DnsResult {
            ok: false,
            domain: domain.to_string(),
            server: Some(server),
            resolved_ip: None,
            fail_reason: Some(DnsFailReason::DnsUnreachable),
        };
    }

    let Some((server_node, _)) = state.find_by_ip(server) else {
        return DnsResult {
            ok: false,
            domain: domain.to_string(),
            server: Some(server),
            resolved_ip: None,
            fail_reason: Some(DnsFailReason::NotDnsServer),
        };
    };

    if !server_node.is_dns_server() {
        return DnsResult {
            ok: false,
            domain: domain.to_string(),
            server: Some(server),
            resolved_ip: None,
            fail_reason: Some(DnsFailReason::NotDnsServer),
        };
    }

    let key = domain.trim().to_ascii_lowercase();
    match server_node.dns_records.get(&key) {
        Some(&ip) => DnsResult {
            ok: true,
            domain: key,
            server: Some(server),
            resolved_ip: Some(ip),
            fail_reason: None,
        },
        None => DnsResult {
            ok: false,
            domain: key,
            server: Some(server),
            resolved_ip: None,
            fail_reason: Some(DnsFailReason::DomainNotFound),
        },
    }
}

/// Hitung statistik pemakaian trafik, latensi, dan packet loss untuk semua link.
pub fn traffic(state: &NetworkState) -> Vec<LinkTraffic> {
    state
        .links
        .iter()
        .map(|link| {
            let (latency_ms, packet_loss_pct, state_kind) = link_latency_and_loss(link);
            LinkTraffic {
                link_id: link.id.clone(),
                from: link.from.clone(),
                to: link.to.clone(),
                media: link.media,
                traffic_mbps: link.traffic_mbps,
                capacity_mbps: link.capacity_mbps,
                utilization_pct: (link.utilization_pct() * 10.0).round() / 10.0,
                latency_ms: (latency_ms * 10.0).round() / 10.0,
                packet_loss_pct: (packet_loss_pct * 10.0).round() / 10.0,
                state: state_kind,
            }
        })
        .collect()
}

/// Evaluasi apakah pelanggan dianggap "online" secara end-to-end.
pub fn customer_online(state: &NetworkState, customer_id: &str) -> CustomerStatus {
    let Some(cust) = state.node(customer_id) else {
        return CustomerStatus {
            node_id: customer_id.to_string(),
            physical_up: false,
            ip_valid: false,
            gateway_ok: false,
            route_to_internet: false,
            nat_ok: false,
            dns_ok: false,
            online: false,
        };
    };

    let iface = cust.interfaces.iter().find(|i| i.enabled && i.ip.is_some());
    let ip_valid = iface.and_then(|i| i.ip).is_some_and(|c| c.is_usable_lan())
        && !has_ip_conflict_for(state, cust);

    let gateway_ok = iface.is_some_and(|i| {
        if let (Some(cidr), Some(gw)) = (i.ip, i.gateway) {
            cidr.contains(gw) && gw != cidr.addr() && state.find_by_ip(gw).is_some()
        } else {
            false
        }
    });

    let inet_node = state.nodes.iter().find(|n| n.kind == NodeKind::Internet);
    let (physical_up, route_to_internet) = match inet_node {
        Some(inet) => {
            let (path, fail, _) = find_path(state, customer_id, &inet.id);
            let phys = path.len() > 1 && fail != Some(PingFailReason::LinkDown);
            let routed = fail.is_none();
            (phys, routed)
        }
        None => (false, false),
    };

    let nat_ok = if state.uses_public_ip
        || iface
            .and_then(|i| i.ip)
            .is_some_and(|c| !is_private_ipv4(c.addr()))
    {
        true
    } else {
        state
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Router)
            .any(|r| r.uses_public_ip || r.interfaces.iter().any(|i| i.enabled && i.nat))
    };

    let dns_ok = resolve_dns(state, customer_id, INTRANET_HOST).ok;
    let online = physical_up && ip_valid && gateway_ok && route_to_internet && nat_ok && dns_ok;

    CustomerStatus {
        node_id: customer_id.to_string(),
        physical_up,
        ip_valid,
        gateway_ok,
        route_to_internet,
        nat_ok,
        dns_ok,
        online,
    }
}
