//! Model jaringan murni sesuai SPESIFIKASI-AI.md Bagian 10.
//!
//! `NetworkState` adalah graf node (router, switch, OLT, AP, server, pelanggan,
//! tower, backbone, internet) dan link (LAN/fiber/wireless). Tidak bergantung
//! pada Bevy UI agar bisa di-unit-test tanpa jendela atau GPU.
//!
//! Tipe dan konstanta Milestone 1 (`Ipv4Cidr`, `RouterConfig`, dsb.) tetap
//! dipertahankan agar tes dan alur M1 tetap kompatibel.

use std::collections::BTreeMap;
use std::fmt;
use std::net::Ipv4Addr;
use std::str::FromStr;

use bevy::prelude::Resource;

/// Alamat IPv4 dengan panjang prefix (CIDR), mis. `10.77.3.1/24`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ipv4Cidr {
    addr: Ipv4Addr,
    prefix: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CidrError {
    MissingPrefix,
    InvalidIp(String),
    InvalidPrefix(String),
}

impl fmt::Display for CidrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPrefix => write!(f, "prefix /8 sampai /30 wajib ditulis"),
            Self::InvalidIp(value) => write!(f, "alamat IPv4 tidak valid: {value}"),
            Self::InvalidPrefix(value) => write!(f, "prefix tidak valid: {value}"),
        }
    }
}

impl Ipv4Cidr {
    pub fn new(addr: Ipv4Addr, prefix: u8) -> Result<Self, CidrError> {
        if prefix > 32 {
            return Err(CidrError::InvalidPrefix(prefix.to_string()));
        }
        Ok(Self { addr, prefix })
    }

    /// Konstruktor konstanta internal tanpa panic: prefix di
    /// luar 0..=32 dijepit. Input pemain tetap lewat `new`/parse
    /// agar error validasinya tidak ditelan.
    pub const fn new_clamped(addr: Ipv4Addr, prefix: u8) -> Self {
        Self {
            addr,
            prefix: if prefix > 32 { 32 } else { prefix },
        }
    }

    pub const fn addr(self) -> Ipv4Addr {
        self.addr
    }

    pub const fn prefix(self) -> u8 {
        self.prefix
    }

    fn mask(self) -> u32 {
        if self.prefix == 0 {
            0
        } else {
            u32::MAX << (32 - self.prefix as u32)
        }
    }

    pub fn network(self) -> Ipv4Addr {
        Ipv4Addr::from(u32::from(self.addr) & self.mask())
    }

    pub fn broadcast(self) -> Ipv4Addr {
        Ipv4Addr::from((u32::from(self.addr) & self.mask()) | !self.mask())
    }

    /// True bila `ip` berada di subnet ini.
    pub fn contains(self, ip: Ipv4Addr) -> bool {
        (u32::from(ip) & self.mask()) == (u32::from(self.addr) & self.mask())
    }

    /// True bila dua subnet beririsan.
    pub fn overlaps(self, other: Self) -> bool {
        self.contains(other.network()) || other.contains(self.network())
    }

    /// Prefix LAN yang diizinkan /8–/30, alamat host bukan network/broadcast.
    pub fn is_usable_lan(self) -> bool {
        (8..=30).contains(&self.prefix)
            && self.addr != self.network()
            && self.addr != self.broadcast()
    }

    /// True bila alamat IP termasuk blok privat RFC 1918 atau CGNAT.
    pub fn is_private_ip(self) -> bool {
        is_private_ipv4(self.addr)
    }
}

/// True bila alamat IPv4 adalah RFC 1918 privat.
pub fn is_private_ipv4(ip: Ipv4Addr) -> bool {
    ip.is_private()
}

impl fmt::Display for Ipv4Cidr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.addr, self.prefix)
    }
}

impl FromStr for Ipv4Cidr {
    type Err = CidrError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let text = input.trim();
        let (ip_part, prefix_part) = text.split_once('/').ok_or(CidrError::MissingPrefix)?;
        let addr =
            Ipv4Addr::from_str(ip_part).map_err(|_| CidrError::InvalidIp(ip_part.to_string()))?;
        let prefix: u8 = prefix_part
            .parse()
            .map_err(|_| CidrError::InvalidPrefix(prefix_part.to_string()))?;
        Self::new(addr, prefix)
    }
}

/// Subnet jaringan hulu dan gateway-nya.
pub const UPSTREAM_GATEWAY: Ipv4Addr = Ipv4Addr::new(100, 64, 0, 1);
/// Resolver DNS lokal di LAN NOC.
pub const LOCAL_DNS: Ipv4Addr = Ipv4Addr::new(10, 77, 3, 53);
/// Resolver DNS publik ISP yang terjangkau lewat gateway hulu.
pub const PUBLIC_DNS: Ipv4Addr = Ipv4Addr::new(198, 51, 100, 53);
/// Daftar resolver yang benar-benar ada di topologi Milestone 1.
pub const KNOWN_DNS_SERVERS: [Ipv4Addr; 2] = [LOCAL_DNS, PUBLIC_DNS];
/// Nama host intranet yang dipakai untuk uji resolusi.
pub const INTRANET_HOST: &str = "intranet.sims";
/// IP host intranet yang dikembalikan resolver.
pub const INTRANET_IP: Ipv4Addr = Ipv4Addr::new(10, 77, 3, 10);

pub fn upstream_cidr() -> Ipv4Cidr {
    Ipv4Cidr::new_clamped(UPSTREAM_GATEWAY, 24)
}

/// Konfigurasi router tepi ringkas (kompatibilitas M1).
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct RouterConfig {
    /// Alamat LAN router beserta prefix, mis. `10.77.3.1/24`.
    pub lan: Ipv4Cidr,
    /// Gateway hulu.
    pub gateway: Ipv4Addr,
    /// DNS yang diiklankan ke klien.
    pub dns: Ipv4Addr,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self::healthy()
    }
}

impl RouterConfig {
    /// Config sehat: LAN `10.77.3.1/24`, DNS server lokal.
    pub fn healthy() -> Self {
        Self {
            lan: Ipv4Cidr::new_clamped(Ipv4Addr::new(10, 77, 3, 1), 24),
            gateway: UPSTREAM_GATEWAY,
            dns: LOCAL_DNS,
        }
    }

    /// Config awal tiap hari: DNS diisi alamat yang tidak melayani resolusi.
    pub fn faulty(day: u32) -> Self {
        Self {
            dns: wrong_dns_for_day(day),
            ..Self::healthy()
        }
    }
}

/// Variasi DNS salah yang berulang tiap tiga hari.
pub fn wrong_dns_for_day(day: u32) -> Ipv4Addr {
    match day % 3 {
        0 => Ipv4Addr::new(192, 0, 2, 77),
        1 => Ipv4Addr::new(10, 77, 3, 99),
        _ => Ipv4Addr::new(203, 0, 113, 53),
    }
}

// ============================================================================
// Model graf jaringan penuh (Milestone 2 — SPESIFIKASI-AI.md Bagian 10)
// ============================================================================

/// Identifier unik node di graf jaringan.
pub type NodeId = String;

/// Jenis node jaringan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    Router,
    Switch,
    Olt,
    Ap,
    Server,
    Customer,
    Tower,
    Backbone,
    Internet,
}

impl NodeKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Router => "router",
            Self::Switch => "switch",
            Self::Olt => "olt",
            Self::Ap => "ap",
            Self::Server => "server",
            Self::Customer => "customer",
            Self::Tower => "tower",
            Self::Backbone => "backbone",
            Self::Internet => "internet",
        }
    }
}

/// Media fisik link antar node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkMedia {
    Lan,
    Fiber,
    Wireless,
}

impl LinkMedia {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lan => "LAN",
            Self::Fiber => "Fiber",
            Self::Wireless => "Wireless",
        }
    }
}

/// Status operasional link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkStatus {
    Up,
    Down,
    Degraded,
}

impl LinkStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Up => "UP",
            Self::Down => "DOWN",
            Self::Degraded => "DEGRADED",
        }
    }
}

/// Mode port switch/router/OLT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PortMode {
    #[default]
    Access,
    Trunk,
}

impl PortMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Access => "access",
            Self::Trunk => "trunk",
        }
    }
}

/// Rentang DHCP pool pada sebuah interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DhcpPool {
    pub start: Ipv4Addr,
    pub end: Ipv4Addr,
    /// Alamat IP statis di subnet yang tidak boleh masuk pool.
    pub static_ips: Vec<Ipv4Addr>,
}

/// Entri rute statis pada node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticRoute {
    pub destination: Ipv4Cidr,
    pub next_hop: Ipv4Addr,
}

/// Kelas jaminan bandwidth QoS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QosClass {
    pub name: String,
    pub guaranteed_mbps: u32,
    pub max_mbps: u32,
}

/// Konfigurasi radio wireless untuk Access Point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApConfig {
    pub ssid: String,
    pub channel: u8,
    pub power_dbm: u8,
    pub band_24ghz: bool,
}

/// Profil optik PON pada OLT.
#[derive(Debug, Clone, PartialEq)]
pub struct PonProfile {
    pub name: String,
    pub max_attenuation_db: f32,
    pub max_clients: u32,
}

/// Batas kapasitas perangkat sesuai model alat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeCapacity {
    pub max_clients: u32,
    pub max_ports: u32,
    pub max_throughput_mbps: u32,
}

impl Default for NodeCapacity {
    fn default() -> Self {
        Self {
            max_clients: 256,
            max_ports: 24,
            max_throughput_mbps: 1_000,
        }
    }
}

/// Konfigurasi satu interface jaringan pada node.
#[derive(Debug, Clone, PartialEq)]
pub struct InterfaceConfig {
    pub name: String,
    pub enabled: bool,
    pub ip: Option<Ipv4Cidr>,
    /// VLAN ID (1–4094).
    pub vlan: u16,
    pub mode: PortMode,
    /// Daftar VLAN yang dibawa saat mode Trunk.
    pub allowed_vlans: Vec<u16>,
    pub gateway: Option<Ipv4Addr>,
    pub dns: Vec<Ipv4Addr>,
    pub dhcp_pool: Option<DhcpPool>,
    pub nat: bool,
    pub routes: Vec<StaticRoute>,
    pub qos: Vec<QosClass>,
    pub ap: Option<ApConfig>,
    pub pon_profile: Option<PonProfile>,
}

impl InterfaceConfig {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            enabled: true,
            ip: None,
            vlan: 1,
            mode: PortMode::Access,
            allowed_vlans: Vec::new(),
            gateway: None,
            dns: Vec::new(),
            dhcp_pool: None,
            nat: false,
            routes: Vec::new(),
            qos: Vec::new(),
            ap: None,
            pon_profile: None,
        }
    }

    pub fn with_ip(mut self, cidr: Ipv4Cidr) -> Self {
        self.ip = Some(cidr);
        self
    }

    pub fn with_vlan(mut self, vlan: u16) -> Self {
        self.vlan = vlan;
        self
    }

    pub fn with_mode(mut self, mode: PortMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_allowed_vlans(mut self, vlans: Vec<u16>) -> Self {
        self.allowed_vlans = vlans;
        self
    }

    pub fn with_gateway(mut self, gw: Ipv4Addr) -> Self {
        self.gateway = Some(gw);
        self
    }

    pub fn with_dns(mut self, dns: Vec<Ipv4Addr>) -> Self {
        self.dns = dns;
        self
    }

    pub fn with_nat(mut self, nat: bool) -> Self {
        self.nat = nat;
        self
    }

    /// Cek apakah interface membawa VLAN tertentu (access: sama persis; trunk: ada di daftar).
    pub fn carries_vlan(&self, vlan: u16) -> bool {
        match self.mode {
            PortMode::Access => self.vlan == vlan,
            PortMode::Trunk => self.allowed_vlans.contains(&vlan),
        }
    }
}

/// Node dalam graf jaringan.
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkNode {
    pub id: NodeId,
    pub label: String,
    pub kind: NodeKind,
    pub device_model: String,
    pub interfaces: Vec<InterfaceConfig>,
    pub capacity: NodeCapacity,
    pub active_clients: u32,
    pub uses_public_ip: bool,
    /// ID AP tetangga untuk pemeriksaan tabrakan channel wireless.
    pub adjacent_ap_ids: Vec<NodeId>,
    /// Tabel catatan DNS jika node berfungsi sebagai DNS resolver.
    pub dns_records: BTreeMap<String, Ipv4Addr>,
    /// Status kebersihan konektor optik (untuk aturan FIBER_ATTENUATION).
    pub connector_clean: bool,
    /// Posisi normalisasi (0.0..1.0) di peta jaringan.
    pub pos_x: f32,
    pub pos_y: f32,
}

impl NetworkNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>, kind: NodeKind) -> Self {
        let id = id.into();
        let label = label.into();
        Self {
            id,
            label,
            kind,
            device_model: String::new(),
            interfaces: Vec::new(),
            capacity: NodeCapacity::default(),
            active_clients: 0,
            uses_public_ip: false,
            adjacent_ap_ids: Vec::new(),
            dns_records: BTreeMap::new(),
            connector_clean: true,
            pos_x: 0.5,
            pos_y: 0.5,
        }
    }

    pub fn interface(&self, name: &str) -> Option<&InterfaceConfig> {
        self.interfaces.iter().find(|iface| iface.name == name)
    }

    pub fn interface_mut(&mut self, name: &str) -> Option<&mut InterfaceConfig> {
        self.interfaces.iter_mut().find(|iface| iface.name == name)
    }

    pub fn primary_ip(&self) -> Option<Ipv4Addr> {
        self.interfaces
            .iter()
            .filter(|i| i.enabled)
            .find_map(|i| i.ip.map(Ipv4Cidr::addr))
    }

    pub fn is_dns_server(&self) -> bool {
        !self.dns_records.is_empty()
    }
}

/// Link fisik atau wireless yang menghubungkan dua interface node.
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkLink {
    pub id: String,
    pub from: NodeId,
    pub from_iface: String,
    pub to: NodeId,
    pub to_iface: String,
    pub media: LinkMedia,
    pub capacity_mbps: u32,
    pub traffic_mbps: u32,
    pub status: LinkStatus,
    /// Redaman total (dB) untuk link fiber.
    pub attenuation_db: f32,
    /// Channel radio (untuk link wireless).
    pub channel: Option<u8>,
    /// Latensi dasar link (ms) saat tidak padat.
    pub base_latency_ms: f32,
}

impl NetworkLink {
    pub fn connects(&self, node_id: &str) -> bool {
        self.from == node_id || self.to == node_id
    }

    pub fn peer_of(&self, node_id: &str) -> Option<(&str, &str, &str)> {
        if self.from == node_id {
            Some((&self.to, &self.from_iface, &self.to_iface))
        } else if self.to == node_id {
            Some((&self.from, &self.to_iface, &self.from_iface))
        } else {
            None
        }
    }

    pub fn utilization_pct(&self) -> f32 {
        if self.capacity_mbps == 0 {
            return if self.traffic_mbps > 0 { 100.0 } else { 0.0 };
        }
        (self.traffic_mbps as f32 / self.capacity_mbps as f32) * 100.0
    }
}

/// Level keparahan entri log jaringan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERR",
        }
    }
}

/// Satu entri log kejadian jaringan untuk terminal dan dashboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkLogEntry {
    pub timestamp: String,
    pub node_id: String,
    pub level: LogLevel,
    pub message: String,
}

/// Graf jaringan lengkap beserta log dan kebijakan IP perusahaan.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct NetworkState {
    pub nodes: Vec<NetworkNode>,
    pub links: Vec<NetworkLink>,
    pub logs: Vec<NetworkLogEntry>,
    /// True jika perusahaan mengalokasikan IP publik langsung ke LAN (tanpa NAT).
    pub uses_public_ip: bool,
}

impl Default for NetworkState {
    fn default() -> Self {
        Self::default_noc_topology()
    }
}

impl NetworkState {
    pub fn empty() -> Self {
        Self {
            nodes: Vec::new(),
            links: Vec::new(),
            logs: Vec::new(),
            uses_public_ip: false,
        }
    }

    pub fn node(&self, id: &str) -> Option<&NetworkNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn node_mut(&mut self, id: &str) -> Option<&mut NetworkNode> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    pub fn link(&self, id: &str) -> Option<&NetworkLink> {
        self.links.iter().find(|l| l.id == id)
    }

    pub fn link_mut(&mut self, id: &str) -> Option<&mut NetworkLink> {
        self.links.iter_mut().find(|l| l.id == id)
    }

    pub fn links_of(&self, node_id: &str) -> Vec<&NetworkLink> {
        self.links.iter().filter(|l| l.connects(node_id)).collect()
    }

    pub fn link_between(&self, a: &str, b: &str) -> Option<&NetworkLink> {
        self.links
            .iter()
            .find(|l| (l.from == a && l.to == b) || (l.from == b && l.to == a))
    }

    /// Cari node dan interface aktif yang memegang alamat IP tertentu.
    pub fn find_by_ip(&self, ip: Ipv4Addr) -> Option<(&NetworkNode, &InterfaceConfig)> {
        for node in &self.nodes {
            for iface in &node.interfaces {
                if iface.enabled
                    && let Some(cidr) = iface.ip
                    && cidr.addr() == ip
                {
                    return Some((node, iface));
                }
            }
        }
        None
    }

    /// Tambah entri log baru (dibatasi 64 entri terbaru agar memori stabil).
    pub fn push_log(
        &mut self,
        timestamp: impl Into<String>,
        node_id: impl Into<String>,
        level: LogLevel,
        message: impl Into<String>,
    ) {
        if self.logs.len() >= 64 {
            self.logs.remove(0);
        }
        self.logs.push(NetworkLogEntry {
            timestamp: timestamp.into(),
            node_id: node_id.into(),
            level,
            message: message.into(),
        });
    }

    /// Sinkronkan perubahan `RouterConfig` (kompatibilitas M1) ke node `router-core`.
    pub fn sync_from_router_config(&mut self, cfg: &RouterConfig) {
        if let Some(router) = self.node_mut("router-core") {
            if let Some(lan) = router.interface_mut("ether2-lan") {
                lan.ip = Some(cfg.lan);
                lan.dns = vec![cfg.dns];
            }
            if let Some(wan) = router.interface_mut("ether1-wan") {
                wan.gateway = Some(cfg.gateway);
            }
        }
        if let Some(client) = self.node_mut("client-1")
            && let Some(eth) = client.interface_mut("eth0")
        {
            eth.dns = vec![cfg.dns];
            // Jika LAN berubah, sesuaikan gateway klien ke IP router baru agar
            // uji M1 (ubah LAN ke subnet bebas + DNS publik) tetap logis.
            let old_gw = eth.gateway;
            let new_gw = cfg.lan.addr();
            if old_gw != Some(new_gw) {
                eth.gateway = Some(new_gw);
                let host_octet = if new_gw.octets()[3] == 20 { 21 } else { 20 };
                let o = new_gw.octets();
                if let Ok(client_cidr) = Ipv4Cidr::new(
                    Ipv4Addr::new(o[0], o[1], o[2], host_octet),
                    cfg.lan.prefix(),
                ) {
                    eth.ip = Some(client_cidr);
                }
            }
        }
    }

    /// Topologi NOC default yang sehat untuk Milestone 2.
    ///
    /// Memakai alamat non-template (`10.77.3.0/24`, VLAN `100`, dsb.) sehingga
    /// semua aturan validasi Bagian 11 lulus sejak awal.
    pub fn default_noc_topology() -> Self {
        let mut state = Self::empty();

        let mut internet = NetworkNode::new("internet", "INTERNET", NodeKind::Internet);
        internet.device_model = "ISP-CORE".into();
        internet.pos_x = 0.08;
        internet.pos_y = 0.25;
        // Node internet adalah hulu, bukan perangkat terbatas: kapasitasnya
        // harus di atas total trafik topologi agar topologi sehat lulus
        // validasi DEVICE_CAPACITY.
        internet.capacity = NodeCapacity {
            max_clients: 100_000,
            max_ports: 1024,
            max_throughput_mbps: 100_000,
        };
        internet
            .dns_records
            .insert("intranet.sims".into(), INTRANET_IP);
        internet
            .dns_records
            .insert("portal.sims".into(), Ipv4Addr::new(198, 51, 100, 10));
        internet.interfaces.push(
            InterfaceConfig::new("uplink0")
                .with_ip(Ipv4Cidr::new_clamped(PUBLIC_DNS, 24))
                .with_vlan(1),
        );
        state.nodes.push(internet);

        let mut backbone = NetworkNode::new("backbone", "Backbone ISP", NodeKind::Backbone);
        backbone.device_model = "Junipir JR-MX900".into();
        backbone.pos_x = 0.24;
        backbone.pos_y = 0.25;
        backbone.capacity = NodeCapacity {
            max_clients: 2000,
            max_ports: 48,
            max_throughput_mbps: 10_000,
        };
        backbone.interfaces.push(
            InterfaceConfig::new("ge-0/0/1")
                .with_ip(Ipv4Cidr::new_clamped(UPSTREAM_GATEWAY, 24))
                .with_vlan(1),
        );
        backbone.interfaces.push(
            InterfaceConfig::new("ge-0/0/2")
                .with_ip(Ipv4Cidr::new_clamped(Ipv4Addr::new(198, 51, 100, 1), 24))
                .with_vlan(1),
        );
        state.nodes.push(backbone);

        let mut router = NetworkNode::new("router-core", "Router Tepi", NodeKind::Router);
        router.device_model = "Junipir JR-MX900".into();
        router.pos_x = 0.42;
        router.pos_y = 0.35;
        router.active_clients = 48;
        router.capacity = NodeCapacity {
            max_clients: 1000,
            max_ports: 24,
            max_throughput_mbps: 10_000,
        };
        let mut wan = InterfaceConfig::new("ether1-wan")
            .with_ip(Ipv4Cidr::new_clamped(Ipv4Addr::new(100, 64, 0, 2), 24))
            .with_gateway(UPSTREAM_GATEWAY)
            .with_nat(true);
        wan.routes.push(StaticRoute {
            destination: Ipv4Cidr::new_clamped(Ipv4Addr::new(0, 0, 0, 0), 0),
            next_hop: UPSTREAM_GATEWAY,
        });
        wan.qos.push(QosClass {
            name: "mgmt".into(),
            guaranteed_mbps: 50,
            max_mbps: 100,
        });
        wan.qos.push(QosClass {
            name: "customers".into(),
            guaranteed_mbps: 400,
            max_mbps: 900,
        });
        router.interfaces.push(wan);

        let mut lan = InterfaceConfig::new("ether2-lan")
            .with_ip(Ipv4Cidr::new_clamped(Ipv4Addr::new(10, 77, 3, 1), 24))
            .with_vlan(100)
            .with_mode(PortMode::Trunk)
            .with_allowed_vlans(vec![100, 200])
            .with_dns(vec![LOCAL_DNS]);
        lan.dhcp_pool = Some(DhcpPool {
            start: Ipv4Addr::new(10, 77, 3, 100),
            end: Ipv4Addr::new(10, 77, 3, 200),
            static_ips: vec![Ipv4Addr::new(10, 77, 3, 1), INTRANET_IP, LOCAL_DNS],
        });
        router.interfaces.push(lan);
        state.nodes.push(router);

        let mut switch = NetworkNode::new("switch-core", "Switch Core", NodeKind::Switch);
        switch.device_model = "Siska Katalis 48G".into();
        switch.pos_x = 0.60;
        switch.pos_y = 0.35;
        switch.capacity = NodeCapacity {
            max_clients: 512,
            max_ports: 48,
            max_throughput_mbps: 10_000,
        };
        switch.interfaces.push(
            InterfaceConfig::new("trunk-router")
                .with_vlan(100)
                .with_mode(PortMode::Trunk)
                .with_allowed_vlans(vec![100, 200]),
        );
        switch.interfaces.push(
            InterfaceConfig::new("port-dns")
                .with_vlan(100)
                .with_mode(PortMode::Access),
        );
        switch.interfaces.push(
            InterfaceConfig::new("port-olt")
                .with_vlan(100)
                .with_mode(PortMode::Trunk)
                .with_allowed_vlans(vec![100, 200]),
        );
        switch.interfaces.push(
            InterfaceConfig::new("port-ap")
                .with_vlan(100)
                .with_mode(PortMode::Access),
        );
        state.nodes.push(switch);

        let mut dns = NetworkNode::new("dns-local", "Server DNS", NodeKind::Server);
        dns.device_model = "RackPro RP-SV2U".into();
        dns.pos_x = 0.60;
        dns.pos_y = 0.72;
        dns.dns_records.insert(INTRANET_HOST.into(), INTRANET_IP);
        dns.dns_records
            .insert("portal.sims".into(), Ipv4Addr::new(198, 51, 100, 10));
        dns.interfaces.push(
            InterfaceConfig::new("eth0")
                .with_ip(Ipv4Cidr::new_clamped(LOCAL_DNS, 24))
                .with_vlan(100)
                .with_gateway(Ipv4Addr::new(10, 77, 3, 1)),
        );
        state.nodes.push(dns);

        let mut olt = NetworkNode::new("olt-1", "OLT GPON", NodeKind::Olt);
        olt.device_model = "Zetia ZX-OLT8".into();
        olt.pos_x = 0.78;
        olt.pos_y = 0.25;
        olt.active_clients = 32;
        olt.capacity = NodeCapacity {
            max_clients: 256,
            max_ports: 8,
            max_throughput_mbps: 2_500,
        };
        let mut pon = InterfaceConfig::new("pon0")
            .with_vlan(100)
            .with_mode(PortMode::Trunk)
            .with_allowed_vlans(vec![100, 200]);
        pon.pon_profile = Some(PonProfile {
            name: "GPON-B+".into(),
            max_attenuation_db: 28.0,
            max_clients: 64,
        });
        olt.interfaces.push(pon);
        olt.interfaces.push(
            InterfaceConfig::new("uplink0")
                .with_vlan(100)
                .with_mode(PortMode::Trunk)
                .with_allowed_vlans(vec![100, 200]),
        );
        state.nodes.push(olt);

        let mut ap = NetworkNode::new("ap-noc", "AP NOC", NodeKind::Ap);
        ap.device_model = "MakroTrik cAP ax".into();
        ap.pos_x = 0.78;
        ap.pos_y = 0.65;
        ap.active_clients = 16;
        ap.capacity = NodeCapacity {
            max_clients: 64,
            max_ports: 2,
            max_throughput_mbps: 1_200,
        };
        let mut wlan = InterfaceConfig::new("wlan0")
            .with_vlan(100)
            .with_mode(PortMode::Access);
        wlan.ap = Some(ApConfig {
            ssid: "NOC-MGMT".into(),
            channel: 1,
            power_dbm: 17,
            band_24ghz: true,
        });
        ap.interfaces.push(wlan);
        ap.interfaces.push(
            InterfaceConfig::new("eth0")
                .with_vlan(100)
                .with_mode(PortMode::Access),
        );
        state.nodes.push(ap);

        let mut client = NetworkNode::new("client-1", "Klien Pelanggan", NodeKind::Customer);
        client.device_model = "Zetia ZX-ONT F663".into();
        client.pos_x = 0.92;
        client.pos_y = 0.25;
        client.interfaces.push(
            InterfaceConfig::new("eth0")
                .with_ip(Ipv4Cidr::new_clamped(Ipv4Addr::new(10, 77, 3, 20), 24))
                .with_vlan(100)
                .with_mode(PortMode::Access)
                .with_gateway(Ipv4Addr::new(10, 77, 3, 1))
                .with_dns(vec![LOCAL_DNS]),
        );
        state.nodes.push(client);

        let mut tower = NetworkNode::new("tower-north", "Tower Utara", NodeKind::Tower);
        tower.device_model = "Yunikita YK-AP Outdoor 5".into();
        tower.pos_x = 0.92;
        tower.pos_y = 0.65;
        tower.adjacent_ap_ids = vec!["ap-noc".into()];
        let mut t_wlan = InterfaceConfig::new("radio0")
            .with_vlan(100)
            .with_mode(PortMode::Access);
        t_wlan.ap = Some(ApConfig {
            ssid: "ISP-UTARA".into(),
            channel: 11,
            power_dbm: 20,
            band_24ghz: true,
        });
        tower.interfaces.push(t_wlan);
        state.nodes.push(tower);

        // Link antar node.
        state.links.push(NetworkLink {
            id: "link-inet-bb".into(),
            from: "internet".into(),
            from_iface: "uplink0".into(),
            to: "backbone".into(),
            to_iface: "ge-0/0/2".into(),
            media: LinkMedia::Fiber,
            capacity_mbps: 10_000,
            traffic_mbps: 2_400,
            status: LinkStatus::Up,
            attenuation_db: 12.0,
            channel: None,
            base_latency_ms: 8.0,
        });
        state.links.push(NetworkLink {
            id: "link-bb-router".into(),
            from: "backbone".into(),
            from_iface: "ge-0/0/1".into(),
            to: "router-core".into(),
            to_iface: "ether1-wan".into(),
            media: LinkMedia::Fiber,
            capacity_mbps: 1_000,
            traffic_mbps: 420,
            status: LinkStatus::Up,
            attenuation_db: 14.5,
            channel: None,
            base_latency_ms: 2.0,
        });
        state.links.push(NetworkLink {
            id: "link-router-sw".into(),
            from: "router-core".into(),
            from_iface: "ether2-lan".into(),
            to: "switch-core".into(),
            to_iface: "trunk-router".into(),
            media: LinkMedia::Lan,
            capacity_mbps: 1_000,
            traffic_mbps: 380,
            status: LinkStatus::Up,
            attenuation_db: 0.0,
            channel: None,
            base_latency_ms: 0.5,
        });
        state.links.push(NetworkLink {
            id: "link-sw-dns".into(),
            from: "switch-core".into(),
            from_iface: "port-dns".into(),
            to: "dns-local".into(),
            to_iface: "eth0".into(),
            media: LinkMedia::Lan,
            capacity_mbps: 1_000,
            traffic_mbps: 45,
            status: LinkStatus::Up,
            attenuation_db: 0.0,
            channel: None,
            base_latency_ms: 0.4,
        });
        state.links.push(NetworkLink {
            id: "link-sw-olt".into(),
            from: "switch-core".into(),
            from_iface: "port-olt".into(),
            to: "olt-1".into(),
            to_iface: "uplink0".into(),
            media: LinkMedia::Fiber,
            capacity_mbps: 1_000,
            traffic_mbps: 520,
            status: LinkStatus::Up,
            attenuation_db: 16.0,
            channel: None,
            base_latency_ms: 1.0,
        });
        state.links.push(NetworkLink {
            id: "link-olt-client".into(),
            from: "olt-1".into(),
            from_iface: "pon0".into(),
            to: "client-1".into(),
            to_iface: "eth0".into(),
            media: LinkMedia::Fiber,
            capacity_mbps: 100,
            traffic_mbps: 35,
            status: LinkStatus::Up,
            attenuation_db: 19.5,
            channel: None,
            base_latency_ms: 1.5,
        });
        state.links.push(NetworkLink {
            id: "link-sw-ap".into(),
            from: "switch-core".into(),
            from_iface: "port-ap".into(),
            to: "ap-noc".into(),
            to_iface: "eth0".into(),
            media: LinkMedia::Lan,
            capacity_mbps: 1_000,
            traffic_mbps: 110,
            status: LinkStatus::Up,
            attenuation_db: 0.0,
            channel: None,
            base_latency_ms: 0.6,
        });
        state.links.push(NetworkLink {
            id: "link-ap-tower".into(),
            from: "ap-noc".into(),
            from_iface: "wlan0".into(),
            to: "tower-north".into(),
            to_iface: "radio0".into(),
            media: LinkMedia::Wireless,
            capacity_mbps: 300,
            traffic_mbps: 90,
            status: LinkStatus::Up,
            attenuation_db: 0.0,
            channel: Some(1),
            base_latency_ms: 4.0,
        });

        state.push_log(
            "08:00",
            "router-core",
            LogLevel::Info,
            "Interface ether1-wan UP",
        );
        state.push_log(
            "08:00",
            "olt-1",
            LogLevel::Info,
            "PON0 optical power normal (-19.5 dB)",
        );
        state.push_log(
            "08:01",
            "dns-local",
            LogLevel::Info,
            "Resolver ready at 10.77.3.53",
        );

        state
    }
}
