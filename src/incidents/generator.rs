//! Generator task harian deterministik.
//!
//! Milestone 1: satu insiden DNS dengan variasi alamat DNS salah menurut hari.
//! Generator penuh ter-seed hash(slot, hari, perusahaan) menyusul Milestone 3.

use super::ActiveIncident;
use super::definitions::IncidentKind;
use crate::network::model::wrong_dns_for_day;

/// Insiden yang aktif di awal shift untuk hari tertentu.
pub fn incident_for_day(_day: u32) -> ActiveIncident {
    ActiveIncident::begin(
        IncidentKind::DnsMisconfig,
        IncidentKind::DnsMisconfig.sla_secs(),
    )
}

/// Alamat DNS salah yang dipakai hari ini; dipakai saat menyiapkan router.
pub fn faulty_dns_for_day(day: u32) -> std::net::Ipv4Addr {
    wrong_dns_for_day(day)
}
