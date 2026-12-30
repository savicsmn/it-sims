//! Model data save slot karakter. Versi 2 menambah progres tutorial, status
//! insiden harian, bahasa, dan statistik karier untuk Milestone 1.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

/// Versi format save saat ini. Wajib dinaikkan bila struktur berubah.
pub const SAVE_VERSION: u32 = 2;

/// Jumlah slot simpan minimal sesuai SPESIFIKASI-AI.md Bagian 14.
pub const MAX_SLOTS: usize = 5;

/// Jalur karier yang dipilih saat membuat karakter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CareerPath {
    #[default]
    Noc,
    OfficeIt,
}

/// Data satu slot karakter yang disimpan ke JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub save_version: u32,
    pub name: String,
    pub path: CareerPath,
    /// ID perusahaan (ditampilkan lewat i18n, mis. `company.local_isp`).
    pub company: String,
    /// ID jabatan (ditampilkan lewat i18n, mis. `rank.junior_noc`).
    pub rank: String,
    pub xp: u32,
    pub reputation: i32,
    pub money: u32,
    pub day: u32,
    /// Tutorial singkat sudah pernah diselesaikan.
    #[serde(default)]
    pub tutorial_done: bool,
    /// Insiden hari ini sudah diselesaikan dan hadiahnya sudah diberikan.
    #[serde(default)]
    pub resolved_today: bool,
    /// Bahasa pilihan karakter.
    #[serde(default)]
    pub language: Lang,
    /// Waktu simpan terakhir (detik Unix); 0 bila belum pernah disimpan.
    #[serde(default)]
    pub saved_at: u64,
    #[serde(default)]
    pub shifts_worked: u32,
    #[serde(default)]
    pub incidents_resolved: u32,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            save_version: SAVE_VERSION,
            name: String::new(),
            path: CareerPath::Noc,
            company: "local_isp".to_string(),
            rank: "junior_noc".to_string(),
            xp: 0,
            reputation: 70,
            money: 0,
            day: 1,
            tutorial_done: false,
            resolved_today: false,
            language: Lang::Id,
            saved_at: 0,
            shifts_worked: 0,
            incidents_resolved: 0,
        }
    }
}

impl SaveData {
    /// Karakter baru untuk slot kosong.
    pub fn new_character(name: &str, path: CareerPath, language: Lang) -> Self {
        Self {
            name: name.trim().to_string(),
            path,
            language,
            ..Self::default()
        }
    }

    /// Perbarui cap waktu sebelum menulis ke disk.
    pub fn touch_saved_at(&mut self) {
        self.saved_at = unix_now();
    }
}

/// Detik sejak epoch Unix; 0 bila jam sistem tidak tersedia.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
