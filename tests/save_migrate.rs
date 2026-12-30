//! Uji fondasi save berversi untuk Milestone 0.
//! Implementasi penuh (slot ganda, backup, migrasi versi lama) menyusul M1.

use it_sims::save::migrate::{MigrateError, migrate_value};
use it_sims::save::model::{CareerPath, SAVE_VERSION, SaveData};

#[test]
fn save_default_uses_current_version() {
    let data = SaveData::default();
    assert_eq!(data.save_version, SAVE_VERSION);
    assert_eq!(data.path, CareerPath::Noc);
    assert_eq!(data.reputation, 70);
}

#[test]
fn save_roundtrip_json_preserves_fields() {
    let data = SaveData {
        name: "Rexxaa".to_string(),
        xp: 120,
        day: 3,
        ..SaveData::default()
    };
    let json = serde_json::to_string(&data).expect("serialize save");
    let value: serde_json::Value = serde_json::from_str(&json).expect("parse save");

    let migrated = migrate_value(value).expect("migrate versi saat ini");
    assert_eq!(migrated, data);
}

#[test]
fn unsupported_future_version_is_rejected_not_silently_dropped() {
    let mut value = serde_json::to_value(SaveData::default()).expect("to value");
    value["save_version"] = serde_json::json!(SAVE_VERSION + 1);

    assert_eq!(
        migrate_value(value),
        Err(MigrateError::UnsupportedVersion(SAVE_VERSION + 1))
    );
}

#[test]
fn missing_version_is_invalid_format() {
    let value = serde_json::json!({ "name": "tanpa versi" });
    assert!(matches!(
        migrate_value(value),
        Err(MigrateError::InvalidFormat(_))
    ));
}
