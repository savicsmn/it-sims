//! Migrasi versi save. Save lama tidak boleh rusak diam-diam.

use serde_json::Value;

use super::model::{SAVE_VERSION, SaveData};

/// Kegagalan migrasi save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrateError {
    /// Versi save lebih baru dari yang dikenal aplikasi, atau tidak didukung.
    UnsupportedVersion(u32),
    /// Isi JSON tidak sesuai format save.
    InvalidFormat(String),
}

/// Naikkan save versi lama ke versi terbaru.
///
/// Saat ini hanya versi 1 yang ada; versi lain ditolak dengan error agar
/// pemanggil bisa membuat backup file lama dan memberi pesan ke pemain.
pub fn migrate_value(value: Value) -> Result<SaveData, MigrateError> {
    let version = value
        .get("save_version")
        .and_then(Value::as_u64)
        .ok_or_else(|| MigrateError::InvalidFormat("field save_version tidak ada".to_string()))?
        as u32;

    if version != SAVE_VERSION {
        return Err(MigrateError::UnsupportedVersion(version));
    }

    serde_json::from_value(value).map_err(|err| MigrateError::InvalidFormat(err.to_string()))
}
