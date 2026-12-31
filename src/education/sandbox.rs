//! Sandbox config bebas tanpa timer/SLA (PRD Bagian 12).
//!
//! Topologi kecil dari `NetworkState::default_noc_topology()` bisa diubah
//! bebas (DNS, VLAN pelanggan, link) lalu dinilai simulasi yang sama
//! dengan shift: `validate_network` + ping + resolusi DNS + pelanggan
//! online. Config bebas berarti nilai apa pun yang logis dan terjangkau
//! diterima (mis. DNS lokal maupun publik), bukan satu jawaban template.
//!
//! Sandbox tidak memengaruhi karier kecuali XP edukasi harian dibatasi
//! 15 XP/hari: reputasi, uang, dan jabatan tidak pernah diubah di sini.

use std::net::Ipv4Addr;

use crate::network::model::{INTRANET_HOST, LOCAL_DNS, LinkStatus, NetworkState};
use crate::network::simulate::{customer_online, ping, resolve_dns};
use crate::network::validate::validate_network;
use crate::save::model::SaveData;

/// Node pelanggan (ONT remote Zetia ZX-ONT F663) di topologi default.
pub const CUSTOMER_NODE: &str = "client-1";
/// Link OLT ke pelanggan di topologi default.
pub const CUSTOMER_LINK: &str = "link-olt-client";
/// Batas XP edukasi sandbox per hari game.
pub const SANDBOX_XP_PER_DAY: u32 = 15;
/// DNS rusak untuk latihan: alamat TEST-NET tanpa server DNS di topologi.
pub const BROKEN_DNS: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 53);

/// Hasil satu kali pemeriksaan sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxReport {
    /// Kode validasi yang dilanggar (`ValidationCode::code()`), unik.
    pub issue_codes: Vec<String>,
    pub ping_ok: bool,
    pub dns_ok: bool,
    pub customer_online: bool,
}

impl SandboxReport {
    /// Bersih = tidak ada pelanggaran dan pelanggan benar-benar online.
    pub fn is_clean(&self) -> bool {
        self.issue_codes.is_empty() && self.ping_ok && self.dns_ok && self.customer_online
    }
}

/// Satu sesi sandbox: topologi yang bisa diubah bebas + hitungan edit/cek.
#[derive(Debug, Clone)]
pub struct SandboxSession {
    pub network: NetworkState,
    pub edits: u32,
    pub checks: u32,
    pub last_report: Option<SandboxReport>,
}

impl Default for SandboxSession {
    fn default() -> Self {
        Self::new()
    }
}

impl SandboxSession {
    /// Sesi baru dari topologi NOC default yang sehat.
    pub fn new() -> Self {
        Self {
            network: NetworkState::default_noc_topology(),
            edits: 0,
            checks: 0,
            last_report: None,
        }
    }

    /// Kembalikan topologi ke keadaan sehat awal, kapan saja.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    fn set_customer_dns(&mut self, dns: Ipv4Addr) {
        if let Some(iface) = self
            .network
            .node_mut(CUSTOMER_NODE)
            .and_then(|n| n.interface_mut("eth0"))
        {
            iface.dns = vec![dns];
        }
        self.edits += 1;
    }

    /// Rusak DNS pelanggan (latihan: ping IP bisa, nama tidak bisa).
    pub fn break_dns(&mut self) {
        self.set_customer_dns(BROKEN_DNS);
    }

    /// Perbaiki DNS dengan alamat bebas pilihan pemain. Dinilai simulasi:
    /// diterima bila benar-benar ada server DNS yang terjangkau di alamat
    /// itu (lokal `10.77.3.53` maupun publik `198.51.100.53` sama sahnya).
    pub fn fix_dns(&mut self, dns: Ipv4Addr) {
        self.set_customer_dns(dns);
    }

    /// Ubah VLAN access pelanggan secara bebas (1..=4094). Nilai yang
    /// tidak dibawa trunk/OLT membuat pelanggan offline di simulasi.
    pub fn set_customer_vlan(&mut self, vlan: u16) {
        if let Some(iface) = self
            .network
            .node_mut(CUSTOMER_NODE)
            .and_then(|n| n.interface_mut("eth0"))
        {
            iface.vlan = vlan.clamp(1, 4094);
        }
        self.edits += 1;
    }

    /// Toggle VLAN pelanggan antara VLAN sehat topologi (100) dan VLAN
    /// salah (999) untuk tombol latihan UI.
    pub fn toggle_customer_vlan(&mut self) {
        let current = self
            .network
            .node(CUSTOMER_NODE)
            .and_then(|n| n.interface("eth0"))
            .map(|i| i.vlan)
            .unwrap_or(100);
        self.set_customer_vlan(if current == 100 { 999 } else { 100 });
    }

    /// Toggle status satu link (Up <-> Down). False bila link tidak ada.
    pub fn toggle_link(&mut self, id: &str) -> bool {
        let Some(link) = self.network.link_mut(id) else {
            return false;
        };
        link.status = match link.status {
            LinkStatus::Up | LinkStatus::Degraded => LinkStatus::Down,
            LinkStatus::Down => LinkStatus::Up,
        };
        self.edits += 1;
        true
    }

    /// Toggle link pelanggan (OLT -> ONT remote), tombol latihan UI.
    pub fn toggle_first_link(&mut self) -> bool {
        self.toggle_link(CUSTOMER_LINK)
    }

    /// Jalankan pemeriksaan: validasi 15 aturan + ping pelanggan ke
    /// gateway-nya + resolusi DNS + status online pelanggan.
    pub fn run_checks(&mut self) -> SandboxReport {
        let mut issue_codes: Vec<String> = Vec::new();
        for issue in validate_network(&self.network) {
            let code = issue.code.code().to_string();
            if !issue_codes.contains(&code) {
                issue_codes.push(code);
            }
        }
        let report = SandboxReport {
            issue_codes,
            ping_ok: ping(
                &self.network,
                CUSTOMER_NODE,
                self.network
                    .node(CUSTOMER_NODE)
                    .and_then(|n| n.interface("eth0"))
                    .and_then(|i| i.gateway)
                    .unwrap_or(LOCAL_DNS),
            )
            .ok,
            dns_ok: resolve_dns(&self.network, CUSTOMER_NODE, INTRANET_HOST).ok,
            customer_online: customer_online(&self.network, CUSTOMER_NODE).online,
        };
        self.checks += 1;
        self.last_report = Some(report.clone());
        report
    }

    /// Klaim XP edukasi harian: hanya bila pemeriksaan terakhir bersih,
    /// maksimal 15 XP per hari game. Tidak mengubah reputasi/uang/jabatan.
    /// Mengembalikan XP yang benar-benar diberikan (0 bila belum bersih
    /// atau jatah hari ini habis).
    pub fn claim_daily_xp(&mut self, data: &mut SaveData) -> u32 {
        if !self.last_report.as_ref().is_some_and(|r| r.is_clean()) {
            return 0;
        }
        if data.sandbox_xp_day != data.day {
            data.sandbox_xp_day = data.day;
            data.sandbox_xp_today = 0;
        }
        let grant = SANDBOX_XP_PER_DAY.saturating_sub(data.sandbox_xp_today);
        if grant == 0 {
            return 0;
        }
        data.sandbox_xp_today += grant;
        data.xp = data.xp.saturating_add(grant);
        grant
    }
}
