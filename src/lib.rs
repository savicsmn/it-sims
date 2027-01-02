//! IT SIMS — pustaka logika permainan.
//!
//! Modul di sini mengikuti struktur folder SPESIFIKASI-AI.md Bagian 4.
//! `network/` wajib murni logika (tanpa ketergantungan Bevy UI) agar bisa diuji.

pub mod audio;
pub mod career;
pub mod config_ui;
pub mod device_ui;
pub mod devices;
pub mod education;
pub mod i18n;
pub mod incidents;
pub mod live_network;
pub mod minigames;
pub mod network;
pub mod player;
pub mod save;
pub mod settings;
pub mod shift;
pub mod states;
pub mod tutorial;
pub mod ui;
pub mod world;

use bevy::log::{Level, LogPlugin};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{InstanceFlags, RenderCreation, WgpuSettings};
use bevy::window::WindowResolution;

use devices::DevicesPlugin;
use i18n::I18nPlugin;
use incidents::IncidentsPlugin;
use live_network::LiveNetworkPlugin;
use player::PlayerPlugin;
use save::SavePlugin;
use settings::SettingsPlugin;
use shift::ShiftPlugin;
use states::GameState;
use tutorial::TutorialPlugin;
use ui::UiPlugin;
use ui::dialogs::DialogsPlugin;
use world::WorldPlugin;

/// Konfigurasi wgpu Android paling aman untuk startup.
///
/// Versi sebelumnya yang berhasil dibuka di Oppo A58 memakai
/// backend Vulkan dan limit/fitur asli adapter
/// (`Functionality`). Regresi force close langsung saat dibuka
/// muncul sesudah prioritas diganti `WebGPU` + backend GL:
/// prioritas WebGPU membuat Bevy meminta limit baseline WebGPU
/// apa adanya ke `request_device`, dan sebagian limit itu bisa
/// melebihi kemampuan Mali-G52/GLES sehingga Bevy panic di
/// `request_device().unwrap()` sebelum layar pertama tampil.
/// Backend GL juga bisa terpilih mendahului Vulkan dan limit
/// GLES-nya lebih rendah lagi.
///
/// Jadi startup dikembalikan ke jalur yang terbukti jalan:
/// Vulkan saja, limit/fitur persis adapter (tidak pernah
/// melebihi kemampuan GPU), fitur bawaan Bevy tidak dikosongkan,
/// dan memory hints bawaan. Optimasi performa tetap dari preset
/// grafik, resolusi dinamis, dan aset ringan, bukan dari
/// memaksa limit renderer.
pub fn safe_android_wgpu_settings() -> WgpuSettings {
    let mut settings = WgpuSettings {
        instance_flags: InstanceFlags::empty(),
        ..default()
    };
    settings.instance_flags = settings.instance_flags.with_env();
    if std::env::var_os("WGPU_BACKEND").is_none() {
        settings.backends = Some(bevy::render::settings::Backends::VULKAN);
    }
    settings.priority = bevy::render::settings::WgpuSettingsPriority::Functionality;
    settings
}

/// Bangun aplikasi permainan lengkap. Dipisah dari `main` agar bisa diuji.
pub fn build_app() -> App {
    let mut app = App::new();

    let window = Window {
        title: "IT SIMS".to_string(),
        resolution: WindowResolution::new(1280, 720),
        ..default()
    };
    #[cfg(target_os = "android")]
    let window = {
        let mut w = window;
        w.mode =
            bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary);
        w.resizable = false;
        w
    };

    // Build debug Android sebelumnya memakai `InstanceFlags::debugging()`
    // (DEBUG + VALIDATION + VALIDATION_INDIRECT_CALL) dari wgpu, yang sangat
    // berat di GPU HP. Validasi tetap bisa dinyalakan lewat env WGPU_VALIDATION=1.
    #[cfg(target_os = "android")]
    let wgpu_settings = safe_android_wgpu_settings();
    #[cfg(not(target_os = "android"))]
    let wgpu_settings = {
        let mut settings = WgpuSettings {
            instance_flags: InstanceFlags::empty(),
            ..default()
        };
        settings.instance_flags = settings.instance_flags.with_env();
        settings
    };

    let plugins = DefaultPlugins
        .set(LogPlugin {
            level: Level::INFO,
            filter: "wgpu=error,naga=warn,bevy_render=warn,bevy_ecs=warn,bevy_asset=warn"
                .to_string(),
            ..default()
        })
        .set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        })
        .set(bevy::image::ImagePlugin {
            // Sampler paling sederhana: anisotropi di Mali-G52
            // menambah variasi sampler/descriptor tanpa guna di
            // preset ringan (tekstur label sudah jadi plat warna).
            default_sampler: bevy::image::ImageSamplerDescriptor {
                anisotropy_clamp: 1,
                ..bevy::image::ImageSamplerDescriptor::linear()
            },
        })
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(wgpu_settings)),
            ..default()
        });

    // Batasi upload aset GPU per frame: decode+upload tekstur
    // model beruntun adalah puncak descriptor/memori di Mali.
    app.insert_resource(bevy::render::render_asset::RenderAssetBytesPerFrame {
        max_bytes: Some(2 * 1024 * 1024),
    });
    app.add_plugins(plugins)
        .add_plugins(I18nPlugin)
        .add_plugins(SavePlugin)
        .add_plugins(SettingsPlugin)
        .add_plugins(career::CareerPlugin)
        .add_plugins(network::NetworkPlugin)
        .add_plugins(DevicesPlugin)
        .add_plugins(WorldPlugin)
        .add_plugins(PlayerPlugin)
        .add_plugins(IncidentsPlugin)
        .add_plugins(ShiftPlugin)
        .add_plugins(LiveNetworkPlugin)
        .add_plugins(TutorialPlugin)
        .add_plugins(UiPlugin)
        .add_plugins(DialogsPlugin)
        .add_plugins(config_ui::ConfigUiPlugin)
        .add_plugins(audio::AudioPlugin)
        .add_plugins(device_ui::DeviceUiPlugin)
        .init_state::<GameState>()
        .init_state::<states::ShiftPhase>()
        .init_resource::<states::ActiveOverlay>();

    #[cfg(target_os = "android")]
    // Mode reactive mobile membuat tiap tahap klik (picking -> aksi ->
    // ganti layar -> render) menunggu event/timeout frame berikutnya,
    // terasa sebagai klik lambat terbuka di HP. Game memakai mode
    // Continuous saat fokus, reactive hemat daya saat tidak fokus.
    app.insert_resource(bevy::winit::WinitSettings::game());

    app
}

/// Entry point bersama desktop dan Android (via `#[bevy_main]`).
#[bevy_main]
pub fn main() {
    // Catat panic ke logcat/stderr agar force close di HP bisa
    // didiagnosis dari log, bukan hilang tanpa jejak.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("[it-sims] PANIC: {info}");
        // Simpan juga ke file data: startup berikutnya mencatatnya
        // di log dan masuk mode aman, tanpa perlu adb/logcat.
        crate::save::storage::write_crash_log(
            &crate::save::storage::DataDir::resolve().0,
            &format!("{info}"),
        );
    }));
    build_app().run();
}
