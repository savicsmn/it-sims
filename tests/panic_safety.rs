//! Regresi audit panic: data rusak/ekstrem tidak boleh
//! mem-force-close game; error tetap tercatat, jalur fallback aman.

use it_sims::config_ui::terminal::run_terminal_command;
use it_sims::devices::DeviceCatalog;
use it_sims::incidents::definitions::definition_or_fallback;
use it_sims::network::model::NetworkState;
use it_sims::save::migrate::migrate_value;
use it_sims::world::merge::parse_merged_mesh;

#[test]
fn katalog_kosong_dan_id_asing_tidak_panic() {
    let catalog = DeviceCatalog {
        devices: Vec::new(),
    };
    assert_eq!(catalog.require("tidak-ada").id, "router-carrier");
    let catalog = DeviceCatalog::load_or_fallback();
    assert!(!catalog.require("tidak-ada").id.is_empty());
}

#[test]
fn definisi_task_asing_jatuh_ke_fallback() {
    assert_eq!(definition_or_fallback("id-rusak").id, "dns_misconfig");
}

#[test]
fn mergedbin_header_overflow_ditolak_tanpa_panic() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"ITSM");
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    assert!(parse_merged_mesh(&bytes).is_err());
    assert!(parse_merged_mesh(&[]).is_err());
    assert!(parse_merged_mesh(b"ITSM").is_err());
}

#[test]
fn save_ekstrem_dijepit_tanpa_overflow() {
    let value = serde_json::json!({
        "save_version": 7,
        "name": "x".repeat(10_000),
        "path": "Noc",
        "company": "local_isp",
        "rank": "junior_noc",
        "xp": u32::MAX,
        "reputation": i32::MAX,
        "money": u32::MAX,
        "day": u32::MAX,
        "task_history": (0..2000).map(|day| serde_json::json!({
            "definition_id": "dns_misconfig", "day": day, "resolved": true
        })).collect::<Vec<_>>(),
        "owned_tools": (0..2000).map(|i| format!("tool-{i}")).collect::<Vec<_>>(),
        "completed_quizzes": [1, 1, 99, 255]
    });
    let data = migrate_value(value).expect("save ekstrem tetap termigrasi");
    assert!(data.name.chars().count() <= 64);
    assert!(data.xp <= 10_000_000);
    assert!(data.money <= 1_000_000_000);
    assert!(data.day <= 100_000);
    assert!(data.task_history.len() <= 500);
    assert!(data.owned_tools.len() <= 128);
    assert_eq!(data.completed_quizzes, vec![1]);
}

#[test]
fn terminal_kosong_dan_unicode_tidak_panic() {
    let state = NetworkState::default_noc_topology();
    assert!(run_terminal_command(&state, "client-1", "").success);
    let _ = run_terminal_command(&state, "client-1", "ping ééé");
    let _ = run_terminal_command(&state, "client-1", "nslookup 日本語.example");
}

#[test]
fn penempatan_rack_nan_dari_save_jatuh_ke_default() {
    let data = it_sims::save::model::SaveData {
        owned_racks: vec!["network".to_string()],
        rack_placements: vec!["network:NaN:inf:NaN".to_string()],
        ..Default::default()
    };
    let placement = it_sims::career::racks::placements(&data)
        .into_iter()
        .next()
        .expect("satu rack");
    assert!(placement.x.is_finite() && placement.z.is_finite() && placement.yaw_deg.is_finite());
}
