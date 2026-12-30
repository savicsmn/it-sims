//! Jadwal shift siang/malam (M3).
//!
//! Generator harian menentukan shift malam secara ter-seed (sekitar 1 dari
//! 5 hari setelah dua hari pertama): alert lebih sedikit tapi lebih berat,
//! gaji lembur 1,5x. Lihat `incidents::generator::generate_plan`.

use super::clock::SHIFT_SECONDS;

/// Panjang shift dalam detik nyata.
pub const DAY_SHIFT_SECS: f32 = SHIFT_SECONDS;
/// Panjang shift malam dalam detik nyata (sama, 8 jam game).
pub const NIGHT_SHIFT_SECS: f32 = SHIFT_SECONDS;

/// True bila jam game saat ini masuk shift siang.
pub fn is_day_shift(game_minute: u32) -> bool {
    (8 * 60..16 * 60).contains(&game_minute)
}

/// True bila jam game saat ini masuk shift malam (22.00–06.00).
pub fn is_night_shift(game_minute: u32) -> bool {
    !(6 * 60..22 * 60).contains(&game_minute)
}
