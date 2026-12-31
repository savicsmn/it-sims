//! Uji penyimpanan slot, migrasi v1->v2, dan backup saat file rusak.

use std::fs;
use std::path::PathBuf;

use it_sims::i18n::Lang;
use it_sims::save::migrate::migrate_value;
use it_sims::save::model::{SAVE_VERSION, SaveData};
use it_sims::save::storage::{SlotLoad, list_slots, read_slot, save_slot, slot_path};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("it-sims-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn five_slots_roundtrip_save_and_load() {
    let dir = temp_dir("roundtrip");
    let mut data = SaveData::new_character("Raka", Default::default(), Lang::Id);
    data.xp = 40;
    data.day = 2;
    data.tutorial_done = true;
    save_slot(&dir, 3, &data).expect("simpan slot 3");
    match read_slot(&dir, 3) {
        SlotLoad::Loaded(loaded) => assert_eq!(*loaded, data),
        other => panic!("slot 3 harus termuat, dapat {other:?}"),
    }
    let slots = list_slots(&dir);
    assert_eq!(slots.len(), 5);
    assert!(matches!(slots[0].1, SlotLoad::Empty));
    assert!(matches!(read_slot(&dir, 0), SlotLoad::Broken { .. }));
    assert!(matches!(read_slot(&dir, 6), SlotLoad::Broken { .. }));
    assert!(slot_path(&dir, 5).is_some());
}

#[test]
fn v1_save_migrates_rank_company_and_new_fields() {
    let old = serde_json::json!({
        "save_version": 1,
        "name": "Raka",
        "path": "Noc",
        "company": "ISP Lokal",
        "rank": "Junior NOC",
        "xp": 120,
        "reputation": 70,
        "money": 150000,
        "day": 3
    });
    let migrated = migrate_value(old).expect("migrasi v1");
    assert_eq!(migrated.save_version, SAVE_VERSION);
    assert_eq!(migrated.company, "local_isp");
    assert_eq!(migrated.rank, "junior_noc");
    assert_eq!(migrated.xp, 120);
    assert_eq!(migrated.day, 3);
    assert!(!migrated.tutorial_done);
    assert_eq!(migrated.language, Lang::Id);
}

#[test]
fn broken_json_is_backed_up_not_deleted() {
    let dir = temp_dir("backup");
    let path = slot_path(&dir, 2).unwrap();
    fs::write(&path, b"{ bukan json").unwrap();
    let result = read_slot(&dir, 2);
    match result {
        SlotLoad::Broken {
            backup: Some(backup),
            ..
        } => {
            assert!(backup.exists());
            assert_eq!(fs::read(backup).unwrap(), b"{ bukan json");
        }
        other => panic!("harus broken dengan backup, dapat {other:?}"),
    }
    assert!(path.exists(), "file asli tidak boleh dihapus");
}

#[test]
fn unsupported_version_is_backed_up() {
    let dir = temp_dir("future");
    let path = slot_path(&dir, 1).unwrap();
    fs::write(&path, r#"{"save_version":999,"name":"X"}"#).unwrap();
    match read_slot(&dir, 1) {
        SlotLoad::Broken {
            backup: Some(backup),
            ..
        } => assert!(backup.exists()),
        other => panic!("harus broken dengan backup, dapat {other:?}"),
    }
}
