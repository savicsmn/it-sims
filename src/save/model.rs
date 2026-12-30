//! Model data save slot karakter. Versi 2 menambah progres tutorial, status
//! insiden harian, bahasa, dan statistik karier untuk Milestone 1.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

/// Versi format save saat ini. Wajib dinaikkan bila struktur berubah.
pub const SAVE_VERSION: u32 = 3;

/// Jumlah slot simpan minimal sesuai SPESIFIKASI-AI.md Bagian 14.
pub const MAX_SLOTS: usize = 5;

/// Jalur karier yang dipilih saat membuat karakter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CareerPath {
    #[default]
    Noc,
    OfficeIt,
}

/// Satu catatan penyelesaian task untuk pengulangan XP 7 hari (M3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskHistoryEntry {
    pub definition_id: String,
    pub day: u32,
    pub resolved: bool,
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
    /// Riwayat task 14 hari terakhir (pengulangan XP + variasi generator).
    #[serde(default)]
    pub task_history: Vec<TaskHistoryEntry>,
    /// ID alat pribadi yang sudah dibeli dari gaji (upgrade alat M3).
    #[serde(default)]
    pub owned_tools: Vec<String>,
    /// Berapa kali karakter pernah dipecat (reputasi 0).
    #[serde(default)]
    pub fired_count: u32,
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
            task_history: Vec::new(),
            owned_tools: Vec::new(),
            fired_count: 0,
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

    /// Catat hasil task dan buang riwayat lebih tua dari 14 hari.
    pub fn record_task(&mut self, definition_id: &str, resolved: bool) {
        let day = self.day;
        self.task_history.push(TaskHistoryEntry {
            definition_id: definition_id.to_string(),
            day,
            resolved,
        });
        self.task_history
            .retain(|h| day.saturating_sub(h.day) <= 14);
    }

    /// Pengulangan task jenis sama yang berhasil dalam 7 hari terakhir.
    pub fn repeat_count(&self, definition_id: &str) -> u32 {
        self.task_history
            .iter()
            .filter(|h| {
                h.definition_id == definition_id
                    && h.resolved
                    && self.day.saturating_sub(h.day) <= 7
            })
            .count() as u32
    }

    pub fn has_done_task(&self, definition_id: &str) -> bool {
        self.task_history
            .iter()
            .any(|h| h.definition_id == definition_id && h.resolved)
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
