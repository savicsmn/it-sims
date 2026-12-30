//! Jadwal shift siang/malam.
//!
//! Milestone 1: satu shift siang 08.00–16.00. Jadwal malam dan rotasi
//! menyusul Milestone 5.

use super::clock::SHIFT_SECONDS;

/// Panjang shift dalam detik nyata.
pub const DAY_SHIFT_SECS: f32 = SHIFT_SECONDS;

/// True bila jam game saat ini masuk shift siang.
pub fn is_day_shift(game_minute: u32) -> bool {
    (8 * 60..16 * 60).contains(&game_minute)
}
