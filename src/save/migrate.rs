//! Migrasi versi save. Save lama tidak boleh rusak diam-diam.
//!
//! Versi 1 (Milestone 0) hanya berisi field inti. Versi 2 menambah progres
//! tutorial, status hari ini, bahasa, cap waktu, dan statistik shift.

use serde::Deserialize;
use serde_json::Value;

use super::model::{CareerPath, SAVE_VERSION, SaveData};
use crate::i18n::Lang;

/// Kegagalan migrasi save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrateError {
    /// Versi save lebih baru dari yang dikenal aplikasi, atau tidak didukung.
    UnsupportedVersion(u32),
    /// Isi JSON tidak sesuai format save.
    InvalidFormat(String),
}

#[derive(Debug, Deserialize)]
struct SaveV1 {
    #[allow(dead_code)]
    save_version: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    path: CareerPath,
    #[serde(default)]
    company: String,
    #[serde(default)]
    rank: String,
    #[serde(default)]
    xp: u32,
    #[serde(default = "default_reputation")]
    reputation: i32,
    #[serde(default)]
    money: u32,
    #[serde(default = "default_day")]
    day: u32,
}

fn default_reputation() -> i32 {
    70
}

fn default_day() -> u32 {
    1
}

fn migrate_v1(value: Value) -> Result<SaveData, MigrateError> {
    let old: SaveV1 = serde_json::from_value(value)
        .map_err(|err| MigrateError::InvalidFormat(err.to_string()))?;

    let company = match old.company.as_str() {
        "" | "ISP Lokal" => "local_isp".to_string(),
        other => other.to_string(),
    };
    let rank = match old.rank.as_str() {
        "" | "Junior NOC" | "junior_noc" => "junior_noc".to_string(),
        other => other.to_string(),
    };

    Ok(SaveData {
        save_version: SAVE_VERSION,
        name: old.name,
        path: old.path,
        company,
        rank,
        xp: old.xp,
        reputation: old.reputation,
        money: old.money,
        day: old.day.max(1),
        tutorial_done: false,
        resolved_today: false,
        language: Lang::Id,
        saved_at: 0,
        shifts_worked: 0,
        incidents_resolved: 0,
        task_history: Vec::new(),
        owned_tools: Vec::new(),
        fired_count: 0,
        completed_curriculum_tasks: Vec::new(),
        completed_quizzes: Vec::new(),
        sandbox_xp_day: 0,
        sandbox_xp_today: 0,
        exam_cooldown_until_xp: 0,
        exam_attempts: 0,
        minigames_done: Vec::new(),
        previous_company: String::new(),
        competitor_company: String::new(),
        company_transfers: 0,
        salary_permille: 1000,
        budget_balance: 0,
        company_upgrades: Vec::new(),
        budget_spent: 0,
        owned_racks: Vec::new(),
        rack_slots: Vec::new(),
        rack_placements: Vec::new(),
        live_customers_repaired: 0,
        live_complaints: 0,
        live_towers_restored: 0,
        live_outages_handled: 0,
        office_tickets_resolved: 0,
        meetings_protected: 0,
        meeting_drops: 0,
        pages_printed: 0,
        security_contained: 0,
    })
}

/// Naikkan save versi lama ke versi terbaru.
///
/// Versi yang belum dikenal ditolak dengan error agar pemanggil bisa membuat
/// backup file lama dan memberi pesan ke pemain, bukan menghapus data.
pub fn migrate_value(value: Value) -> Result<SaveData, MigrateError> {
    let version = value
        .get("save_version")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(|| MigrateError::InvalidFormat("field save_version tidak ada".to_string()))?;

    let mut data = match version {
        1 => migrate_v1(value),
        // v2..v6 -> v7: field baru memakai #[serde(default)], cukup
        // naikkan versi; statistik live mulai dari 0 di save lama.
        2..=6 => {
            let mut data: SaveData = serde_json::from_value(value)
                .map_err(|err| MigrateError::InvalidFormat(err.to_string()))?;
            data.save_version = SAVE_VERSION;
            Ok(data)
        }
        v if v == SAVE_VERSION => serde_json::from_value(value)
            .map_err(|err| MigrateError::InvalidFormat(err.to_string())),
        other => Err(MigrateError::UnsupportedVersion(other)),
    }?;
    normalize_path(&mut data);
    crate::career::racks::ensure_starting_racks(&mut data);
    Ok(data)
}

/// Jaga konsistensi jalur/jabatan/perusahaan (M6): save lama tidak pernah
/// bisa membuat karakter kantor, tetapi bila field-nya tidak selaras
/// (mis. suntingan manual), petakan tingkat jabatan ke jalur yang dipilih
/// dan perusahaan ke perusahaan awal jalur itu, tanpa mengubah progres.
fn normalize_path(data: &mut SaveData) {
    // Nilai suntingan/rusak dijepit ke rentang aman, progres tidak
    // dihapus. Batas ini mencegah overflow aritmetika, alokasi
    // vektor raksasa, dan string UI tak berujung dari save rusak.
    data.reputation = data.reputation.clamp(0, 100);
    data.day = data.day.clamp(1, 100_000);
    data.xp = data.xp.min(10_000_000);
    data.money = data.money.min(1_000_000_000);
    data.budget_balance = data.budget_balance.min(1_000_000_000);
    data.budget_spent = data.budget_spent.min(1_000_000_000);
    data.salary_permille = data.salary_permille.clamp(100, 5000);
    for value in [
        &mut data.shifts_worked,
        &mut data.incidents_resolved,
        &mut data.fired_count,
        &mut data.sandbox_xp_today,
        &mut data.exam_attempts,
        &mut data.company_transfers,
        &mut data.live_customers_repaired,
        &mut data.live_complaints,
        &mut data.live_towers_restored,
        &mut data.live_outages_handled,
        &mut data.office_tickets_resolved,
        &mut data.meetings_protected,
        &mut data.meeting_drops,
        &mut data.pages_printed,
        &mut data.security_contained,
    ] {
        *value = (*value).min(1_000_000);
    }
    data.sandbox_xp_day = data.sandbox_xp_day.min(100_000);
    data.exam_cooldown_until_xp = data.exam_cooldown_until_xp.min(10_000_000);
    for text in [
        &mut data.name,
        &mut data.company,
        &mut data.rank,
        &mut data.previous_company,
        &mut data.competitor_company,
    ] {
        *text = text.chars().take(64).collect();
    }
    if data.task_history.len() > 500 {
        let keep_from = data.task_history.len() - 500;
        data.task_history.drain(..keep_from);
    }
    for entry in &mut data.task_history {
        entry.definition_id = entry.definition_id.chars().take(64).collect();
        entry.day = entry.day.min(100_000);
    }
    for list in [
        &mut data.owned_tools,
        &mut data.completed_curriculum_tasks,
        &mut data.minigames_done,
        &mut data.company_upgrades,
        &mut data.owned_racks,
    ] {
        list.truncate(128);
        for item in list.iter_mut() {
            *item = item.chars().take(64).collect();
        }
    }
    data.rack_slots.truncate(6);
    data.rack_placements.truncate(32);
    for item in &mut data.rack_placements {
        *item = item.chars().take(64).collect();
    }
    data.completed_quizzes.retain(|module| *module <= 10);
    data.completed_quizzes.sort_unstable();
    data.completed_quizzes.dedup();
    let level = crate::career::promotion::rank_level(&data.rank) as usize;
    match data.path {
        CareerPath::OfficeIt => {
            if !crate::career::office::is_office_rank(&data.rank) {
                data.rank = crate::career::office::OFFICE_RANKS
                    .get(level)
                    .copied()
                    .unwrap_or(crate::career::office::OFFICE_RANKS[0])
                    .to_string();
            }
            if !crate::career::office::is_office_company(&data.company) {
                data.company = crate::career::office::DEFAULT_OFFICE_COMPANY.to_string();
            }
        }
        CareerPath::Noc => {
            if crate::career::office::is_office_rank(&data.rank) {
                data.rank = crate::career::promotion::RANKS
                    .get(level)
                    .copied()
                    .unwrap_or(crate::career::promotion::RANKS[0])
                    .to_string();
            }
            if crate::career::office::is_office_company(&data.company) {
                data.company = "local_isp".to_string();
            }
        }
    }
}
