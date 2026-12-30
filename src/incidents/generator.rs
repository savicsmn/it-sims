//! Generator task harian deterministik Milestone 3 (PRD Bagian 8).
//!
//! Seed = hash(slot, hari, perusahaan): hari yang sama di slot yang sama
//! selalu menghasilkan rencana yang sama (anti save-scumming XP), hari
//! berbeda variabelnya berubah. RNG kecil sendiri (splitmix64) agar tidak
//! menambah dependensi dan tidak mengalokasi di sistem panas.

use bevy::prelude::Resource;

use super::ActiveIncident;
use super::definitions::{IncidentDefinition, definition, pool_for_rank};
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
        definition(&self.definition_id).expect("definisi task terencana harus ada")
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

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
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

fn variables(rng: &mut Rng) -> TaskVariables {
    TaskVariables {
        subnet: format!("10.{}.{}.0/24", rng.below(200) + 10, rng.below(200) + 10),
        vlan: (rng.below(400) + 10) as u16,
        tower: rng.pick(&TOWERS).to_string(),
        customer: rng.pick(&CUSTOMERS).to_string(),
        device_id: rng.pick(&DEVICES).to_string(),
    }
}

/// Jumlah task per shift menurut jabatan dan siang/malam.
/// Shift malam: alert lebih sedikit tapi lebih berat (PRD Bagian 8).
fn task_counts(rank: &str, night: bool) -> (usize, usize) {
    // (rutin, insiden)
    match (rank, night) {
        (_, true) => (1, 4),
        ("junior_noc", false) => (2, 6),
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
    let seed = seed_for(slot, day, company);
    let mut rng = Rng(seed);
    // Dua hari pertama selalu siang agar pemain baru belajar alurnya dulu.
    let night = day > 2 && rng.below(5) == 0;
    let weather_key = *rng.pick(&[
        "weather.clear",
        "weather.clear",
        "weather.rain",
        "weather.hot",
        "weather.storm",
    ]);
    let event_key = if night {
        *rng.pick(&["event.none", "event.none", "event.power", "event.vip"])
    } else {
        *rng.pick(&[
            "event.none",
            "event.none",
            "event.none",
            "event.vip",
            "event.audit",
        ])
    };

    let pool = pool_for_rank(rank);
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
    // Task rutin pertama selalu cek dashboard (alur shift PRD Bagian 8).
    if let Some(first) = definition("check_dashboard") {
        chosen.push(first);
    }
    // Hari pertama: insiden pertama DNS salah (fondasi M1 tetap terpakai).
    let mut incident_picks: Vec<&IncidentDefinition> = Vec::new();
    if day == 1
        && let Some(dns) = definition("dns_misconfig")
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
        let min_repeat = repeat_count(&candidates[0].id);
        let best: Vec<&IncidentDefinition> = candidates
            .into_iter()
            .filter(|d| repeat_count(&d.id) == min_repeat)
            .collect();
        incident_picks.push(*rng.pick(&best));
    }
    // Prioritas ringan dulu, mayor belakangan (PRD Bagian 8 langkah 3).
    incident_picks.sort_by_key(|d| d.priority);
    // Hari pertama DNS tetap insiden pertama walau prioritasnya sedang.
    if day == 1
        && let Some(pos) = incident_picks.iter().position(|d| d.id == "dns_misconfig")
    {
        let dns = incident_picks.remove(pos);
        incident_picks.insert(0, dns);
    }
    chosen.extend(incident_picks);

    // Sisipkan task rutin tambahan di tengah shift.
    let mut extra_routines: Vec<&IncidentDefinition> = routines
        .iter()
        .copied()
        .filter(|d| d.id != "check_dashboard")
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
            variables: variables(&mut rng),
        })
        .collect();

    DailyPlan {
        seed,
        day,
        night,
        weather_key,
        event_key,
        tasks,
        next_index: 0,
        done: 0,
    }
}

/// Aktifkan task terencana menjadi insiden aktif (SLA disesuaikan malam).
pub fn activate_task(task: &PlannedTask, night: bool) -> ActiveIncident {
    let def = task.definition();
    let sla = if night {
        def.sla_secs * 0.85
    } else {
        def.sla_secs
    };
    ActiveIncident::begin_task(def, sla, task.variables.clone())
}

/// Insiden yang aktif di awal shift untuk hari tertentu (kompatibilitas M1).
pub fn incident_for_day(_day: u32) -> ActiveIncident {
    let def = definition("dns_misconfig").expect("definisi DNS ada");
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
