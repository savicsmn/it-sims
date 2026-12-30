//! Pengaturan preset grafik, bahasa, sensitivitas, dan volume.
//!
//! Milestone 1: preset grafik dasar (bayangan + MSAA), bahasa, sensitivitas,
//! dan volume. Penurunan resolusi render dan batas ukuran tekstur final
//! dikerjakan bersama auto-downgrade FPS di Milestone 7.

use bevy::audio::{GlobalVolume, Volume};
use bevy::light::{DirectionalLightShadowMap, PointLightShadowMap};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::i18n::{Lang, Locale};
use crate::save::storage::{DataDir, load_settings, save_settings};

/// Preset grafik yang bisa dipilih pemain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GraphicsPreset {
    Low,
    #[default]
    Medium,
    High,
}

impl GraphicsPreset {
    pub const fn next(self) -> Self {
        match self {
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Low,
        }
    }

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Low => "graphics.low",
            Self::Medium => "graphics.medium",
            Self::High => "graphics.high",
        }
    }

    pub const fn shadow_map_size(self) -> usize {
        match self {
            Self::Low => 256,
            Self::Medium => 1024,
            Self::High => 2048,
        }
    }

    pub const fn shadows_enabled(self) -> bool {
        !matches!(self, Self::Low)
    }

    /// MSAA hanya untuk preset Tinggi (Sedang memakai FXAA di M7; Rendah mati).
    /// Menghindari MSAA 2x yang tidak didukung banyak GPU/perangkat.
    pub const fn msaa(self) -> Msaa {
        match self {
            Self::Low | Self::Medium => Msaa::Off,
            Self::High => Msaa::Sample4,
        }
    }
}

/// Resource pengaturan global (berlaku lintas slot).
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub graphics: GraphicsPreset,
    pub sensitivity: f32,
    pub volume: f32,
    pub auto_downgrade: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::Id,
            graphics: GraphicsPreset::Medium,
            sensitivity: 1.0,
            volume: 0.8,
            auto_downgrade: true,
        }
    }
}

impl Settings {
    pub fn cycle_graphics(&mut self) {
        self.graphics = self.graphics.next();
    }

    pub fn bump_sensitivity(&mut self, delta: f32) {
        self.sensitivity = (self.sensitivity + delta).clamp(0.3, 2.0);
    }

    pub fn bump_volume(&mut self, delta: f32) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
    }
}

/// Komponen penanda untuk teks preset grafik di layar pengaturan/pause.
#[derive(Component)]
pub struct GraphicsValueText;

/// Komponen penanda untuk teks bahasa.
#[derive(Component)]
pub struct LanguageValueText;

pub fn apply_graphics_settings(
    settings: Res<Settings>,
    mut shadow_maps: ResMut<DirectionalLightShadowMap>,
    mut point_shadow_maps: ResMut<PointLightShadowMap>,
    mut global_volume: ResMut<GlobalVolume>,
    mut cameras: Query<&mut Msaa, With<Camera3d>>,
    mut lights: Query<&mut DirectionalLight>,
) {
    let size = settings.graphics.shadow_map_size();
    if shadow_maps.size != size {
        shadow_maps.size = size;
    }
    if point_shadow_maps.size != size.min(1024) {
        point_shadow_maps.size = size.min(1024);
    }
    global_volume.volume = Volume::Linear(settings.volume);

    for mut msaa in &mut cameras {
        let target = settings.graphics.msaa();
        if *msaa != target {
            *msaa = target;
        }
    }
    for mut light in &mut lights {
        let enabled = settings.graphics.shadows_enabled();
        if light.shadow_maps_enabled != enabled {
            light.shadow_maps_enabled = enabled;
        }
    }
}

/// Simpan pengaturan global setiap berubah.
pub fn persist_settings(settings: &Settings, dir: &DataDir) {
    if let Err(err) = save_settings(dir, settings) {
        warn!("gagal menyimpan pengaturan: {err}");
    }
}

/// Muat pengaturan saat startup lalu selaraskan bahasa aktif.
fn load_settings_startup(
    mut settings: ResMut<Settings>,
    mut locale: ResMut<Locale>,
    dir: Res<DataDir>,
) {
    if let Some(loaded) = load_settings(&dir) {
        *settings = loaded;
    }
    locale.set_lang(settings.lang);
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Settings>()
            .add_systems(Startup, load_settings_startup)
            .add_systems(
                Update,
                apply_graphics_settings.run_if(resource_changed::<Settings>),
            );
    }
}
