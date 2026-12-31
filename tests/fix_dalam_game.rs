//! Fix dalam game: rangkaian tangan, kabel seret jari, variasi visual
//! perusahaan, suara efek + mute, kredit aset luar tidak di About.

use bevy::prelude::*;

use it_sims::audio::Sfx;
use it_sims::minigames::drag::{CableDrag, DRAG_PORT, DRAG_START, DragRelease};
use it_sims::player::hands::{HAND_SEQUENCE_SECS, HandPhase, hand_sequence_pose};
use it_sims::settings::Settings;
use it_sims::world::company_visual::{COMPANY_VISUALS, visual_for};

#[test]
fn hand_sequence_reach_grab_plug_release() {
    let (_, grab, phase) = hand_sequence_pose(0.15);
    assert_eq!(phase, HandPhase::Reach);
    assert!(!grab);
    let (reach, grab, phase) = hand_sequence_pose(0.40);
    assert_eq!(phase, HandPhase::Grab);
    assert!(grab);
    let (plug, grab, phase) = hand_sequence_pose(0.80);
    assert_eq!(phase, HandPhase::Plug);
    assert!(grab);
    assert!(plug.z < reach.z, "colok mendorong tangan lebih jauh");
    let (release, grab, phase) = hand_sequence_pose(1.05);
    assert_eq!(phase, HandPhase::Release);
    assert!(!grab);
    assert!(release.z > plug.z, "lepas menarik tangan kembali");
    let (idle, _, phase) = hand_sequence_pose(HAND_SEQUENCE_SECS + 0.1);
    assert_eq!(phase, HandPhase::Idle);
    assert_eq!(idle, Vec3::ZERO);
}

#[test]
fn cable_drag_lock_and_return() {
    let mut drag = CableDrag::default();
    // Sentuh jauh dari konektor tidak memegang.
    assert!(!drag.grab(Vec2::new(0.9, 0.1)));
    // Pegang, seret bebas, lepas salah tempat kembali awal.
    assert!(drag.grab(DRAG_START));
    drag.drag_to(Vec2::new(0.5, 0.4));
    assert_eq!(drag.release(), DragRelease::Returned);
    assert_eq!(drag.pos, DRAG_START);
    assert!(!drag.locked);
    // Pegang lagi, lepas di port terkunci.
    assert!(drag.grab(DRAG_START));
    drag.drag_to(DRAG_PORT + Vec2::new(0.02, -0.01));
    assert_eq!(drag.release(), DragRelease::Locked);
    assert_eq!(drag.pos, DRAG_PORT);
    assert!(drag.locked);
    // Spline ujung persis jangkar dan konektor, tengah melorot.
    let points = drag.spline_points(12);
    assert_eq!(points.len(), 12);
    assert_eq!(points[11], DRAG_PORT);
    assert!(points[6].y > DRAG_PORT.y, "tengah kabel melorot");
    // UI seret terhubung ke langkah mini-game fiber/kabel.
    let edu = std::fs::read_to_string("src/ui/education_screens.rs").unwrap();
    assert!(edu.contains("read_cable_drag"));
    assert!(edu.contains("DragRelease::Locked"));
    assert!(edu.contains("UiAction::MinigameStep(correct_step)"));
}

#[test]
fn company_visuals_differ_per_company() {
    assert_eq!(COMPANY_VISUALS.len(), 6);
    let noc: Vec<_> = COMPANY_VISUALS
        .iter()
        .filter(|v| v.company_id.contains("isp") || v.company_id == "carrier_big")
        .collect();
    assert_eq!(noc.len(), 3);
    // Aksen, rack tambahan, offset, dan perangkat dominan beda semua.
    for (i, a) in noc.iter().enumerate() {
        for b in noc.iter().skip(i + 1) {
            assert_ne!(a.accent, b.accent);
            assert_ne!(a.extra_racks, b.extra_racks);
            assert_ne!(a.device_id, b.device_id);
        }
    }
    assert_eq!(visual_for("carrier_big").unwrap().sign, "Junipir");
    assert_eq!(visual_for("kantor_besar").unwrap().sign, "Siska");
    assert!(visual_for("tidak_ada").is_none());
}

#[test]
fn sfx_wired_and_mute_works() {
    assert_eq!(Sfx::ALL.len(), 10);
    let audio = std::fs::read_to_string("src/audio/mod.rs").unwrap();
    for name in [
        "Click",
        "Confirm",
        "Back",
        "Alert",
        "Success",
        "Fail",
        "ConfigOk",
        "ConfigError",
        "Xp",
        "Save",
    ] {
        assert!(
            audio.contains(&format!("queue.push(Sfx::{name})")),
            "efek {name} belum terhubung kejadian game"
        );
    }
    let mut settings = Settings::default();
    assert!(settings.effective_volume() > 0.0);
    settings.muted = true;
    assert_eq!(settings.effective_volume(), 0.0);
    settings.bump_volume(0.1);
    assert!(!settings.muted, "naikkan volume membuka mute");
    let menus = std::fs::read_to_string("src/ui/menus.rs").unwrap();
    assert!(menus.contains("SettingsMuteToggle"));
    assert!(menus.contains("settings.mute"));
}

#[test]
fn external_asset_credits_not_in_about() {
    let menus = std::fs::read_to_string("src/ui/menus.rs").unwrap();
    assert!(!menus.contains("credits.vinish"));
    assert!(!menus.contains("credits.hands"));
    for file in ["assets/i18n/id.json", "assets/i18n/en.json"] {
        let text = std::fs::read_to_string(file).unwrap();
        assert!(!text.contains("Vinish"), "{file} masih menyebut Vinish");
        assert!(
            !text.contains("Drillimpact"),
            "{file} masih menyebut Drillimpact"
        );
    }
    // Kredit CC BY tetap wajib di file lisensi repo.
    let license = std::fs::read_to_string("assets/models/LISENSI-ASET-LUAR.md").unwrap();
    assert!(license.contains("Vinish.dev"));
    assert!(license.contains("CC BY 4.0"));
    assert!(license.contains("Drillimpact"));
}

#[test]
fn render_halus_msaa_anisotropic() {
    use it_sims::settings::GraphicsPreset;
    assert_eq!(GraphicsPreset::Low.msaa(), Msaa::Off);
    assert_eq!(GraphicsPreset::Medium.msaa(), Msaa::Sample4);
    assert_eq!(GraphicsPreset::High.msaa(), Msaa::Sample4);
    assert_eq!(GraphicsPreset::Medium.anisotropy(), 8);
    let lib = std::fs::read_to_string("src/lib.rs").unwrap();
    assert!(lib.contains("anisotropy_clamp: 8"));
}

#[test]
fn occlusion_antar_ruangan_anti_pop_in() {
    use it_sims::world::{PlayerZone, occlusion_visible, player_zone};
    assert_eq!(player_zone(-2.0), PlayerZone::NocRoom);
    assert_eq!(player_zone(1.0), PlayerZone::Doorway);
    assert_eq!(player_zone(3.0), PlayerZone::ServerRoom);
    // Di ruang NOC: rack server disembunyikan, meja NOC tampil.
    assert!(!occlusion_visible(PlayerZone::NocRoom, 2.30));
    assert!(occlusion_visible(PlayerZone::NocRoom, -1.50));
    // Di ruang server: sebaliknya.
    assert!(occlusion_visible(PlayerZone::ServerRoom, 2.30));
    assert!(!occlusion_visible(PlayerZone::ServerRoom, -1.50));
    // Dekat pintu dua-duanya tampil, tidak pop-in.
    assert!(occlusion_visible(PlayerZone::Doorway, 2.30));
    assert!(occlusion_visible(PlayerZone::Doorway, -1.50));
    // Partisi tengah selalu tampil.
    assert!(occlusion_visible(PlayerZone::NocRoom, 1.0));
    assert!(occlusion_visible(PlayerZone::ServerRoom, 1.0));
}

#[test]
fn enam_rack_beda_tipe_dan_isi() {
    use it_sims::world::racks::SERVER_RACKS;
    assert_eq!(SERVER_RACKS.len(), 6);
    let kinds: Vec<_> = SERVER_RACKS.iter().map(|r| r.kind).collect();
    for expected in [
        "switch/router",
        "olt/gpon",
        "server",
        "patch panel/fiber",
        "ups/pdu",
        "kosong/cadangan",
    ] {
        assert!(kinds.contains(&expected), "rack {expected} hilang");
    }
    // Label, aksen, dan isi beda semua (bukan copy-paste).
    for (i, a) in SERVER_RACKS.iter().enumerate() {
        for b in SERVER_RACKS.iter().skip(i + 1) {
            assert_ne!(a.label, b.label);
            assert_ne!(a.accent, b.accent);
            assert_ne!(a.contents, b.contents);
        }
    }
    // Lorong depan rack belakang bebas collider.
    let colliders = it_sims::world::noc_room::room_colliders();
    for x in [1.5, 2.42, 3.34, 3.80] {
        let point = Vec2::new(x, -1.40);
        assert!(
            !colliders.iter().any(|c| c.intersects_circle(point, 0.28)),
            "lorong rack x={x} terhalang"
        );
    }
}
