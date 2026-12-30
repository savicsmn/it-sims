//! Uji katalog 58 perangkat dan ketersediaan file glTF-nya.

use std::collections::HashSet;
use std::path::Path;

use it_sims::devices::catalog::DeviceCatalog;

#[test]
fn catalog_has_58_unique_devices() {
    let catalog = DeviceCatalog::embedded().expect("devices.ron valid");
    assert_eq!(catalog.len(), 58);
    let ids: HashSet<&str> = catalog.devices.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids.len(), 58, "id perangkat harus unik");
    for spec in &catalog.devices {
        assert!(!spec.brand.is_empty(), "{} tanpa merek", spec.id);
        assert!(!spec.model.is_empty(), "{} tanpa model", spec.id);
        assert!(
            !spec.features.is_empty()
                || matches!(
                    spec.category.as_str(),
                    "support" | "room" | "cable" | "fiber"
                ),
            "fitur {} kosong",
            spec.id
        );
    }
}

#[test]
fn every_catalog_entry_has_gltf_asset() {
    let catalog = DeviceCatalog::embedded().expect("devices.ron valid");
    for spec in &catalog.devices {
        let path = Path::new("assets/models").join(format!("{}.gltf", spec.id));
        assert!(
            path.exists(),
            "aset hilang untuk {}: {}",
            spec.id,
            path.display()
        );
    }
}

#[test]
fn key_room_devices_exist_in_catalog() {
    let catalog = DeviceCatalog::embedded().expect("devices.ron valid");
    for id in [
        "router-carrier",
        "switch-kantor",
        "olt-carrier",
        "server-rackmount",
        "ups-rackmount",
        "patch-panel",
        "pdu-rack",
        "meja-noc",
        "kursi-noc",
        "layar-dashboard",
        "laptop-config",
    ] {
        assert!(catalog.get(id).is_some(), "perangkat {id} hilang");
    }
}
