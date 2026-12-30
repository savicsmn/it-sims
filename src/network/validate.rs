//! Kode validasi logika jaringan sesuai SPESIFIKASI-AI.md Bagian 11.
//!
//! Implementasi aturan tiap kode dikerjakan Milestone 2.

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
}
