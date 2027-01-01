//! Model data save slot karakter. Versi 2 menambah progres tutorial, status
//! insiden harian, bahasa, dan statistik karier untuk Milestone 1.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

/// Versi format save saat ini. Wajib dinaikkan bila struktur berubah.
pub const SAVE_VERSION: u32 = 7;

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
    /// ID task kurikulum M4 yang sudah pernah selesai (m01t1..m10t3).
    #[serde(default)]
    pub completed_curriculum_tasks: Vec<String>,
    /// Modul M4 yang kuisnya sudah lulus.
    #[serde(default)]
    pub completed_quizzes: Vec<u8>,
    /// Hari terakhir XP edukasi sandbox diklaim (batas harian M4).
    #[serde(default)]
    pub sandbox_xp_day: u32,
    /// XP edukasi sandbox yang sudah diklaim pada hari itu.
    #[serde(default)]
    pub sandbox_xp_today: u32,
    /// XP minimum sebelum boleh ujian promosi lagi setelah gagal (M4).
    #[serde(default)]
    pub exam_cooldown_until_xp: u32,
    /// Berapa kali ujian promosi pernah ditempuh (M4).
    #[serde(default)]
    pub exam_attempts: u32,
    /// ID mini-game tangan yang sudah pernah selesai (M4).
    #[serde(default)]
    pub minigames_done: Vec<String>,
    /// Perusahaan sebelumnya sebelum pindah terakhir (M5); kosong bila belum.
    #[serde(default)]
    pub previous_company: String,
    /// Perusahaan lama yang kini jadi kompetitor di event (M5).
    #[serde(default)]
    pub competitor_company: String,
    /// Berapa kali karakter pindah perusahaan (M5).
    #[serde(default)]
    pub company_transfers: u32,
    /// Pengali gaji dasar dalam permille dari tawaran perusahaan (M5).
    /// 1000 = gaji dasar jabatan persis; ikut terbawa saat promosi.
    #[serde(default = "default_salary_permille")]
    pub salary_permille: u32,
    /// Saldo anggaran upgrade perusahaan, hanya Kepala NOC (M5).
    #[serde(default)]
    pub budget_balance: u32,
    /// Upgrade perusahaan yang dibeli dari anggaran (boleh berulang, maks
    /// level per jenis dibatasi logika anggaran; milik perusahaan, tidak
    /// ikut saat pindah).
    #[serde(default)]
    pub company_upgrades: Vec<String>,
    /// Total anggaran yang sudah dibelanjakan di perusahaan ini (M5).
    #[serde(default)]
    pub budget_spent: u32,
    /// Rack ruang server yang sudah terbeli (awal: network saja).
    #[serde(default)]
    pub owned_racks: Vec<String>,
    /// Susunan rack per slot ruang server (6 slot, "" = kosong).
    #[serde(default)]
    pub rack_slots: Vec<String>,
    /// Penempatan bebas rack: "id:x:z:yaw_deg" di lantai ruang server.
    #[serde(default)]
    pub rack_placements: Vec<String>,
    /// Statistik pelanggan hidup yang diperbaiki jarak jauh.
    #[serde(default)]
    pub live_customers_repaired: u32,
    /// Statistik komplain pelanggan/endpoint yang pernah muncul.
    #[serde(default)]
    pub live_complaints: u32,
    /// Statistik tower/AP yang dipulihkan dari dashboard.
    #[serde(default)]
    pub live_towers_restored: u32,
    /// Statistik kejadian listrik padam yang ditangani.
    #[serde(default)]
    pub live_outages_handled: u32,
    /// Statistik tiket karyawan kantor yang ditutup dari dashboard.
    #[serde(default)]
    pub office_tickets_resolved: u32,
    /// Statistik rapat kantor yang dilindungi QoS.
    #[serde(default)]
    pub meetings_protected: u32,
    /// Statistik rapat kantor yang sempat putus.
    #[serde(default)]
    pub meeting_drops: u32,
    /// Statistik halaman printer kantor yang tercetak.
    #[serde(default)]
    pub pages_printed: u32,
    /// Statistik insiden phishing/ransomware yang tertahan.
    #[serde(default)]
    pub security_contained: u32,
}

fn default_salary_permille() -> u32 {
    1000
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
            completed_curriculum_tasks: Vec::new(),
            completed_quizzes: Vec::new(),
            sandbox_xp_day: 0,
            sandbox_xp_today: 0,
            exam_cooldown_until_xp: 0,
            exam_attempts: 0,
            minigames_done: Vec::new(),
            previous_company: String::new(),
            competitor_company: String::new(),
            company_transfers: 0,
            salary_permille: 1000,
            owned_racks: vec!["network".to_string()],
            rack_slots: vec![
                "network".to_string(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ],
            rack_placements: vec!["network:1.50:-2.92:0".to_string()],
            budget_balance: 0,
            company_upgrades: Vec::new(),
            budget_spent: 0,
            live_customers_repaired: 0,
            live_complaints: 0,
            live_towers_restored: 0,
            live_outages_handled: 0,
            office_tickets_resolved: 0,
            meetings_protected: 0,
            meeting_drops: 0,
            pages_printed: 0,
            security_contained: 0,
        }
    }
}

impl SaveData {
    /// Karakter baru untuk slot kosong.
    pub fn new_character(name: &str, path: CareerPath, language: Lang) -> Self {
        // Jalur kantor (M6) mulai sebagai Junior IT Kantor di perusahaan
        // kantor kecil; jalur NOC tetap persis seperti sebelumnya.
        let (company, rank) = match path {
            CareerPath::Noc => ("local_isp", "junior_noc"),
            CareerPath::OfficeIt => ("kantor_kecil", "junior_office"),
        };
        Self {
            name: name.trim().to_string(),
            path,
            company: company.to_string(),
            rank: rank.to_string(),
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
