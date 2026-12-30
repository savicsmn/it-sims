//! Model data save slot karakter. Versi awal; field ditambah lewat migrasi.

use serde::{Deserialize, Serialize};

/// Versi format save saat ini. Wajib dinaikkan bila struktur berubah.
pub const SAVE_VERSION: u32 = 1;

/// Jalur karier yang dipilih saat membuat karakter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CareerPath {
    Noc,
    OfficeIt,
}

/// Data satu slot karakter yang disimpan ke JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub save_version: u32,
    pub name: String,
    pub path: CareerPath,
    pub company: String,
    pub rank: String,
    pub xp: u32,
    pub reputation: i32,
    pub money: u32,
    pub day: u32,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            save_version: SAVE_VERSION,
            name: String::new(),
            path: CareerPath::Noc,
            company: String::new(),
            rank: "Junior NOC".to_string(),
            xp: 0,
            reputation: 70,
            money: 0,
            day: 1,
        }
    }
}
