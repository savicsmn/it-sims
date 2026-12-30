//! Perusahaan fiktif dan fitur pindah perusahaan.
//!
//! Milestone 1: satu perusahaan generik `local_isp`. Tiga perusahaan dengan
//! skala/topologi berbeda dan fitur resign/lamar dikerjakan M5.

/// ID perusahaan awal untuk karakter baru.
pub const DEFAULT_COMPANY: &str = "local_isp";

/// Kunci i18n nama perusahaan.
pub fn display_key(company_id: &str) -> String {
    format!("company.{company_id}")
}
