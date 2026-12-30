//! Model jaringan murni untuk Milestone 1.
//!
//! Milestone 1 hanya memodelkan router tepi, subnet LAN, gateway hulu, dan
//! resolver DNS yang dikenal. Graf node/link lengkap menyusul Milestone 2.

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
    Ipv4Cidr::new(UPSTREAM_GATEWAY, 24).expect("subnet hulu selalu valid")
}

/// Konfigurasi router tepi yang bisa diedit pemain di Milestone 1.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct RouterConfig {
    /// Alamat LAN router beserta prefix, mis. `10.77.3.1/24`.
    pub lan: Ipv4Cidr,
    /// Gateway hulu; tetap di Milestone 1.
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
            lan: Ipv4Cidr::new(Ipv4Addr::new(10, 77, 3, 1), 24).expect("konstanta valid"),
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
