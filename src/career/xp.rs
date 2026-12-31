//! Konstanta dan fungsi kurva XP sesuai SPESIFIKASI-AI.md Bagian 9.
//!
//! XP lama dan sulit di semua tingkat. Angka ini acuan; boleh dituning
//! sekitar ±20%, tidak boleh dipercepat drastis.

/// Total XP kumulatif yang dibutuhkan untuk siap ujian promosi:
/// Junior→Engineer, Engineer→Senior, Senior→Kepala NOC.
pub const PROMOTION_XP: [u32; 3] = [3_000, 9_000, 20_000];

/// Batas bawah pengali XP saat task jenis sama diulang (20% XP dasar).
pub const MIN_REPEAT_FRACTION: f32 = 0.2;

/// Pengali XP tiap pengulangan task sama dalam 7 hari terakhir (`0.7^n`).
pub const REPEAT_DECAY: f32 = 0.7;

/// Pengali pertama kali task jenis itu dikerjakan dengan benar.
pub const FIRST_TIME_BONUS: f32 = 1.5;

/// XP dasar insiden DNS salah untuk Milestone 1 (rentang junior 20–50).
pub const DNS_INCIDENT_XP: u32 = 40;

/// Pengali XP untuk `repeat_count` pengulangan dalam 7 hari terakhir.
pub fn repeat_multiplier(repeat_count: u32) -> f32 {
    REPEAT_DECAY
        .powi(repeat_count.min(32) as i32)
        .max(MIN_REPEAT_FRACTION)
}

/// Hitung XP task dengan pengulangan mengecil dan bonus pertama kali.
pub fn task_xp(base_xp: u32, repeat_count: u32, first_time: bool) -> u32 {
    let mut multiplier = repeat_multiplier(repeat_count);
    if first_time {
        multiplier *= FIRST_TIME_BONUS;
    }
    ((base_xp as f32) * multiplier).round() as u32
}

/// Ambang XP berikutnya untuk jabatan saat ini; None untuk jabatan tertinggi.
pub fn next_promotion_xp(rank: &str) -> Option<u32> {
    // Ambang sama untuk jalur kantor (sejajar, XP lama-sulit PRD Bagian 9).
    match rank {
        "junior_noc" | "junior_office" => Some(PROMOTION_XP[0]),
        "engineer_noc" | "engineer_office" => Some(PROMOTION_XP[1]),
        "senior_noc" | "senior_office" => Some(PROMOTION_XP[2]),
        _ => None,
    }
}
