//! Uji Milestone 7 (poles pra-rilis, TANPA rilis v1.0): preset grafik
//! final dan auto-turun, suara efek terdaftar/terpicu, tutorial final
//! selesai, About/kredit, cek-merek, checklist rilis, manifest tanpa
//! INTERNET, dan tema UI flat console dipakai layar-layar utama.

use std::path::Path;

use bevy::audio::AudioSource;
use bevy::prelude::*;

use it_sims::audio::{AudioPlugin, SAMPLE_RATE, Sfx, SfxBank, SfxQueue, synth_wav};
use it_sims::i18n::{Lang, Locale};
use it_sims::save::migrate::migrate_value;
use it_sims::settings::{AutoDowngrade, GraphicsPreset, Settings};
use it_sims::tutorial::{TUTORIAL_PAGES, TutorialState};
use it_sims::ui::theme;

fn repo_file(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|err| panic!("{path} harus ada: {err}"))
}

#[test]
fn preset_final_low_medium_high() {
    // Rendah tetap ringan: tanpa bayangan/AA, render 0.75x, 1 lampu.
    assert!(!GraphicsPreset::Low.shadows_enabled());
    assert!(!GraphicsPreset::Low.fxaa_enabled());
    assert_eq!(GraphicsPreset::Low.msaa(), Msaa::Off);
    assert_eq!(GraphicsPreset::Low.render_scale(), 0.50);
    assert_eq!(GraphicsPreset::Low.point_lights(), 0);
    // Sedang: FXAA, bayangan, render 0,85x (target 60 FPS Helio G85).
    assert!(!GraphicsPreset::Medium.fxaa_enabled());
    assert!(!GraphicsPreset::Medium.shadows_enabled());
    assert_eq!(GraphicsPreset::Medium.msaa(), Msaa::Off);
    assert_eq!(GraphicsPreset::Medium.render_scale(), 0.65);
    // Tinggi: MSAA 4x, tanpa FXAA, bayangan penuh.
    assert!(!GraphicsPreset::High.fxaa_enabled());
    assert_eq!(GraphicsPreset::High.msaa(), Msaa::Sample4);
    assert_eq!(GraphicsPreset::High.shadow_map_size(), 2048);
    assert_eq!(GraphicsPreset::High.lowered(), Some(GraphicsPreset::Medium));
    assert_eq!(GraphicsPreset::Medium.lowered(), Some(GraphicsPreset::Low));
    assert_eq!(GraphicsPreset::Low.lowered(), None);
}

fn feed(
    auto: &mut AutoDowngrade,
    preset: GraphicsPreset,
    fps: f32,
    secs: f32,
) -> Option<GraphicsPreset> {
    let delta = 1.0 / fps;
    let frames = (fps * secs) as u32;
    let mut result = None;
    for _ in 0..frames {
        if let Some(lower) = auto.observe(delta, preset, true) {
            result = Some(lower);
        }
    }
    result
}

#[test]
fn auto_downgrade_only_under_sustained_low_fps() {
    // FPS sehat: tidak pernah turun.
    let mut auto = AutoDowngrade::default();
    assert_eq!(feed(&mut auto, GraphicsPreset::High, 60.0, 12.0), None);
    // FPS rendah sesaat (1 jendela) belum cukup.
    let mut auto = AutoDowngrade::default();
    assert_eq!(feed(&mut auto, GraphicsPreset::High, 60.0, 4.0), None);
    assert_eq!(feed(&mut auto, GraphicsPreset::High, 15.0, 2.0), None);
    assert_eq!(feed(&mut auto, GraphicsPreset::High, 60.0, 4.0), None);
    // FPS rendah berkelanjutan: turun satu tingkat.
    let mut auto = AutoDowngrade::default();
    assert_eq!(feed(&mut auto, GraphicsPreset::High, 60.0, 4.0), None);
    assert_eq!(
        feed(&mut auto, GraphicsPreset::High, 15.0, 6.0),
        Some(GraphicsPreset::Medium)
    );
    // Mati / sudah Rendah: tidak turun.
    let mut auto = AutoDowngrade::default();
    for _ in 0..600 {
        assert_eq!(auto.observe(1.0 / 10.0, GraphicsPreset::High, false), None);
        assert_eq!(auto.observe(1.0 / 10.0, GraphicsPreset::Low, true), None);
    }
    // Hitch loading (delta besar) diabaikan.
    let mut auto = AutoDowngrade::default();
    assert_eq!(feed(&mut auto, GraphicsPreset::Medium, 60.0, 4.0), None);
    for _ in 0..20 {
        assert_eq!(auto.observe(2.0, GraphicsPreset::Medium, true), None);
    }
}

#[test]
fn settings_sanitized_clamps_bad_values() {
    let bad = Settings {
        sensitivity: f32::NAN,
        volume: 7.5,
        ..default()
    }
    .sanitized();
    assert_eq!(bad.sensitivity, 1.0);
    assert_eq!(bad.volume, 1.0);
}

#[test]
fn sfx_all_synthesized_as_valid_wav() {
    assert_eq!(Sfx::ALL.len(), 10);
    for sfx in Sfx::ALL {
        let wav = synth_wav(sfx);
        assert_eq!(&wav[0..4], b"RIFF", "{sfx:?}");
        assert_eq!(&wav[8..12], b"WAVE", "{sfx:?}");
        let rate = u32::from_le_bytes(wav[24..28].try_into().unwrap());
        assert_eq!(rate, SAMPLE_RATE, "{sfx:?}");
        let (_, _, secs, _) = sfx.spec();
        let expected = 44 + (SAMPLE_RATE as f32 * secs) as usize * 2;
        assert_eq!(wav.len(), expected, "{sfx:?}");
        // Ada sinyal bukan senyap.
        assert!(wav[44..].iter().any(|b| *b != 0), "{sfx:?}");
    }
    // Deterministik.
    assert_eq!(synth_wav(Sfx::Alert), synth_wav(Sfx::Alert));
}

#[test]
fn sfx_registered_and_queue_triggers() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.init_resource::<Assets<AudioSource>>();
    app.insert_resource(Settings::default());
    app.add_plugins(AudioPlugin);
    app.update();
    let bank = app.world().resource::<SfxBank>();
    assert_eq!(bank.registered(), Sfx::ALL.len());
    for sfx in Sfx::ALL {
        assert!(bank.get(sfx).is_some(), "{sfx:?} terdaftar");
    }
    // Antrean terpicu lalu terkuras sistem pemutar (volume > 0).
    app.world_mut()
        .resource_mut::<SfxQueue>()
        .push(Sfx::Success);
    app.update();
    assert!(app.world().resource::<SfxQueue>().is_empty());
    // Volume 0: antrean dibuang tanpa bunyi.
    app.world_mut().resource_mut::<Settings>().volume = 0.0;
    app.world_mut().resource_mut::<SfxQueue>().push(Sfx::Click);
    app.update();
    assert!(app.world().resource::<SfxQueue>().is_empty());
}

#[test]
fn tutorial_final_completable_in_both_languages() {
    assert_eq!(TUTORIAL_PAGES, 7);
    for lang in [Lang::Id, Lang::En] {
        let locale = Locale::new(lang);
        let mut tutorial = TutorialState::default();
        let mut steps = 0;
        loop {
            assert_ne!(locale.t(tutorial.title_key()), tutorial.title_key());
            assert_ne!(locale.t(tutorial.body_key()), tutorial.body_key());
            steps += 1;
            if tutorial.advance() {
                break;
            }
            assert!(steps <= TUTORIAL_PAGES);
        }
        assert_eq!(steps, TUTORIAL_PAGES);
        assert!(tutorial.is_last());
    }
}

#[test]
fn about_credits_trademark_and_release_checklist_exist() {
    for lang in [Lang::Id, Lang::En] {
        let locale = Locale::new(lang);
        for key in [
            "menu.about",
            "about.title",
            "about.version",
            "about.body",
            "about.credits.title",
            "about.credits.body",
            "about.tech.body",
            "about.trademark",
        ] {
            assert_ne!(locale.t(key), key, "{key} {lang:?}");
        }
    }
    let cek = repo_file("docs/cek-merek.md");
    assert!(cek.contains("BELUM DICEK"), "cek merek jujur belum dicek");
    assert!(cek.contains("Milestone 7"));
    let checklist = repo_file("docs/checklist-rilis.md");
    assert!(checklist.contains("BELUM DIJALANKAN"));
    assert!(checklist.contains("keystore"));
    assert!(checklist.contains("belum rilis v1.0"));
    // Menu utama benar-benar membuka About.
    let menus = repo_file("src/ui/menus.rs");
    assert!(menus.contains("spawn_about"));
    assert!(menus.contains("UiAction::GoAbout"));
}

#[test]
fn android_manifest_has_no_internet_permission() {
    let manifest = repo_file("android/app/src/main/AndroidManifest.xml");
    assert!(!manifest.contains("android.permission.INTERNET"));
    assert!(!manifest.contains("uses-permission"));
}

#[test]
fn theme_flat_console_used_by_main_screens() {
    // Token tema: sudut kecil, target sentuh besar, font minimum.
    const { assert!(theme::RADIUS <= 4.0) }
    const { assert!(theme::TOUCH_MIN >= 52.0) }
    const { assert!(theme::FONT_MIN >= 12.0) }
    const { assert!(theme::SAFE_INSET >= 16.0) }
    // Semua layar utama memakai tema bersama (bukan gaya sendiri-sendiri).
    for (file, needles) in [
        (
            "src/ui/menus.rs",
            &[
                "spawn_grid_backdrop",
                "spawn_console_header",
                "button_primary",
            ][..],
        ),
        ("src/ui/hud.rs", &["led_dot", "InteractButton"][..]),
        (
            "src/ui/dialogs.rs",
            &["spawn_grid_backdrop", "button_primary"][..],
        ),
        (
            "src/ui/education_screens.rs",
            &["led_dot", "theme::OVERLAY"][..],
        ),
        (
            "src/ui/company_screens.rs",
            &["led_dot", "theme::OVERLAY"][..],
        ),
        (
            "src/config_ui/dashboard.rs",
            &["led_dot", "theme::OVERLAY"][..],
        ),
        (
            "src/config_ui/terminal.rs",
            &["led_dot", "theme::OVERLAY"][..],
        ),
        (
            "src/config_ui/forms.rs",
            &["spawn_status_row", "theme::OVERLAY"][..],
        ),
        (
            "src/tutorial/mod.rs",
            &["TutorialDot", "theme::OVERLAY"][..],
        ),
    ] {
        let src = repo_file(file);
        for needle in needles {
            assert!(src.contains(needle), "{file} memakai {needle}");
        }
        // Tidak ada radius membulat besar / overlay kaca ad-hoc tersisa.
        assert!(!src.contains("BorderRadius::all(px(10))"), "{file}");
        assert!(!src.contains("BorderRadius::all(px(12))"), "{file}");
    }
}

#[test]
fn save_migration_clamps_bad_values_without_losing_progress() {
    let value = serde_json::json!({
        "save_version": 5,
        "name": "Uji",
        "path": "Noc",
        "company": "local_isp",
        "rank": "junior_noc",
        "xp": 1234,
        "reputation": 999,
        "money": 5000,
        "day": 0,
        "salary_permille": 99999
    });
    let data = migrate_value(value).expect("migrasi v5");
    assert_eq!(data.xp, 1234);
    assert_eq!(data.money, 5000);
    assert_eq!(data.reputation, 100);
    assert_eq!(data.day, 1);
    assert_eq!(data.salary_permille, 5000);
}

#[test]
fn no_release_artifacts_in_repo() {
    // M7 tanpa rilis: tidak ada keystore/APK release di repo.
    for path in ["release.keystore", "keystore.jks", "app-release.apk"] {
        assert!(
            !Path::new(env!("CARGO_MANIFEST_DIR")).join(path).exists(),
            "{path} tidak boleh ada"
        );
    }
    let cargo = repo_file("Cargo.toml");
    assert!(!cargo.contains("version = \"1.0.0\""), "versi belum 1.0.0");
}

#[test]
fn refresh_value_labels_system_initializes_without_query_conflict() {
    // Regresi crash startup B0001 yang ditemukan saat render screenshot M7:
    // query teks di refresh_value_labels harus saling disjoint.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.init_resource::<Locale>();
    app.init_resource::<Settings>();
    app.init_resource::<it_sims::ui::menus::NewCharacter>();
    app.init_resource::<it_sims::ui::menus::NewCharacterError>();
    app.add_systems(Update, it_sims::ui::menus::refresh_value_labels);
    app.update();
    app.update();
}
