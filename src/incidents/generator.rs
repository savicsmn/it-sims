//! Generator task harian deterministik Milestone 3 (PRD Bagian 8).
//!
//! Seed = hash(slot, hari, perusahaan): hari yang sama di slot yang sama
//! selalu menghasilkan rencana yang sama (anti save-scumming XP), hari
//! berbeda variabelnya berubah. RNG kecil sendiri (splitmix64) agar tidak
//! menambah dependensi dan tidak mengalokasi di sistem panas.

use bevy::prelude::Resource;

use super::ActiveIncident;
use super::definitions::{
    IncidentDefinition, definition, definition_or_fallback, pool_for_company,
};
use crate::career::company::company_by_id;
use crate::network::model::wrong_dns_for_day;
use crate::save::model::TaskHistoryEntry;

/// Variabel acak satu task (subnet, VLAN, tower, pelanggan, perangkat).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskVariables {
    pub subnet: String,
    pub vlan: u16,
    pub tower: String,
    pub customer: String,
    pub device_id: String,
}

/// Satu task terencana dalam shift hari ini.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedTask {
    pub definition_id: String,
    /// Detik nyata sejak shift mulai saat task paling awal boleh muncul.
    pub spawn_at_secs: f32,
    pub variables: TaskVariables,
}

impl PlannedTask {
    pub fn definition(&self) -> &'static IncidentDefinition {
        definition_or_fallback(&self.definition_id)
    }
}

/// Rencana satu shift: daftar task, shift malam, cuaca, kejadian khusus.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct DailyPlan {
    pub seed: u64,
    pub day: u32,
    pub night: bool,
    pub weather_key: &'static str,
    pub event_key: &'static str,
    /// Perusahaan pemilik rencana ini (M5).
    pub company_id: String,
    /// Perusahaan lama yang jadi kompetitor, bila event kompetitor aktif.
    pub competitor_id: Option<String>,
    /// Task yang dijamin muncul karena event hari ini (M5).
    pub event_task_id: Option<String>,
    /// Pengali SLA task event dalam permille (900 = 10% lebih ketat).
    pub event_sla_permille: u32,
    /// Pengali SLA task fisik dalam permille (stok SFP anggaran: 1100).
    pub physical_sla_permille: u32,
    pub tasks: Vec<PlannedTask>,
    /// Indeks task berikutnya yang belum diaktifkan.
    pub next_index: usize,
    pub done: u32,
}

impl Default for DailyPlan {
    fn default() -> Self {
        Self {
            seed: 0,
            day: 0,
            night: false,
            weather_key: "weather.clear",
            event_key: "event.none",
            company_id: String::new(),
            competitor_id: None,
            event_task_id: None,
            event_sla_permille: 1000,
            physical_sla_permille: 1000,
            tasks: Vec::new(),
            next_index: 0,
            done: 0,
        }
    }
}

impl DailyPlan {
    pub fn total(&self) -> u32 {
        self.tasks.len() as u32
    }

    pub fn remaining(&self) -> u32 {
        self.total().saturating_sub(self.done)
    }

    /// Task berikutnya yang menunggu waktu munculnya.
    pub fn next_pending(&self) -> Option<&PlannedTask> {
        self.tasks.get(self.next_index)
    }
}

/// Hash seed stabil dari slot, hari, dan perusahaan.
pub fn seed_for(slot: usize, day: u32, company: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    mix(&(slot as u64).to_le_bytes());
    mix(&day.to_le_bytes());
    mix(company.as_bytes());
    hash
}

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        items.get(self.below(items.len()))
    }
}

const TOWERS: [&str; 6] = [
    "Tower A", "Tower B", "Tower C", "Tower D", "Tower E", "Tower F",
];
const CUSTOMERS: [&str; 8] = [
    "Pelanggan-01",
    "Pelanggan-02",
    "Pelanggan-03",
    "Pelanggan-04",
    "Pelanggan-05",
    "Pelanggan-06",
    "Pelanggan-07",
    "Pelanggan-08",
];
const DEVICES: [&str; 8] = [
    "router-kantor",
    "switch-kantor",
    "olt-kantor",
    "ap-kantor",
    "ont-zetia-f663",
    "splitter-1x8",
    "modul-sfp",
    "server-rackmount",
];

const EMPLOYEES: [&str; 8] = [
    "Karyawan-01",
    "Karyawan-02",
    "Karyawan-03",
    "Karyawan-04",
    "Karyawan-05",
    "Karyawan-06",
    "Karyawan-07",
    "Karyawan-08",
];
const OFFICE_ROOMS: [&str; 4] = [
    "Ruang Kerja 1",
    "Ruang Kerja 2",
    "Ruang Server",
    "Ruang Rapat",
];

fn variables(rng: &mut Rng, company: &str) -> TaskVariables {
    // Jalur kantor (M6): tiket dari karyawan fiktif di ruangan kantor,
    // bukan pelanggan/tower ISP. Field struct dipakai ulang.
    if crate::career::office::is_office_company(company) {
        let def = company_by_id(company);
        let vlan_base = def.map(|c| c.vlan_base).unwrap_or(110);
        return TaskVariables {
            subnet: format!("10.{}.{}.0/24", rng.below(200) + 10, rng.below(200) + 10),
            vlan: vlan_base + (rng.below(4) as u16) * 100,
            tower: rng
                .pick(&OFFICE_ROOMS)
                .copied()
                .unwrap_or("Ruang Kerja 1")
                .to_string(),
            customer: rng
                .pick(&EMPLOYEES)
                .copied()
                .unwrap_or("Karyawan-01")
                .to_string(),
            device_id: match def {
                Some(c) => rng
                    .pick(c.device_ids)
                    .copied()
                    .unwrap_or("switch-kantor")
                    .to_string(),
                None => "switch-kantor".to_string(),
            },
        };
    }
    // Variabel mengikuti skala perusahaan (M5): jumlah tower, VLAN dasar,
    // dan perangkat dominan berbeda per perusahaan.
    let def = company_by_id(company);
    let tower_count = def.map(|c| c.towers as usize).unwrap_or(TOWERS.len());
    let towers: Vec<String> = (0..tower_count.max(1))
        .map(|i| format!("Tower {}", (b'A' + i as u8) as char))
        .collect();
    let vlan_base = def.map(|c| c.vlan_base).unwrap_or(100);
    TaskVariables {
        subnet: format!("10.{}.{}.0/24", rng.below(200) + 10, rng.below(200) + 10),
        vlan: vlan_base + (rng.below(4) as u16) * 100,
        tower: rng
            .pick(&towers)
            .cloned()
            .unwrap_or_else(|| "Tower A".to_string()),
        customer: rng
            .pick(&CUSTOMERS)
            .copied()
            .unwrap_or("Pelanggan-01")
            .to_string(),
        device_id: match def {
            Some(c) => rng
                .pick(c.device_ids)
                .copied()
                .unwrap_or("router-kantor")
                .to_string(),
            None => rng
                .pick(&DEVICES)
                .copied()
                .unwrap_or("router-kantor")
                .to_string(),
        },
    }
}

/// Task yang dijamin muncul untuk event hari ini, disesuaikan jabatan agar
/// tidak pernah bocor ke pool jabatan bawah. `None` untuk event kosong.
pub fn event_task_id(event_key: &str, rank: &str, company: &str) -> Option<&'static str> {
    let level = super::definitions::rank_level(rank);
    // Jalur kantor: event yang sama dipetakan ke insiden kantor sendiri.
    if super::definitions::path_key_of_rank(rank) == "office" {
        let candidate = match event_key {
            "event.weather" => {
                if level >= 2 {
                    "office_storm_ap"
                } else {
                    "office_wifi_dead_zone"
                }
            }
            "event.power" => {
                if level >= 2 {
                    "office_power_ups"
                } else {
                    "office_check_ups"
                }
            }
            "event.ddos" => {
                if level >= 2 {
                    "office_server_overload"
                } else {
                    "office_internet_slow"
                }
            }
            "event.vip" => "office_vip_ticket",
            "event.audit" => {
                if level >= 3 {
                    "office_config_audit"
                } else {
                    "office_update_docs"
                }
            }
            "event.new_route" => {
                if level >= 2 {
                    "office_new_floor_network"
                } else {
                    "office_escalation_note"
                }
            }
            "event.competitor" => {
                if level >= 3 {
                    "office_budget_plan"
                } else {
                    "office_vip_ticket"
                }
            }
            _ => return None,
        };
        return if pool_for_company(rank, company)
            .iter()
            .any(|d| d.id == candidate)
        {
            Some(candidate)
        } else {
            None
        };
    }
    let candidate = match event_key {
        "event.weather" => {
            if company == "local_isp" && level >= 2 {
                "tower_storm_chain"
            } else if level >= 2 {
                "storm_links"
            } else {
                "ping_tower_down"
            }
        }
        "event.power" => {
            if level >= 2 {
                "power_outage_ups"
            } else if company == "local_isp" && level >= 1 {
                "genset_fuel_low"
            } else {
                "check_ups_stock"
            }
        }
        "event.ddos" => {
            if level >= 2 {
                "ddos_attack"
            } else {
                "customer_slow"
            }
        }
        "event.vip" => "vip_ticket_note",
        "event.audit" => {
            if level >= 3 {
                "config_audit_all"
            } else {
                "update_docs"
            }
        }
        "event.new_route" => {
            if level >= 2 {
                "new_route_corporate"
            } else if company == "city_isp" && level >= 1 {
                "corporate_vlan_expansion"
            } else {
                "escalation_note"
            }
        }
        "event.competitor" => {
            if level >= 3 {
                "company_negotiation"
            } else {
                "vip_ticket_note"
            }
        }
        _ => return None,
    };
    // Hanya pakai bila benar-benar ada di pool perusahaan + jabatan ini.
    if pool_for_company(rank, company)
        .iter()
        .any(|d| d.id == candidate)
    {
        Some(candidate)
    } else {
        None
    }
}

/// Jumlah task per shift menurut jabatan dan siang/malam.
/// Shift malam: alert lebih sedikit tapi lebih berat (PRD Bagian 8).
fn task_counts(rank: &str, night: bool) -> (usize, usize) {
    // (rutin, insiden)
    match (rank, night) {
        (_, true) => (1, 4),
        ("junior_noc" | "junior_office", false) => (2, 6),
        (_, false) => (2, 7),
    }
}

/// Buat rencana shift deterministik untuk slot/hari/perusahaan/jabatan.
///
/// `history` dipakai agar generator mengutamakan jenis task yang belum
/// sering diulang dalam 7 hari terakhir (pengulangan XP tetap mengecil,
/// tetapi variasi hariannya terasa).
pub fn generate_plan(
    slot: usize,
    day: u32,
    company: &str,
    rank: &str,
    history: &[TaskHistoryEntry],
) -> DailyPlan {
    generate_plan_full(slot, day, company, rank, history, None)
}

/// Rencana shift lengkap M5: pool per perusahaan, event berbobot skala
/// perusahaan/jabatan, dan event kompetitor dari perusahaan lama.
pub fn generate_plan_full(
    slot: usize,
    day: u32,
    company: &str,
    rank: &str,
    history: &[TaskHistoryEntry],
    competitor: Option<&str>,
) -> DailyPlan {
    let seed = seed_for(slot, day, company);
    let mut rng = Rng(seed);
    // Dua hari pertama selalu siang agar pemain baru belajar alurnya dulu.
    // Shift malam hanya NOC (PRD Bagian 1); kantor selalu shift siang.
    let office = super::definitions::path_key_of_rank(rank) == "office";
    let night = !office && day > 2 && rng.below(5) == 0;
    let weather_key = rng
        .pick(&[
            "weather.clear",
            "weather.clear",
            "weather.rain",
            "weather.hot",
            "weather.storm",
        ])
        .copied()
        .unwrap_or("weather.clear");
    // Event M5: cuaca buruk/listrik/DDoS/VIP/audit/penarikan jalur baru/
    // kompetitor. Bobot mengikuti skala perusahaan dan jabatan; dua hari
    // pertama tanpa event agar pemain baru belajar alurnya dulu.
    let level = super::definitions::rank_level(rank);
    let scale = company_by_id(company).map(|c| c.scale).unwrap_or("small");
    let mut event_bag: Vec<&'static str> = vec![
        "event.none",
        "event.none",
        "event.none",
        "event.none",
        "event.vip",
        "event.vip",
        "event.power",
        "event.power",
        "event.weather",
    ];
    if scale == "small" {
        event_bag.extend(["event.power", "event.weather"]);
    }
    if weather_key == "weather.storm" {
        event_bag.extend(["event.weather", "event.weather"]);
    }
    if night {
        event_bag.push("event.power");
    }
    if level >= 2 {
        event_bag.extend(["event.ddos", "event.ddos", "event.new_route", "event.audit"]);
        if scale == "large" {
            event_bag.extend(["event.ddos", "event.ddos", "event.new_route"]);
        }
        if scale == "medium" {
            event_bag.push("event.new_route");
        }
    }
    if level >= 3 {
        event_bag.extend(["event.audit", "event.audit"]);
    }
    let competitor_id = competitor
        .filter(|c| !c.is_empty() && *c != company && company_by_id(c).is_some())
        .map(str::to_string);
    if competitor_id.is_some() {
        event_bag.extend(["event.competitor", "event.competitor", "event.competitor"]);
    }
    let event_key = if day <= 2 {
        "event.none"
    } else {
        rng.pick(&event_bag).copied().unwrap_or("event.none")
    };
    let weather_key = if event_key == "event.weather" {
        "weather.storm"
    } else {
        weather_key
    };
    let event_task = event_task_id(event_key, rank, company);
    let event_sla_permille = match event_key {
        "event.weather" | "event.power" | "event.ddos" => 900,
        _ => 1000,
    };

    let pool = pool_for_company(rank, company);
    let routines: Vec<&IncidentDefinition> =
        pool.iter().copied().filter(|d| d.is_routine()).collect();
    let incidents: Vec<&IncidentDefinition> =
        pool.iter().copied().filter(|d| !d.is_routine()).collect();
    let (routine_count, incident_count) = task_counts(rank, night);

    let repeat_count = |id: &str| -> usize {
        history
            .iter()
            .filter(|h| h.definition_id == id && day.saturating_sub(h.day) <= 7)
            .count()
    };

    let mut chosen: Vec<&IncidentDefinition> = Vec::new();
    // Task rutin pertama selalu cek dashboard/tiket (alur shift Bagian 8).
    let first_routine_id = if office {
        "office_check_tickets"
    } else {
        "check_dashboard"
    };
    if let Some(first) = definition(first_routine_id) {
        chosen.push(first);
    }
    // Hari pertama: insiden pertama DNS salah (fondasi M1 tetap terpakai;
    // kantor memakai varian tiket PC karyawan).
    let day1_id = if office {
        "office_dns_wrong"
    } else {
        "dns_misconfig"
    };
    let mut incident_picks: Vec<&IncidentDefinition> = Vec::new();
    if day == 1
        && let Some(dns) = definition(day1_id)
    {
        incident_picks.push(dns);
    }
    while incident_picks.len() < incident_count {
        // Utamakan yang paling jarang diulang; seri diputus RNG ter-seed.
        let mut candidates: Vec<&IncidentDefinition> = incidents
            .iter()
            .copied()
            .filter(|d| !incident_picks.iter().any(|p| p.id == d.id))
            .collect();
        if candidates.is_empty() {
            break;
        }
        candidates.sort_by_key(|d| repeat_count(&d.id));
        let min_repeat = candidates.first().map_or(0, |d| repeat_count(&d.id));
        let best: Vec<&IncidentDefinition> = candidates
            .into_iter()
            .filter(|d| repeat_count(&d.id) == min_repeat)
            .collect();
        if let Some(picked) = rng.pick(&best) {
            incident_picks.push(*picked);
        } else {
            break;
        }
    }
    // Prioritas ringan dulu, mayor belakangan (PRD Bagian 8 langkah 3).
    incident_picks.sort_by_key(|d| d.priority);
    // Hari pertama DNS tetap insiden pertama walau prioritasnya sedang.
    if day == 1
        && let Some(pos) = incident_picks.iter().position(|d| d.id == day1_id)
    {
        let dns = incident_picks.remove(pos);
        incident_picks.insert(0, dns);
    }
    // Task event dijamin masuk rencana (menggantikan insiden terakhir agar
    // jumlah task dan kurva XP per shift tidak berubah).
    if let Some(task_id) = event_task
        && !incident_picks.iter().any(|d| d.id == task_id)
        && let Some(def) = definition(task_id)
    {
        if let Some(last) = incident_picks.last_mut() {
            *last = def;
        } else {
            incident_picks.push(def);
        }
        incident_picks.sort_by_key(|d| d.priority);
    }
    chosen.extend(incident_picks);

    // Sisipkan task rutin tambahan di tengah shift.
    let mut extra_routines: Vec<&IncidentDefinition> = routines
        .iter()
        .copied()
        .filter(|d| d.id != first_routine_id)
        .collect();
    let mut insert_at = 3usize;
    while chosen.iter().filter(|d| d.is_routine()).count() < routine_count
        && !extra_routines.is_empty()
    {
        let idx = rng.below(extra_routines.len());
        let routine = extra_routines.remove(idx);
        let pos = insert_at.min(chosen.len());
        chosen.insert(pos, routine);
        insert_at += 3;
    }

    let tasks = chosen
        .into_iter()
        .enumerate()
        .map(|(i, def)| PlannedTask {
            definition_id: def.id.clone(),
            spawn_at_secs: if i == 0 {
                0.0
            } else if i == 1 {
                20.0
            } else {
                20.0 + (i as f32 - 1.0) * 45.0
            },
            variables: variables(&mut rng, company),
        })
        .collect();

    DailyPlan {
        seed,
        day,
        night,
        weather_key,
        event_key,
        company_id: company.to_string(),
        competitor_id: if event_key == "event.competitor" {
            competitor_id
        } else {
            None
        },
        event_task_id: event_task.map(str::to_string),
        event_sla_permille,
        physical_sla_permille: 1000,
        tasks,
        next_index: 0,
        done: 0,
    }
}

/// Aktifkan task terencana menjadi insiden aktif (SLA disesuaikan malam).
pub fn activate_task(task: &PlannedTask, night: bool) -> ActiveIncident {
    activate_task_event(task, night, 1000)
}

/// Aktifkan task dengan pengali SLA event/anggaran dalam permille (M5):
/// event berat 900 (lebih ketat), mitigasi anggaran bisa mengembalikannya
/// ke 1000 atau melonggarkan task fisik ke 1100.
pub fn activate_task_event(task: &PlannedTask, night: bool, sla_permille: u32) -> ActiveIncident {
    let def = task.definition();
    let mut sla = def.sla_secs * sla_permille as f32 / 1000.0;
    if night {
        sla *= 0.85;
    }
    ActiveIncident::begin_task(def, sla, task.variables.clone())
}

/// Insiden yang aktif di awal shift untuk hari tertentu (kompatibilitas M1).
pub fn incident_for_day(_day: u32) -> ActiveIncident {
    let def = definition_or_fallback("dns_misconfig");
    ActiveIncident::begin_task(
        def,
        def.sla_secs,
        TaskVariables {
            subnet: "10.77.3.0/24".to_string(),
            vlan: 100,
            tower: "Tower A".to_string(),
            customer: "Pelanggan-01".to_string(),
            device_id: "router-kantor".to_string(),
        },
    )
}

/// Alamat DNS salah yang dipakai hari ini; dipakai saat menyiapkan router.
pub fn faulty_dns_for_day(day: u32) -> std::net::Ipv4Addr {
    wrong_dns_for_day(day)
}

/// Ringkasan satu shift dalam simulasi headless.
#[derive(Debug, Clone, PartialEq)]
pub struct SimShift {
    pub day: u32,
    pub night: bool,
    pub tasks: u32,
    pub xp_gained: u32,
    pub total_xp: u32,
    pub reputation: i32,
}

/// Simulasi headless N shift: semua task selesai sebelum SLA.
///
/// Dipakai tes kurva XP (PRD Milestone 3: simulasi 20 shift, promosi tidak
/// boleh tercapai dalam 1-2 shift). Deterministik untuk seed yang sama.
pub fn simulate_shifts(
    slot: usize,
    start_day: u32,
    company: &str,
    rank: &str,
    shifts: u32,
) -> Vec<SimShift> {
    let mut history: Vec<TaskHistoryEntry> = Vec::new();
    let mut total_xp = 0u32;
    let mut reputation = crate::career::reputation::START_REPUTATION;
    let mut out = Vec::with_capacity(shifts as usize);
    for offset in 0..shifts {
        let day = start_day + offset;
        let plan = generate_plan(slot, day, company, rank, &history);
        let mut xp_gained = 0u32;
        for task in &plan.tasks {
            let def = task.definition();
            let repeats = history
                .iter()
                .filter(|h| {
                    h.definition_id == def.id && day.saturating_sub(h.day) <= 7 && h.resolved
                })
                .count() as u32;
            let first_time = !history
                .iter()
                .any(|h| h.definition_id == def.id && h.resolved);
            let mut xp = crate::career::xp::task_xp(def.base_xp, repeats, first_time);
            if plan.night {
                xp = (xp as f32 * crate::career::salary::NIGHT_XP_MULTIPLIER).round() as u32;
            }
            xp_gained += xp;
            reputation = crate::career::reputation::clamp(reputation + def.rep_resolve);
            history.push(TaskHistoryEntry {
                definition_id: def.id.clone(),
                day,
                resolved: true,
            });
        }
        total_xp += xp_gained;
        out.push(SimShift {
            day,
            night: plan.night,
            tasks: plan.total(),
            xp_gained,
            total_xp,
            reputation,
        });
    }
    out
}

/// Ringkasan satu shift dalam simulasi karier penuh lintas jabatan.
#[derive(Debug, Clone, PartialEq)]
pub struct CareerSimShift {
    pub day: u32,
    /// Jabatan saat shift ini dimainkan.
    pub rank: String,
    pub night: bool,
    pub tasks: u32,
    pub xp_gained: u32,
    pub total_xp: u32,
}

/// Simulasi karier sempurna hanya dari shift (tanpa XP kurikulum,
/// sandbox, bonus alat, atau kegagalan SLA): semua task selesai,
/// riwayat pengulangan terbawa antarjabatan, dan promosi dianggap
/// terjadi di akhir shift saat ambang XP tercapai (ujian + kurikulum
/// dianggap lulus). Dipakai mengukur berapa shift sampai tiap promosi
/// agar progresi tidak cepat tamat tetapi juga tidak grind membosankan.
pub fn simulate_career(
    slot: usize,
    company: &str,
    start_rank: &str,
    max_shifts: u32,
) -> Vec<CareerSimShift> {
    let mut history: Vec<TaskHistoryEntry> = Vec::new();
    let mut total_xp = 0u32;
    let mut rank = start_rank.to_string();
    let mut out = Vec::with_capacity(max_shifts as usize);
    for day in 1..=max_shifts {
        let plan = generate_plan(slot, day, company, &rank, &history);
        let mut xp_gained = 0u32;
        for task in &plan.tasks {
            let def = task.definition();
            let repeats = history
                .iter()
                .filter(|h| {
                    h.definition_id == def.id && day.saturating_sub(h.day) <= 7 && h.resolved
                })
                .count() as u32;
            let first_time = !history
                .iter()
                .any(|h| h.definition_id == def.id && h.resolved);
            let mut xp = crate::career::xp::task_xp(def.base_xp, repeats, first_time);
            if plan.night {
                xp = (xp as f32 * crate::career::salary::NIGHT_XP_MULTIPLIER).round() as u32;
            }
            xp_gained += xp;
            history.push(TaskHistoryEntry {
                definition_id: def.id.clone(),
                day,
                resolved: true,
            });
        }
        total_xp += xp_gained;
        out.push(CareerSimShift {
            day,
            rank: rank.clone(),
            night: plan.night,
            tasks: plan.total(),
            xp_gained,
            total_xp,
        });
        if let Some(threshold) = crate::career::xp::next_promotion_xp(&rank)
            && total_xp >= threshold
            && let Some(next) = crate::career::promotion::next_rank(&rank)
        {
            rank = next.to_string();
        }
    }
    out
}
