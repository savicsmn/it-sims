//! Reputasi 0–100 dan kondisi dipecat (PRD Bagian 9).
//!
//! Selesai sebelum SLA +1..+3 sesuai berat task, lewat SLA −2..−6 sesuai
//! definisi task, reputasi 0 berarti dipecat. Angka per task ada di
//! `assets/data/incidents.ron`; konstanta di sini untuk kompatibilitas M1.

pub const MIN_REPUTATION: i32 = 0;
pub const MAX_REPUTATION: i32 = 100;
pub const START_REPUTATION: i32 = 70;
/// Reputasi awal saat melamar lagi setelah dipecat (lebih rendah).
pub const REHIRE_REPUTATION: i32 = 40;

pub const RESOLVE_DELTA: i32 = 1;
pub const FAIL_DELTA: i32 = -3;

pub fn clamp(value: i32) -> i32 {
    value.clamp(MIN_REPUTATION, MAX_REPUTATION)
}

/// Apakah karakter harus masuk state Fired.
pub fn is_fired(reputation: i32) -> bool {
    reputation <= MIN_REPUTATION
}
