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
    let mut wgpu_settings = WgpuSettings {
        instance_flags: InstanceFlags::empty(),
        ..default()
    };
    wgpu_settings.instance_flags = wgpu_settings.instance_flags.with_env();
    #[cfg(target_os = "android")]
    {
        // Kompatibilitas MediaTek (Mali/PowerVR) dan Snapdragon
        // (Adreno): Vulkan utama, GLES sebagai fallback bila
        // adapter Vulkan tidak tersedia/gagal dibuat. Prioritas
        // WebGPU membatasi fitur/limit ke baseline aman, bukan
        // semua fitur adapter (Functionality) yang di driver
        // Mali/Adreno lama bisa memicu force close dan jalur
        // GPU-preprocessing bermasalah. Env WGPU_BACKEND tetap
        // dihormati untuk diagnosis.
        if std::env::var_os("WGPU_BACKEND").is_none() {
            wgpu_settings.backends = Some(
                bevy::render::settings::Backends::VULKAN | bevy::render::settings::Backends::GL,
            );
        }
        wgpu_settings.priority = bevy::render::settings::WgpuSettingsPriority::WebGPU;
        wgpu_settings.features = bevy::render::settings::WgpuFeatures::empty();
        wgpu_settings.memory_hints = bevy::render::settings::MemoryHints::MemoryUsage;
    }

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
            default_sampler: bevy::image::ImageSamplerDescriptor {
                anisotropy_clamp: 2,
                ..bevy::image::ImageSamplerDescriptor::linear()
            },
        })
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(wgpu_settings)),
            ..default()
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
    }));
    build_app().run();
}
