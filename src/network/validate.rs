//! Kode validasi logika jaringan sesuai SPESIFIKASI-AI.md Bagian 11.
//!
//! Milestone 1 mengimplementasikan aturan yang dipakai insiden DNS salah:
//! IP_FORMAT, SUBNET_OVERLAP, dan DNS_REACHABLE. Aturan lain sudah punya
//! kode stabil dan kunci penjelasan; implementasinya menyusul Milestone 2.

use std::net::Ipv4Addr;
use std::str::FromStr;

use super::model::{Ipv4Cidr, KNOWN_DNS_SERVERS, RouterConfig, UPSTREAM_GATEWAY, upstream_cidr};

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

/// Satu pelanggaran validasi. Field berisi ID stabil (`lan`, `dns`, ...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub code: ValidationCode,
    pub field: &'static str,
    pub params: Vec<(&'static str, String)>,
    pub detail: IssueDetail,
}

impl ValidationIssue {
    pub fn new(code: ValidationCode, field: &'static str) -> Self {
        Self {
            code,
            field,
            params: Vec::new(),
            detail: IssueDetail::General,
        }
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

/// Apakah `dns` benar-benar resolver yang ada dan terjangkau dari router.
///
/// - Harus ada di daftar resolver yang dikenal topologi (bukan sekadar format IP).
/// - Bila satu subnet dengan LAN, terjangkau langsung di L2.
/// - Bila di luar LAN, butuh gateway hulu yang aktif (rute default).
pub fn check_dns_reachable(
    dns: Ipv4Addr,
    lan: Ipv4Cidr,
    known_dns: &[Ipv4Addr],
    upstream_up: bool,
) -> Result<(), DnsUnreachableReason> {
    if !known_dns.contains(&dns) {
        return Err(DnsUnreachableReason::NoServer);
    }
    // Resolver di subnet LAN terjangkau langsung di L2.
    if lan.contains(dns) {
        return Ok(());
    }
    // Resolver privat di luar LAN tidak punya rute lewat gateway ISP.
    if dns.is_private() {
        return Err(DnsUnreachableReason::NoRoute);
    }
    // Resolver publik terjangkau lewat gateway hulu bila link-nya aktif.
    if upstream_up {
        Ok(())
    } else {
        Err(DnsUnreachableReason::NoRoute)
    }
}

/// Validasi isian form router tepi. Mengembalikan config baru bila semua
/// aturan logika terpenuhi, atau daftar pelanggaran beserta penjelasannya.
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

    if issues.is_empty() {
        Ok(RouterConfig {
            lan: lan.expect("issue kosong berarti LAN valid"),
            gateway: UPSTREAM_GATEWAY,
            dns: dns.expect("issue kosong berarti DNS valid"),
        })
    } else {
        Err(issues)
    }
}

/// Validasi config yang sudah tersusun (dipakai dashboard/simulasi).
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
