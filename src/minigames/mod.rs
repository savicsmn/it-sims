//! Mini-game tangan: fiber, SFP, kabel LAN, PSU/UPS (PRD Bagian 16).
//!
//! Semua state machine murni: urutan langkah benar menyelesaikan,
//! salah urutan mencatat kesalahan dan bisa diulang tanpa game over.

pub mod cable;
pub mod drag;
pub mod fiber;
pub mod psu;
pub mod sfp;

use crate::save::model::SaveData;

/// ID mini-game, urut indeks UI `MinigameOpen(0..=3)`.
pub const MINIGAME_IDS: [&str; 4] = ["fiber", "sfp", "cable", "psu"];

/// Catat mini-game selesai di save (unik). True bila baru pertama kali.
pub fn record_minigame(data: &mut SaveData, id: &str) -> bool {
    if data.minigames_done.iter().any(|done| done == id) {
        return false;
    }
    data.minigames_done.push(id.to_string());
    true
}
