//! Tiga perusahaan fiktif, pindah perusahaan, dan anggaran Kepala NOC
//! (Milestone 5, PRD Bagian 8-9 dan 18).
//!
//! Alur pindah: resign (niat) -> lowongan 3 perusahaan beda skala ->
//! wawancara 3 skenario config/diagnosis -> tawaran gaji dari hasil
//! wawancara + reputasi -> terima: XP/reputasi/jabatan/alat pribadi ikut,
//! topologi + merek dominan + pool insiden berubah, perusahaan lama jadi
//! kompetitor di event. Menolak tawaran tidak dihukum dan tidak mengubah
//! apa pun. Terbuka setelah Engineer; karakter dipecat (reputasi 0) boleh
//! melamar perusahaan lain di jabatan apa pun dengan reputasi awal 40.
//!
//! Nama perusahaan memakai default generik PRD Bagian 20 (nama final belum
//! diputuskan pemilik). Angka gaji/anggaran mata uang game.

use crate::career::promotion::rank_level;
use crate::career::reputation::REHIRE_REPUTATION;
use crate::career::salary::shift_pay;
use crate::incidents::definitions::{TaskAction, pool_for_company};
use crate::network::model::{
    InterfaceConfig, Ipv4Cidr, LinkMedia, LinkStatus, NetworkLink, NetworkNode, NetworkState,
    NodeKind, PonProfile, PortMode,
};
use crate::save::model::{CareerPath, SaveData};
use std::net::Ipv4Addr;

/// ID perusahaan awal untuk karakter baru.
pub const DEFAULT_COMPANY: &str = "local_isp";

/// Jumlah skenario wawancara pindah perusahaan (PRD Bagian 9).
pub const INTERVIEW_SCENARIOS: usize = 3;
/// Level maksimum tiap jenis upgrade anggaran perusahaan. Lima level
/// dengan harga naik per level membuat anggaran Kepala tetap punya
/// tujuan belanja jauh sesudah promosi terakhir.
pub const BUDGET_UPGRADE_MAX_LEVEL: usize = 5;

/// Satu perusahaan fiktif: skala, topologi, merek dominan, gaji, anggaran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanyDef {
    pub id: &'static str,
    /// Kunci skala: small | medium | large (i18n `company.scale.*`).
    pub scale: &'static str,
    pub towers: u32,
    pub olt_count: u32,
    /// Rasio splitter PON dominan: 4, 8, atau 16 (1:4 / 1:8 / 1:16).
    pub splitter_ratio: u32,
    /// Merek plesetan dominan di rack perusahaan ini.
    pub dominant_brand: &'static str,
    pub router_model: &'static str,
    pub switch_model: &'static str,
    pub olt_model: &'static str,
    /// Pengali gaji dasar perusahaan dalam permille (1000 = dasar jabatan).
    pub salary_permille: u32,
    /// Anggaran upgrade per shift untuk Kepala NOC (mata uang game).
    pub budget_per_shift: u32,
    pub backbone_mbps: u32,
    /// VLAN manajemen dominan topologi perusahaan ini.
    pub vlan_base: u16,
    /// Ada jalur backbone cadangan (redundansi) di topologi.
    pub redundant_backbone: bool,
    /// ID aset perangkat yang dominan muncul sebagai variabel task.
    pub device_ids: &'static [&'static str],
}

pub const COMPANIES: [CompanyDef; 3] = [
    CompanyDef {
        id: "local_isp",
        scale: "small",
        towers: 3,
        olt_count: 1,
        splitter_ratio: 4,
        dominant_brand: "MakroTrik",
        router_model: "MakroTrik hAP ac3",
        switch_model: "MakroTrik CRS327-24G",
        olt_model: "Wahwei MA5604T",
        salary_permille: 1000,
        budget_per_shift: 2_000_000,
        backbone_mbps: 1_000,
        vlan_base: 100,
        redundant_backbone: false,
        device_ids: &[
            "router-kantor",
            "switch-kantor",
            "olt-kecil",
            "ap-outdoor",
            "ont-zetia-f663",
            "splitter-1x4",
        ],
    },
    CompanyDef {
        id: "city_isp",
        scale: "medium",
        towers: 6,
        olt_count: 2,
        splitter_ratio: 8,
        dominant_brand: "Siska",
        router_model: "Siska XR9000",
        switch_model: "Siska Katalis 48G",
        olt_model: "Wahwei MA5616T",
        salary_permille: 1250,
        budget_per_shift: 5_000_000,
        backbone_mbps: 2_500,
        vlan_base: 200,
        redundant_backbone: false,
        device_ids: &[
            "router-enterprise",
            "switch-enterprise",
            "olt-enterprise",
            "ap-enterprise",
            "ont-zetia-f663",
            "splitter-1x8",
        ],
    },
    CompanyDef {
        id: "carrier_big",
        scale: "large",
        towers: 10,
        olt_count: 3,
        splitter_ratio: 16,
        dominant_brand: "Junipir",
        router_model: "Junipir JR-MX900",
        switch_model: "Junipir JR-EX48",
        olt_model: "Zetia ZX-OLT32",
        salary_permille: 1600,
        budget_per_shift: 12_000_000,
        backbone_mbps: 10_000,
        vlan_base: 300,
        redundant_backbone: true,
        device_ids: &[
            "router-carrier",
            "switch-carrier",
            "olt-carrier",
            "ap-enterprise-aroeba",
            "ont-zetia-f663",
            "splitter-1x16",
        ],
    },
];

/// Semua perusahaan yang bisa dilamar (lowongan).
pub fn companies() -> &'static [CompanyDef] {
    &COMPANIES
}

pub fn company_by_id(id: &str) -> Option<&'static CompanyDef> {
    COMPANIES
        .iter()
        .chain(super::office::OFFICE_COMPANIES.iter())
        .find(|c| c.id == id)
}

/// Lowongan sesuai jalur karakter (M6): ISP untuk NOC, kantor untuk IT kantor.
pub fn companies_for_path(path: CareerPath) -> &'static [CompanyDef] {
    match path {
        CareerPath::Noc => &COMPANIES,
        CareerPath::OfficeIt => &super::office::OFFICE_COMPANIES,
    }
}

/// Definisi perusahaan karakter; ID tak dikenal jatuh ke perusahaan awal
/// agar save lama/rusak tidak membuat game macet.
pub fn company_of(data: &SaveData) -> &'static CompanyDef {
    company_by_id(&data.company).unwrap_or(&COMPANIES[0])
}

/// Kunci i18n nama perusahaan.
pub fn display_key(company_id: &str) -> String {
    format!("company.{company_id}")
}

/// Alasan pindah perusahaan belum boleh ditempuh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferError {
    /// Belum Engineer (dan tidak sedang dipecat).
    LockedRank,
    /// Perusahaan tujuan tidak dikenal.
    UnknownCompany,
    /// Tujuan sama dengan perusahaan sekarang.
    SameCompany,
    /// Tujuan beda jalur karier (ISP vs kantor, M6).
    WrongPath,
}

/// Boleh membuka lowongan? Setelah Engineer, atau saat dipecat.
pub fn transfer_eligible(data: &SaveData) -> Result<(), TransferError> {
    if rank_level(&data.rank) >= 1 || data.reputation <= 0 {
        Ok(())
    } else {
        Err(TransferError::LockedRank)
    }
}

fn next_rand(state: &mut u64) -> u64 {
    let mut x = if *state == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        *state
    };
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn shuffle<T>(items: &mut [T], state: &mut u64) {
    for i in (1..items.len()).rev() {
        let j = (next_rand(state) % (i as u64 + 1)) as usize;
        items.swap(i, j);
    }
}

/// Satu skenario wawancara: insiden perusahaan tujuan + 3 pilihan aksi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterviewChallenge {
    pub definition_id: String,
    pub choices: [TaskAction; 3],
    pub correct: usize,
}

/// Sesi wawancara yang sedang berjalan (3 skenario, PRD Bagian 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterviewSession {
    pub company_id: String,
    pub challenges: Vec<InterviewChallenge>,
    pub index: usize,
    pub correct_count: usize,
}

impl InterviewSession {
    pub fn current(&self) -> Option<&InterviewChallenge> {
        self.challenges.get(self.index)
    }

    /// Jawab skenario aktif; true bila benar. Indeks di luar rentang
    /// dihitung salah dan sesi tetap maju (tidak bisa diulang).
    pub fn answer(&mut self, choice: usize) -> bool {
        let Some(challenge) = self.current() else {
            return false;
        };
        let correct = choice == challenge.correct;
        if correct {
            self.correct_count += 1;
        }
        self.index += 1;
        correct
    }

    pub fn is_done(&self) -> bool {
        self.index >= self.challenges.len()
    }

    /// Nilai wawancara 0..=100.
    pub fn score(&self) -> u32 {
        if self.challenges.is_empty() {
            return 0;
        }
        (self.correct_count as u32 * 100 / self.challenges.len() as u32).min(100)
    }
}

/// Mulai wawancara ke perusahaan tujuan. Skenario diambil deterministik
/// dari pool perusahaan tujuan sesuai jabatan (hari yang sama = skenario
/// sama, anti farming dengan memuat ulang), diutamakan config/diagnosis.
pub fn start_interview(
    data: &SaveData,
    target_company: &str,
) -> Result<InterviewSession, TransferError> {
    transfer_eligible(data)?;
    let target = company_by_id(target_company).ok_or(TransferError::UnknownCompany)?;
    if target.id == data.company {
        return Err(TransferError::SameCompany);
    }
    if super::office::is_office_company(target.id) != (data.path == CareerPath::OfficeIt) {
        return Err(TransferError::WrongPath);
    }
    let mut pool: Vec<_> = pool_for_company(&data.rank, target.id)
        .into_iter()
        .filter(|d| !d.is_routine() && matches!(d.category.as_str(), "config" | "diagnosis"))
        .collect();
    if pool.len() < INTERVIEW_SCENARIOS {
        pool = pool_for_company(&data.rank, target.id)
            .into_iter()
            .filter(|d| !d.is_routine())
            .collect();
    }
    // Seed stabil dari hari + perusahaan tujuan + jumlah pindah: wawancara
    // hari ini tidak berubah hanya karena save dimuat ulang.
    let mut state: u64 = 0xC0FF_EE15_600D_F00D
        ^ u64::from(data.day).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ u64::from(data.company_transfers.saturating_add(1)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    for byte in target.id.bytes() {
        state = state.wrapping_mul(0x100_0000_01B3) ^ u64::from(byte);
    }
    shuffle(&mut pool, &mut state);
    pool.truncate(INTERVIEW_SCENARIOS);

    const ALL_ACTIONS: [TaskAction; 4] = [
        TaskAction::Dashboard,
        TaskAction::Terminal,
        TaskAction::Config,
        TaskAction::Interact,
    ];
    let challenges = pool
        .into_iter()
        .map(|def| {
            let mut wrong: Vec<TaskAction> = ALL_ACTIONS
                .iter()
                .copied()
                .filter(|a| *a != def.action)
                .collect();
            shuffle(&mut wrong, &mut state);
            let mut choices = [
                def.action,
                wrong.first().copied().unwrap_or(def.action),
                wrong.get(1).copied().unwrap_or(def.action),
            ];
            shuffle(&mut choices, &mut state);
            let correct = choices.iter().position(|a| *a == def.action).unwrap_or(0);
            InterviewChallenge {
                definition_id: def.id.clone(),
                choices,
                correct,
            }
        })
        .collect();
    Ok(InterviewSession {
        company_id: target.id.to_string(),
        challenges,
        index: 0,
        correct_count: 0,
    })
}

/// Tawaran gaji perusahaan tujuan setelah wawancara.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobOffer {
    pub company_id: String,
    pub interview_score: u32,
    /// Pengali gaji yang akan disimpan bila tawaran diterima (permille).
    pub salary_permille: u32,
    /// Gaji satu shift siang di jabatan sekarang bila diterima.
    pub shift_pay: u32,
}

/// Hitung tawaran: gaji dasar perusahaan x faktor wawancara (90-110%)
/// x faktor reputasi (95-105%), dibatasi 800..=2000 permille. Dipecat
/// (reputasi 0) memakai reputasi awal 40 untuk faktor reputasi.
pub fn compute_offer(data: &SaveData, session: &InterviewSession) -> JobOffer {
    let target = company_by_id(&session.company_id).unwrap_or(&COMPANIES[0]);
    let score = session.score();
    let reputation = if data.reputation <= 0 {
        REHIRE_REPUTATION
    } else {
        data.reputation
    };
    let interview_permille = 900 + score * 2;
    let reputation_permille = 950 + reputation.clamp(0, 100) as u32;
    let permille = (u64::from(target.salary_permille)
        * u64::from(interview_permille)
        * u64::from(reputation_permille)
        / 1_000_000) as u32;
    let permille = permille.clamp(800, 2000);
    JobOffer {
        company_id: target.id.to_string(),
        interview_score: score,
        salary_permille: permille,
        shift_pay: shift_pay(&data.rank) * permille / 1000,
    }
}

/// Hasil menerima tawaran pindah perusahaan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferOutcome {
    pub from_company: String,
    pub to_company: String,
    /// Perusahaan lama, kini kompetitor di event.
    pub competitor_company: String,
}

/// Terima tawaran: XP/reputasi/jabatan/uang/alat pribadi/kurikulum ikut
/// persis; perusahaan, pengali gaji, dan kompetitor berubah. Anggaran dan
/// upgrade perusahaan lama tidak ikut (milik perusahaan). Reputasi 0
/// (dipecat) mulai lagi dari 40; selain itu reputasi tidak diubah.
pub fn accept_offer(
    data: &mut SaveData,
    offer: &JobOffer,
) -> Result<TransferOutcome, TransferError> {
    transfer_eligible(data)?;
    let target = company_by_id(&offer.company_id).ok_or(TransferError::UnknownCompany)?;
    if target.id == data.company {
        return Err(TransferError::SameCompany);
    }
    if super::office::is_office_company(target.id) != (data.path == CareerPath::OfficeIt) {
        return Err(TransferError::WrongPath);
    }
    let from = data.company.clone();
    data.previous_company = from.clone();
    data.competitor_company = from.clone();
    data.company = target.id.to_string();
    data.company_transfers = data.company_transfers.saturating_add(1);
    data.salary_permille = offer.salary_permille.clamp(800, 2000);
    data.budget_balance = 0;
    data.budget_spent = 0;
    data.company_upgrades.clear();
    super::racks::ensure_starting_racks(data);
    if data.reputation <= 0 {
        data.reputation = REHIRE_REPUTATION;
    }
    Ok(TransferOutcome {
        from_company: from.clone(),
        to_company: target.id.to_string(),
        competitor_company: from,
    })
}

/// Tolak tawaran: tidak dihukum, tidak mengubah save sama sekali.
pub fn reject_offer(_data: &SaveData, _offer: &JobOffer) {}

/// Gaji satu shift termasuk pengali perusahaan dan lembur malam.
pub fn shift_pay_with_company(data: &SaveData, night: bool) -> u32 {
    let base = crate::career::salary::shift_pay_for(&data.rank, night);
    (u64::from(base) * u64::from(data.salary_permille.max(1)) / 1000) as u32
}

// ---------------------------------------------------------------------------
// Anggaran upgrade Kepala NOC (PRD Bagian 8-9)
// ---------------------------------------------------------------------------

/// Satu jenis upgrade perusahaan yang dibeli dari anggaran Kepala NOC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetUpgrade {
    pub id: &'static str,
    pub price: u32,
}

pub const BUDGET_UPGRADES: [BudgetUpgrade; 4] = [
    BudgetUpgrade {
        id: "backbone_capacity",
        price: 4_000_000,
    },
    BudgetUpgrade {
        id: "olt_capacity",
        price: 3_000_000,
    },
    BudgetUpgrade {
        id: "ups_capacity",
        price: 2_500_000,
    },
    BudgetUpgrade {
        id: "sfp_stock",
        price: 1_000_000,
    },
];

pub fn budget_upgrade_by_id(id: &str) -> Option<&'static BudgetUpgrade> {
    BUDGET_UPGRADES.iter().find(|u| u.id == id)
}

/// Level upgrade yang sudah dimiliki perusahaan saat ini.
pub fn budget_upgrade_level(data: &SaveData, id: &str) -> usize {
    data.company_upgrades
        .iter()
        .filter(|u| *u == id)
        .count()
        .min(BUDGET_UPGRADE_MAX_LEVEL)
}

/// Harga level berikutnya: harga dasar x (level saat ini + 1), jadi
/// level 1..=5 berharga 1x, 2x, 3x, 4x, 5x harga dasar. `None` bila
/// upgrade tidak dikenal atau sudah level maksimum.
pub fn budget_upgrade_price(data: &SaveData, id: &str) -> Option<u32> {
    let upgrade = budget_upgrade_by_id(id)?;
    let level = budget_upgrade_level(data, id);
    if level >= BUDGET_UPGRADE_MAX_LEVEL {
        return None;
    }
    Some(upgrade.price.saturating_mul(level as u32 + 1))
}

/// Alasan belanja anggaran ditolak.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetError {
    /// Anggaran hanya untuk Kepala NOC.
    NotKepala,
    UnknownUpgrade,
    /// Sudah level maksimum.
    MaxLevel,
    NotEnoughBudget,
}

/// Beri anggaran shift ini (hanya Kepala NOC). Mengembalikan jumlah yang
/// diberikan; jabatan lain selalu 0 dan saldo tidak berubah.
pub fn grant_shift_budget(data: &mut SaveData) -> u32 {
    if !matches!(data.rank.as_str(), "kepala_noc" | "kepala_office") {
        return 0;
    }
    let amount = company_of(data).budget_per_shift;
    data.budget_balance = data.budget_balance.saturating_add(amount);
    amount
}

/// Belanjakan anggaran untuk satu level upgrade perusahaan.
pub fn spend_budget(data: &mut SaveData, upgrade_id: &str) -> Result<u32, BudgetError> {
    if !matches!(data.rank.as_str(), "kepala_noc" | "kepala_office") {
        return Err(BudgetError::NotKepala);
    }
    if budget_upgrade_by_id(upgrade_id).is_none() {
        return Err(BudgetError::UnknownUpgrade);
    }
    let price = budget_upgrade_price(data, upgrade_id).ok_or(BudgetError::MaxLevel)?;
    if data.budget_balance < price {
        return Err(BudgetError::NotEnoughBudget);
    }
    data.budget_balance -= price;
    data.budget_spent = data.budget_spent.saturating_add(price);
    data.company_upgrades.push(upgrade_id.to_string());
    Ok(price)
}

// ---------------------------------------------------------------------------
// Topologi per perusahaan
// ---------------------------------------------------------------------------

/// Topologi NOC perusahaan tertentu: skala, merek dominan, VLAN, splitter,
/// jumlah OLT/tower, redundansi, dan efek upgrade anggaran berbeda nyata,
/// tetapi tetap sehat menurut 15 aturan validasi. Router hanya core di
/// ruang NOC; pelanggan adalah ONT remote satu model kelas F663.
pub fn topology_for_company(company_id: &str, upgrades: &[String]) -> NetworkState {
    // Jalur kantor (M6): topologi kantor, tanpa OLT/ONT/splitter.
    if super::office::is_office_company(company_id) {
        return super::office::office_topology(company_id);
    }
    let company = company_by_id(company_id).unwrap_or(&COMPANIES[0]);
    let mut state = NetworkState::default_noc_topology();
    let vlan = company.vlan_base;
    let level = |id: &str| upgrades.iter().filter(|u| *u == id).count() as u32;

    // VLAN manajemen perusahaan menggantikan VLAN 100 bawaan di semua
    // interface (trunk mengizinkan vlan_base dan vlan_base+100).
    for node in &mut state.nodes {
        for iface in &mut node.interfaces {
            if iface.vlan == 100 {
                iface.vlan = vlan;
            }
            if iface.mode == PortMode::Trunk {
                iface.allowed_vlans = vec![vlan, vlan + 100];
            }
        }
    }

    if let Some(router) = state.node_mut("router-core") {
        router.device_model = company.router_model.to_string();
        router.active_clients = match company.scale {
            "small" => 48,
            "medium" => 320,
            _ => 1_500,
        };
        router.capacity.max_clients = match company.scale {
            "small" => 256,
            "medium" => 2_000,
            _ => 10_000,
        };
        router.capacity.max_throughput_mbps = company.backbone_mbps.max(1_000);
    }
    if let Some(switch) = state.node_mut("switch-core") {
        switch.device_model = company.switch_model.to_string();
    }
    if let Some(backbone) = state.node_mut("backbone") {
        backbone.device_model = company.router_model.to_string();
        backbone.capacity.max_throughput_mbps = company.backbone_mbps.max(10_000);
    }
    if let Some(olt) = state.node_mut("olt-1") {
        olt.device_model = company.olt_model.to_string();
        olt.active_clients = match company.scale {
            "small" => 24,
            "medium" => 96,
            _ => 180,
        };
        olt.capacity.max_clients = (match company.scale {
            "small" => 128,
            "medium" => 512,
            _ => 1_024,
        }) + level("olt_capacity") * 128;
        olt.capacity.max_ports = company.olt_count * 8;
        olt.capacity.max_throughput_mbps = match company.scale {
            "small" => 2_500,
            "medium" => 10_000,
            _ => 40_000,
        };
        if let Some(pon) = olt.interface_mut("pon0") {
            pon.pon_profile = Some(PonProfile {
                name: format!("GPON-B+ 1:{}", company.splitter_ratio),
                max_attenuation_db: 28.0,
                max_clients: company.splitter_ratio * 4,
            });
        }
    }
    // Pelanggan selalu ONT remote satu model kelas F663, di perusahaan mana pun.
    if let Some(client) = state.node_mut("client-1") {
        client.device_model = "Zetia ZX-ONT F663".to_string();
    }
    if let Some(tower) = state.node_mut("tower-north") {
        tower.label = format!("Tower Utara ({} tower)", company.towers);
    }

    // Kapasitas + redaman jalur mengikuti skala dan splitter perusahaan.
    let backbone_bonus = level("backbone_capacity") * 1_000;
    for link in &mut state.links {
        match link.id.as_str() {
            "link-bb-router" => {
                link.capacity_mbps = company.backbone_mbps + backbone_bonus;
                link.traffic_mbps = (company.backbone_mbps / 2).max(120);
            }
            "link-olt-client" => {
                // Redaman total naik dengan rasio splitter (1:4 < 1:8 < 1:16),
                // tetap di bawah anggaran PON 28 dB.
                link.attenuation_db = match company.splitter_ratio {
                    4 => 16.5,
                    8 => 19.5,
                    _ => 22.8,
                };
            }
            _ => {}
        }
    }

    // Perusahaan menengah/besar: OLT kedua + ONT pelanggan kedua.
    if company.olt_count >= 2 {
        let mut olt2 = NetworkNode::new("olt-2", "OLT GPON 2", NodeKind::Olt);
        olt2.device_model = company.olt_model.to_string();
        olt2.pos_x = 0.78;
        olt2.pos_y = 0.45;
        olt2.active_clients = 64;
        olt2.capacity.max_clients = 512 + level("olt_capacity") * 128;
        olt2.capacity.max_ports = 8;
        olt2.capacity.max_throughput_mbps = 10_000;
        let mut pon = InterfaceConfig::new("pon0")
            .with_vlan(vlan)
            .with_mode(PortMode::Trunk)
            .with_allowed_vlans(vec![vlan, vlan + 100]);
        pon.pon_profile = Some(PonProfile {
            name: format!("GPON-B+ 1:{}", company.splitter_ratio),
            max_attenuation_db: 28.0,
            max_clients: company.splitter_ratio * 4,
        });
        olt2.interfaces.push(pon);
        olt2.interfaces.push(
            InterfaceConfig::new("uplink0")
                .with_vlan(vlan)
                .with_mode(PortMode::Trunk)
                .with_allowed_vlans(vec![vlan, vlan + 100]),
        );
        state.nodes.push(olt2);

        let mut client2 = NetworkNode::new("client-2", "Klien Pelanggan 2", NodeKind::Customer);
        client2.device_model = "Zetia ZX-ONT F663".to_string();
        client2.pos_x = 0.92;
        client2.pos_y = 0.45;
        client2.interfaces.push(
            InterfaceConfig::new("eth0")
                .with_ip(Ipv4Cidr::new_clamped(Ipv4Addr::new(10, 77, 3, 21), 24))
                .with_vlan(vlan)
                .with_mode(PortMode::Access)
                .with_gateway(Ipv4Addr::new(10, 77, 3, 1))
                .with_dns(vec![crate::network::model::LOCAL_DNS]),
        );
        state.nodes.push(client2);

        state.links.push(NetworkLink {
            id: "link-sw-olt2".into(),
            from: "switch-core".into(),
            from_iface: "port-olt".into(),
            to: "olt-2".into(),
            to_iface: "uplink0".into(),
            media: LinkMedia::Fiber,
            capacity_mbps: 2_500,
            traffic_mbps: 640,
            status: LinkStatus::Up,
            attenuation_db: 15.0,
            channel: None,
            base_latency_ms: 1.0,
        });
        state.links.push(NetworkLink {
            id: "link-olt2-client2".into(),
            from: "olt-2".into(),
            from_iface: "pon0".into(),
            to: "client-2".into(),
            to_iface: "eth0".into(),
            media: LinkMedia::Fiber,
            capacity_mbps: 100,
            traffic_mbps: 40,
            status: LinkStatus::Up,
            attenuation_db: match company.splitter_ratio {
                8 => 19.5,
                _ => 22.8,
            },
            channel: None,
            base_latency_ms: 1.5,
        });
    }

    // Carrier besar: OLT ketiga (tanpa pelanggan contoh tambahan) dan
    // jalur backbone cadangan yang terlihat di peta.
    if company.olt_count >= 3 {
        let mut olt3 = NetworkNode::new("olt-3", "OLT GPON 3", NodeKind::Olt);
        olt3.device_model = company.olt_model.to_string();
        olt3.pos_x = 0.62;
        olt3.pos_y = 0.08;
        olt3.active_clients = 120;
        olt3.capacity.max_clients = 1_024 + level("olt_capacity") * 128;
        olt3.capacity.max_ports = 16;
        olt3.capacity.max_throughput_mbps = 40_000;
        olt3.interfaces.push(
            InterfaceConfig::new("uplink0")
                .with_vlan(vlan)
                .with_mode(PortMode::Trunk)
                .with_allowed_vlans(vec![vlan, vlan + 100]),
        );
        state.nodes.push(olt3);
        state.links.push(NetworkLink {
            id: "link-sw-olt3".into(),
            from: "switch-core".into(),
            from_iface: "port-olt".into(),
            to: "olt-3".into(),
            to_iface: "uplink0".into(),
            media: LinkMedia::Fiber,
            capacity_mbps: 10_000,
            traffic_mbps: 1_800,
            status: LinkStatus::Up,
            attenuation_db: 14.0,
            channel: None,
            base_latency_ms: 0.8,
        });
    }
    if company.redundant_backbone {
        state.links.push(NetworkLink {
            id: "link-bb-router-backup".into(),
            from: "backbone".into(),
            from_iface: "ge-0/0/1".into(),
            to: "router-core".into(),
            to_iface: "ether1-wan".into(),
            media: LinkMedia::Fiber,
            capacity_mbps: company.backbone_mbps + backbone_bonus,
            traffic_mbps: 0,
            status: LinkStatus::Up,
            attenuation_db: 13.0,
            channel: None,
            base_latency_ms: 2.5,
        });
    }

    state.push_log(
        "08:00",
        "router-core",
        crate::network::model::LogLevel::Info,
        format!(
            "Topologi {}: {} tower, {} OLT, splitter 1:{}",
            company.id, company.towers, company.olt_count, company.splitter_ratio
        ),
    );
    state
}
