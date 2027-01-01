//! Uji aset luar (tangan PSX, PC/printer Vinish), kabel spline,
//! interaksi perangkat ruang server, dan pintu ruang NOC/server.

use std::path::Path;

use bevy::prelude::*;

use it_sims::player::interact::{DeviceTarget, NOC_TARGETS, OFFICE_TARGETS, pick_target};
use it_sims::world::cable::{cable_control_points, cable_tube_mesh, catmull_rom_points};
use it_sims::world::noc_room::{DOOR_Z_MAX, DOOR_Z_MIN, PARTITION_X, room_colliders};

#[test]
fn external_assets_exist_with_license_file() {
    for name in [
        "tangan-psx.glb",
        "pc-kantor-vinish.glb",
        "printer-laser-vinish.glb",
        "LISENSI-ASET-LUAR.md",
    ] {
        let path = Path::new("assets/models").join(name);
        assert!(path.exists(), "aset hilang: {}", path.display());
        assert!(
            std::fs::metadata(&path).unwrap().len() > 500,
            "aset terlalu kecil: {}",
            path.display()
        );
    }
    let license = std::fs::read_to_string("assets/models/LISENSI-ASET-LUAR.md").unwrap();
    assert!(license.contains("CC0"), "lisensi tangan harus tercatat");
    assert!(
        license.contains("CC BY 4.0"),
        "lisensi Vinish harus tercatat"
    );
    assert!(license.contains("Vinish.dev"), "kredit Vinish wajib");
}

#[test]
fn cable_spline_endpoints_and_sag() {
    let a = Vec3::new(2.1, 1.62, -2.24);
    let b = Vec3::new(2.1, 1.98, -2.40);
    let control = cable_control_points(a, b, 0.10);
    let points = catmull_rom_points(&control, 24);
    assert_eq!(points.len(), 25);
    assert!(points[0].distance(a) < 1e-5, "ujung A terkunci port");
    assert!(points[24].distance(b) < 1e-5, "ujung B terkunci port");
    let mid = points[12];
    assert!(
        mid.y < a.y.lerp(b.y, 0.5),
        "tengah kabel melorot di bawah garis lurus"
    );
    let mesh = cable_tube_mesh(&points, 0.008, 6);
    let positions = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .expect("tube punya posisi");
    assert_eq!(positions.len(), 25 * 6);
    // 24 ruas x 6 sisi x 2 segitiga, ringan.
    assert_eq!(mesh.indices().map(|i| i.len()), Some(24 * 6 * 6));
}

#[test]
fn server_room_devices_are_interactive_targets() {
    // Berdiri di ruang server menghadap rak (yaw 0 = hadap -z).
    let eye = Vec3::new(2.30, 1.65, -1.20);
    let target = pick_target(eye, 0.0, &NOC_TARGETS);
    assert!(
        matches!(
            target,
            Some(DeviceTarget::RackServer | DeviceTarget::Switch | DeviceTarget::PatchPanel)
        ),
        "perangkat rak harus bisa diinteraksi, dapat {target:?}"
    );
    // Perangkat fisik di ruang server (x > partisi); monitor aplikasi
    // di meja ruang NOC (x < partisi).
    for (target, center) in NOC_TARGETS {
        if target == DeviceTarget::Monitor {
            assert!(center.x < PARTITION_X, "monitor harus di ruang NOC");
        } else {
            assert!(
                center.x > PARTITION_X,
                "{target:?} harus di ruang server, x={}",
                center.x
            );
        }
        assert!(
            target.prompt_key().starts_with("hud.prompt."),
            "{target:?} tanpa kunci prompt"
        );
    }
    // Router membuka form, perangkat lain mini-game relevan.
    assert_eq!(DeviceTarget::Router.minigame(), None);
    assert_eq!(DeviceTarget::Olt.minigame(), Some(0));
    assert_eq!(DeviceTarget::Switch.minigame(), Some(1));
    assert_eq!(DeviceTarget::UpsPdu.minigame(), Some(3));
    // Jauh dari perangkat: tidak ada target.
    assert_eq!(
        pick_target(Vec3::new(-3.0, 1.65, 2.5), 0.0, &NOC_TARGETS),
        None
    );
}

#[test]
fn door_between_noc_and_server_rooms_is_walkable() {
    let colliders = room_colliders();
    let radius = 0.28;
    // Tengah pintu bebas collider.
    let door_center = Vec2::new(PARTITION_X, (DOOR_Z_MIN + DOOR_Z_MAX) / 2.0);
    assert!(
        !colliders
            .iter()
            .any(|c| c.intersects_circle(door_center, radius)),
        "pintu harus bisa dilewati"
    );
    // Partisi di luar pintu menghalangi.
    for z in [-2.0, -0.5, 2.2, 3.0] {
        let point = Vec2::new(PARTITION_X, z);
        assert!(
            colliders.iter().any(|c| c.intersects_circle(point, radius)),
            "partisi z={z} harus menghalangi"
        );
    }
    // Jalur lurus ruang NOC -> pintu -> ruang server bebas collider
    // (langkah 0,1 m sepanjang z tengah pintu).
    let z = (DOOR_Z_MIN + DOOR_Z_MAX) / 2.0;
    let mut x = -1.5;
    while x <= 3.0 {
        let point = Vec2::new(x, z);
        assert!(
            !colliders.iter().any(|c| c.intersects_circle(point, radius)),
            "jalur antar ruangan terhalang di x={x}"
        );
        x += 0.1;
    }
}

#[test]
fn prompt_interaksi_mobile_tanpa_keyboard() {
    // Mobile game: tidak ada instruksi "Tekan E/Press E" di teks UI,
    // prompt adalah tombol sentuh berlabel perangkat.
    for file in ["assets/i18n/id.json", "assets/i18n/en.json"] {
        let text = std::fs::read_to_string(file).unwrap();
        assert!(!text.contains("Tekan E"), "{file} masih menyebut Tekan E");
        assert!(!text.contains("Press E"), "{file} masih menyebut Press E");
        assert!(
            !text.contains("hud.prompt.desktop"),
            "{file} masih punya kunci prompt desktop"
        );
    }
    let hud = std::fs::read_to_string("src/ui/hud.rs").unwrap();
    assert!(
        hud.contains("InteractButton"),
        "prompt harus tombol sentuh InteractButton"
    );
    assert!(
        hud.contains("min_height: px(64)"),
        "target sentuh prompt minimal 52px"
    );
    assert!(
        hud.contains("interaction.target.is_some()"),
        "tombol hanya tampil saat target dalam jangkauan"
    );
    // Aksi tombol yang sama menangani semua perangkat, bukan router saja.
    let dialogs = std::fs::read_to_string("src/ui/dialogs.rs").unwrap();
    assert!(dialogs.contains("target.minigame()"));
    assert_eq!(DeviceTarget::RackServer.minigame(), Some(1));
    assert_eq!(DeviceTarget::Olt.minigame(), Some(0));
    assert_eq!(DeviceTarget::OfficePrinter.minigame(), Some(2));
}

#[test]
fn device_apps_open_from_monitor_not_hud() {
    // Berdiri di depan meja NOC menghadap monitor (yaw 0 = hadap -z).
    let eye = Vec3::new(-1.50, 1.65, 0.40);
    assert_eq!(
        pick_target(eye, 0.0, &NOC_TARGETS),
        Some(DeviceTarget::Monitor),
        "monitor meja NOC harus jadi target interaksi"
    );
    assert_eq!(DeviceTarget::Monitor.minigame(), None);
    assert_eq!(DeviceTarget::Monitor.prompt_key(), "hud.prompt.monitor");
    // Kantor: monitor meja IT juga target.
    assert!(
        OFFICE_TARGETS
            .iter()
            .any(|(target, _)| *target == DeviceTarget::Monitor),
        "monitor meja IT kantor harus ada"
    );
    // Tidak ada tombol Perangkat/Peta generik di HUD.
    let hud = std::fs::read_to_string("src/ui/hud.rs").unwrap();
    assert!(
        !hud.contains("DeviceOpen"),
        "tombol Perangkat HUD harus hilang"
    );
    assert!(
        !hud.contains("UiAction::OpenMap"),
        "tombol Peta HUD harus hilang"
    );
    // Launcher monitor: ikon aplikasi perangkat + terminal + Store.
    // Tanpa ikon Dashboard/Peta, Atur Ruangan, menu Mulai, status
    // offline; taskbar aplikasi berjalan + jam biasa 24 jam.
    // Atur ruangan pindah ke Store.
    let device_ui = std::fs::read_to_string("src/device_ui/mod.rs").unwrap();
    assert!(device_ui.contains("spawn_monitor_launcher"));
    assert!(device_ui.contains("monitor.terminal"));
    assert!(device_ui.contains("monitor.store"));
    for needle in ["desktop_icon", "NOCView 24", "real_clock_24h"] {
        assert!(
            device_ui.contains(needle),
            "desktop monitor kurang {needle}"
        );
    }
    for banned in ["monitor.dashboard", "monitor.offline", "monitor.start"] {
        assert!(
            !device_ui.contains(banned),
            "desktop monitor masih ada {banned}"
        );
    }
}

#[test]
fn rack_progression_store_and_move_slots() {
    use it_sims::career::racks::{BuyRackResult, buy_rack, ensure_starting_racks, move_rack};
    use it_sims::save::model::SaveData;
    let mut data = SaveData::default();
    ensure_starting_racks(&mut data);
    assert_eq!(
        data.owned_racks,
        vec!["network".to_string()],
        "awal karier 1 rack"
    );
    assert_eq!(data.rack_slots.len(), 6);
    assert_eq!(data.rack_slots[0], "network");
    // Junior belum boleh rack OLT (syarat Engineer), uang cukup pun ditolak.
    data.money = 10_000_000;
    assert_eq!(buy_rack(&mut data, "olt"), BuyRackResult::RankTooLow);
    data.rank = "engineer_noc".to_string();
    assert_eq!(buy_rack(&mut data, "olt"), BuyRackResult::Bought);
    assert_eq!(data.money, 6_000_000);
    assert!(data.rack_slots.contains(&"olt".to_string()));
    assert_eq!(buy_rack(&mut data, "olt"), BuyRackResult::AlreadyOwned);
    // Geser ke slot kosong dan tukar posisi slot terisi.
    let olt_slot = data.rack_slots.iter().position(|s| s == "olt").unwrap();
    assert!(move_rack(&mut data, olt_slot, 5));
    assert_eq!(data.rack_slots[5], "olt");
    assert!(move_rack(&mut data, 5, 0));
    assert_eq!(data.rack_slots[0], "olt");
    assert_eq!(data.rack_slots[5], "network");
    // Perusahaan besar mulai rack lebih banyak.
    let mut big = SaveData {
        company: "carrier_big".to_string(),
        owned_racks: vec![],
        rack_slots: vec![],
        ..Default::default()
    };
    ensure_starting_racks(&mut big);
    assert_eq!(big.owned_racks.len(), 3);
}

#[test]
fn rack_free_placement_validated_and_saved() {
    use it_sims::career::racks::{RackPlacement, placement_of, set_placement};
    use it_sims::save::model::SaveData;
    let mut data = SaveData::default();
    // Posisi bebas di tengah ruang server + putar arah: valid.
    assert!(set_placement(
        &mut data,
        RackPlacement {
            id: "network".into(),
            x: 3.0,
            z: 0.5,
            yaw_deg: 90.0
        }
    ));
    let place = placement_of(&data, "network").unwrap();
    assert_eq!((place.x, place.z, place.yaw_deg), (3.0, 0.5, 90.0));
    // Keluar ruangan dan menutup pintu ditolak.
    assert!(!set_placement(
        &mut data,
        RackPlacement {
            id: "network".into(),
            x: 0.5,
            z: 0.5,
            yaw_deg: 0.0
        }
    ));
    assert!(!set_placement(
        &mut data,
        RackPlacement {
            id: "network".into(),
            x: 1.7,
            z: 0.8,
            yaw_deg: 0.0
        }
    ));
    // Rack belum terbeli tidak bisa ditempatkan.
    assert!(!set_placement(
        &mut data,
        RackPlacement {
            id: "olt".into(),
            x: 3.0,
            z: 1.8,
            yaw_deg: 0.0
        }
    ));
}

#[test]
fn ikon_desktop_monitor_ada_semua() {
    for name in [
        "makrobox",
        "tepiomada",
        "wahwei-olt",
        "zetia-olt",
        "fokushis-olt",
        "esgeku-olt",
        "terminal",
        "store",
        "krom",
    ] {
        let path = format!("assets/icons/{name}.png");
        let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("ikon hilang: {path}"));
        assert!(bytes.starts_with(b"\x89PNG"), "bukan PNG: {path}");
        assert!(bytes.len() > 5_000, "ikon terlalu kecil/kosong: {path}");
    }
}
