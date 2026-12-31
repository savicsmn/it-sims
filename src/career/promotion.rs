//! Syarat promosi: XP cukup plus lulus ujian promosi (PRD Bagian 9/12).
//!
//! Ujian itu sendiri ada di `education::exam`; di sini hanya urutan
//! jabatan dan ambang XP-nya.

use super::xp::next_promotion_xp;

/// Urutan jabatan NOC dari terendah ke tertinggi.
pub const RANKS: [&str; 4] = ["junior_noc", "engineer_noc", "senior_noc", "kepala_noc"];

/// Jabatan berikutnya; `None` untuk Kepala NOC (tertinggi) atau jabatan
/// yang tidak dikenal.
pub fn next_rank(rank: &str) -> Option<&'static str> {
    match rank {
        "junior_noc" => Some("engineer_noc"),
        "engineer_noc" => Some("senior_noc"),
        "senior_noc" => Some("kepala_noc"),
        _ => None,
    }
}

/// Tingkat jabatan 0..=3 untuk membandingkan kunci jabatan.
/// Jabatan tidak dikenal diperlakukan sebagai Junior.
pub fn rank_level(rank: &str) -> u32 {
    RANKS.iter().position(|r| *r == rank).unwrap_or(0) as u32
}

/// True bila XP sudah mencapai ambang ujian promosi berikutnya.
pub fn xp_ready_for_exam(rank: &str, xp: u32) -> bool {
    next_promotion_xp(rank).is_some_and(|threshold| xp >= threshold)
}
