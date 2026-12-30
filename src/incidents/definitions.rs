//! Definisi insiden Milestone 1: satu insiden DNS salah.
//!
//! Definisi berbasis data RON + generator ter-seed menyusul Milestone 3;
//! kunci i18n dan angka SLA/XP sudah dipisahkan di sini sejak awal.

/// Jenis insiden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IncidentKind {
    DnsMisconfig,
}

impl IncidentKind {
    pub const fn id(self) -> &'static str {
        match self {
            Self::DnsMisconfig => "dns_misconfig",
        }
    }

    pub const fn title_key(self) -> &'static str {
        match self {
            Self::DnsMisconfig => "incident.dns.title",
        }
    }

    pub const fn summary_key(self) -> &'static str {
        match self {
            Self::DnsMisconfig => "incident.dns.summary",
        }
    }

    /// Batas waktu SLA dalam detik nyata (1 detik nyata = 1 menit game).
    pub const fn sla_secs(self) -> f32 {
        match self {
            Self::DnsMisconfig => 240.0,
        }
    }

    /// XP dasar insiden.
    pub const fn base_xp(self) -> u32 {
        match self {
            Self::DnsMisconfig => crate::career::xp::DNS_INCIDENT_XP,
        }
    }

    pub const fn priority(self) -> Priority {
        match self {
            Self::DnsMisconfig => Priority::Sedang,
        }
    }
}

/// Prioritas alert untuk warna dan urutan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Rendah,
    Sedang,
    Tinggi,
}
