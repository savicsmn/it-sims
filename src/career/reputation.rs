//! Reputasi 0–100 dan kondisi dipecat.
//!
//! Milestone 1 memakai aturan dasar: selesai insiden +1, gagal SLA −3,
//! reputasi 0 berarti dipecat. Aturan lengkap per jenis insiden menyusul M3.

pub const MIN_REPUTATION: i32 = 0;
pub const MAX_REPUTATION: i32 = 100;
pub const START_REPUTATION: i32 = 70;

pub const RESOLVE_DELTA: i32 = 1;
pub const FAIL_DELTA: i32 = -3;

pub fn clamp(value: i32) -> i32 {
    value.clamp(MIN_REPUTATION, MAX_REPUTATION)
}

/// Apakah karakter harus masuk state Fired.
pub fn is_fired(reputation: i32) -> bool {
    reputation <= MIN_REPUTATION
}
