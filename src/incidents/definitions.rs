//! Definisi insiden dan task rutin Milestone 3, dibaca dari
//! `assets/data/incidents.ron` (ditanam saat build, tanpa IO runtime).
//!
//! Pool Junior + Engineer sesuai PRD Bagian 8. Pool Senior/Kepala dan
//! mini-game tangan menyusul Milestone 4; untuk jabatan di atas Engineer
//! generator memakai pool Engineer agar shift tetap bisa dimainkan.

use std::sync::OnceLock;

use serde::Deserialize;

/// Cara task diselesaikan lewat UI yang sudah ada (dashboard, terminal,
/// form config bebas, atau interaksi perangkat di ruangan).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum TaskAction {
    Dashboard,
    Terminal,
    Config,
    Interact,
}

impl TaskAction {
    pub const fn hint_key(self) -> &'static str {
        match self {
            Self::Dashboard => "hud.task_hint.dashboard",
            Self::Terminal => "hud.task_hint.terminal",
            Self::Config => "hud.task_hint.config",
            Self::Interact => "hud.task_hint.interact",
        }
    }
}

/// Prioritas alert untuk warna dan urutan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Priority {
    Rendah,
    Sedang,
    Tinggi,
}

/// Satu definisi task dari `incidents.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct IncidentDefinition {
    pub id: String,
    pub min_rank: String,
    pub category: String,
    pub action: TaskAction,
    pub priority: Priority,
    pub base_xp: u32,
    pub sla_secs: f32,
    pub rep_resolve: i32,
    pub rep_fail: i32,
    #[serde(default)]
    pub validations: Vec<String>,
    /// Perusahaan tempat task ini muncul (M5). Kosong = semua perusahaan;
    /// terisi = eksklusif perusahaan itu, sehingga pool berubah saat pindah.
    #[serde(default)]
    pub companies: Vec<String>,
    /// Jalur karier pemilik task (M6): "noc" (default data lama) atau
    /// "office". Pool kedua jalur tidak pernah tercampur.
    #[serde(default = "default_path")]
    pub path: String,
}

fn default_path() -> String {
    "noc".to_string()
}

impl IncidentDefinition {
    pub fn title_key(&self) -> String {
        if self.id == "dns_misconfig" {
            "incident.dns.title".to_string()
        } else {
            format!("incident.{}.title", self.id)
        }
    }

    pub fn summary_key(&self) -> String {
        if self.id == "dns_misconfig" {
            "incident.dns.summary".to_string()
        } else {
            format!("incident.{}.summary", self.id)
        }
    }

    pub fn is_routine(&self) -> bool {
        self.category == "routine"
    }
}

const INCIDENTS_RON: &str = include_str!("../../assets/data/incidents.ron");

/// Semua definisi task (di-parse sekali, lalu dipakai bersama).
pub fn definitions() -> &'static [IncidentDefinition] {
    static DEFS: OnceLock<Vec<IncidentDefinition>> = OnceLock::new();
    DEFS.get_or_init(|| match ron::from_str(INCIDENTS_RON) {
        Ok(defs) => defs,
        Err(err) => {
            eprintln!("[it-sims] ERROR definisi insiden rusak: {err}");
            vec![fallback_definition()]
        }
    })
}

/// Cari definisi berdasarkan ID.
pub fn definition(id: &str) -> Option<&'static IncidentDefinition> {
    definitions().iter().find(|d| d.id == id)
}

/// Definisi berdasarkan ID, atau fallback tercatat bila ID lama/
/// rusak tidak dikenal. Tidak pernah panic di tengah shift.
pub fn definition_or_fallback(id: &str) -> &'static IncidentDefinition {
    if let Some(def) = definition(id) {
        return def;
    }
    eprintln!("[it-sims] ERROR definisi task tidak dikenal: {id}; memakai fallback");
    static FALLBACK: OnceLock<IncidentDefinition> = OnceLock::new();
    FALLBACK.get_or_init(fallback_definition)
}

/// Urutan tingkat jabatan untuk menyaring pool insiden.
pub fn rank_level(rank: &str) -> u32 {
    match rank {
        "junior_noc" | "junior_office" => 0,
        "engineer_noc" | "engineer_office" => 1,
        "senior_noc" | "senior_office" => 2,
        "kepala_noc" | "kepala_office" => 3,
        _ => 0,
    }
}

/// Kunci jalur ("noc"/"office") dari ID jabatan.
pub fn path_key_of_rank(rank: &str) -> &'static str {
    if rank.ends_with("_office") {
        "office"
    } else {
        "noc"
    }
}

/// Pool task yang terbuka untuk jabatan tertentu (rutin selalu terbuka).
pub fn pool_for_rank(rank: &str) -> Vec<&'static IncidentDefinition> {
    let level = rank_level(rank);
    let path = path_key_of_rank(rank);
    definitions()
        .iter()
        .filter(|d| d.path == path && rank_level(&d.min_rank) <= level)
        .collect()
}

/// Pool task untuk jabatan + perusahaan tertentu (M5): task umum selalu
/// masuk, task eksklusif hanya masuk di perusahaannya.
pub fn pool_for_company(rank: &str, company: &str) -> Vec<&'static IncidentDefinition> {
    pool_for_rank(rank)
        .into_iter()
        .filter(|d| d.companies.is_empty() || d.companies.iter().any(|c| c == company))
        .collect()
}

/// Jenis insiden (kompatibilitas M1/M2 + pemetaan ke definisi M3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IncidentKind {
    DnsMisconfig,
    Other,
}

impl IncidentKind {
    pub const fn id(self) -> &'static str {
        match self {
            Self::DnsMisconfig => "dns_misconfig",
            Self::Other => "other",
        }
    }

    pub fn title_key(self) -> String {
        match self {
            Self::DnsMisconfig => "incident.dns.title".to_string(),
            Self::Other => "hud.alert_label".to_string(),
        }
    }

    pub fn summary_key(self) -> String {
        match self {
            Self::DnsMisconfig => "incident.dns.summary".to_string(),
            Self::Other => "hud.alert_none".to_string(),
        }
    }

    /// Batas waktu SLA dalam detik nyata (1 detik nyata = 1 menit game).
    pub const fn sla_secs(self) -> f32 {
        240.0
    }

    /// XP dasar insiden.
    pub const fn base_xp(self) -> u32 {
        match self {
            Self::DnsMisconfig => crate::career::xp::DNS_INCIDENT_XP,
            Self::Other => 30,
        }
    }

    pub const fn priority(self) -> Priority {
        Priority::Sedang
    }
}

/// Definisi cadangan bila data tertanam rusak / ID task lama
/// tidak dikenal: shift tetap bisa jalan, error tetap tercatat.
pub fn fallback_definition() -> IncidentDefinition {
    IncidentDefinition {
        id: "dns_misconfig".to_string(),
        min_rank: "junior_noc".to_string(),
        category: "routine".to_string(),
        action: TaskAction::Config,
        priority: Priority::Sedang,
        base_xp: 20,
        sla_secs: 300.0,
        rep_resolve: 1,
        rep_fail: -2,
        validations: Vec::new(),
        companies: Vec::new(),
        path: "noc".to_string(),
    }
}
