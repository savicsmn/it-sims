//! Pengaturan preset grafik, bahasa, sensitivitas, dan volume.
//!
//! Preset grafik final (M7) mengatur bayangan, anti-alias, jumlah lampu,
//! dan resolusi render (Rendah 0.75x, Bagian 14) plus auto-turun berbasis
//! FPS berkelanjutan: hanya menurunkan, tidak pernah menaikkan sendiri.

use bevy::anti_alias::fxaa::Fxaa;
use bevy::audio::{GlobalVolume, Volume};
use bevy::camera::{ClearColorConfig, RenderTarget};
use bevy::light::{CascadeShadowConfig, DirectionalLightShadowMap, PointLightShadowMap};
use bevy::prelude::*;
use bevy::render::render_resource::Extent3d;
use bevy::window::PrimaryWindow;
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

    /// Preset satu tingkat lebih ringan; `None` bila sudah Rendah.
    pub const fn lowered(self) -> Option<Self> {
        match self {
            Self::High => Some(Self::Medium),
            Self::Medium => Some(Self::Low),
            Self::Low => None,
        }
    }

    /// FXAA hanya Rendah (MSAA mati, render 0,75x). Sedang/Tinggi
    /// memakai MSAA 4x: sample count 2 tidak didukung format
    /// Rgba8UnormSrgb/Depth32Float di WebGPU dan banyak GPU Android
    /// (terbukti error validasi render), jadi tidak dipakai.
    pub const fn fxaa_enabled(self) -> bool {
        matches!(self, Self::Low)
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

    /// MSAA per preset: Rendah mati (+FXAA, render 0,75x),
    /// Sedang/Tinggi 4x. Auto-turun menjaga HP kentang tetap ringan.
    pub const fn msaa(self) -> Msaa {
        match self {
            Self::Low => Msaa::Off,
            Self::Medium | Self::High => Msaa::Sample4,
        }
    }

    /// Anisotropic filtering tekstur per preset.
    pub const fn anisotropy(self) -> u16 {
        match self {
            Self::Low => 4,
            Self::Medium => 8,
            Self::High => 16,
        }
    }

    /// Skala resolusi render kamera 3D (Bagian 14: Rendah 0.75x, Sedang/Tinggi 1.0x).
    pub const fn render_scale(self) -> f32 {
        match self {
            Self::Low => 0.75,
            Self::Medium | Self::High => 1.0,
        }
    }

    /// Jumlah lampu PointLight ruangan yang dinyalakan (Rendah: lampu sederhana).
    pub const fn point_lights(self) -> usize {
        match self {
            Self::Low => 1,
            Self::Medium | Self::High => 3,
        }
    }

    /// Jumlah cascade bayangan directional di preset non-Rendah.
    pub const fn shadow_cascades(self) -> usize {
        match self {
            Self::Low => 1,
            Self::Medium | Self::High => 4,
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
    pub muted: bool,
    pub auto_downgrade: bool,
    /// Tampilkan FPS kecil di pojok HUD saat shift.
    pub show_fps: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::Id,
            graphics: GraphicsPreset::Medium,
            sensitivity: 1.0,
            volume: 0.8,
            muted: false,
            auto_downgrade: true,
            show_fps: true,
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

    /// Jepit nilai dari file pengaturan suntingan/rusak ke rentang aman.
    pub fn sanitized(mut self) -> Self {
        if !self.sensitivity.is_finite() {
            self.sensitivity = 1.0;
        }
        if !self.volume.is_finite() {
            self.volume = 0.8;
        }
        self.sensitivity = self.sensitivity.clamp(0.3, 2.0);
        self.volume = self.volume.clamp(0.0, 1.0);
        self
    }

    pub fn bump_volume(&mut self, delta: f32) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
        if delta > 0.0 {
            self.muted = false;
        }
    }

    /// Volume efektif: mute mengalahkan slider volume.
    pub fn effective_volume(&self) -> f32 {
        if self.muted { 0.0 } else { self.volume }
    }
}

/// Komponen penanda untuk teks preset grafik di layar pengaturan/pause.
#[derive(Component)]
pub struct GraphicsValueText;

/// Urutan lampu PointLight ruangan (0 = lampu plafon utama, dst).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomLight(pub usize);

/// Kamera 3D pemain (hanya gambarnya, bukan entity Transform-nya).
#[derive(Component)]
pub struct PlayerRenderCamera;

/// Texture target kamera 3D (diisi oleh plugin kamera dunia).
#[derive(Resource, Debug, Clone, Default)]
pub struct WorldRenderTarget {
    pub image: Option<Handle<Image>>,
}

/// Ukuran texture target untuk skala render tertentu (minimal 1 piksel).
pub fn scaled_render_size(width: u32, height: u32, scale: f32) -> (u32, u32) {
    let w = ((width as f32) * scale).round().max(1.0) as u32;
    let h = ((height as f32) * scale).round().max(1.0) as u32;
    (w, h)
}

/// Ukuran texture render 3D berdasarkan ukuran fisik window dan skala preset.
pub fn render_target_size(window: &Window, preset: GraphicsPreset) -> (u32, u32) {
    scaled_render_size(
        window.physical_width(),
        window.physical_height(),
        preset.render_scale(),
    )
}

/// Pasang/hapus texture target kamera 3D sesuai skala render preset.
/// Saat skala < 1.0 (Rendah 0.75x), kamera 3D menggambar ke texture kecil dan
/// node [`WorldPreview`] menampilkannya fullscreen. Saat skala 1.0, kamera 3D
/// menggambar langsung ke window dan node preview disembunyikan.
pub fn apply_render_target(
    settings: Res<Settings>,
    render_target: Res<WorldRenderTarget>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut previews: Query<&mut Node, With<WorldPreview>>,
    mut cameras: Query<&mut RenderTarget, With<PlayerRenderCamera>>,
    mut ui_cameras: Query<&mut Camera, (With<WorldUiCamera>, Without<PlayerRenderCamera>)>,
) {
    let Some(handle) = render_target.image.clone() else {
        return;
    };
    let Ok(mut target) = cameras.single_mut() else {
        return;
    };
    let scaled = settings.graphics.render_scale() < 1.0;

    if scaled && let Ok(window) = windows.single() {
        let (width, height) = render_target_size(window, settings.graphics);
        let needs_resize = images
            .get(&handle)
            .is_some_and(|image| image.width() != width || image.height() != height);
        if needs_resize && let Some(mut image) = images.get_mut(&handle) {
            image.resize(Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            });
        }
    }

    let want = if scaled {
        RenderTarget::Image(handle.into())
    } else {
        RenderTarget::Window(bevy::window::WindowRef::Primary)
    };
    let changed = match (&*target, &want) {
        (RenderTarget::Image(old), RenderTarget::Image(new)) => old.handle != new.handle,
        (old, new) => std::mem::discriminant(old) != std::mem::discriminant(new),
    };
    if changed {
        *target = want;
    }

    for mut node in &mut previews {
        let want_display = if scaled { Display::Flex } else { Display::None };
        if node.display != want_display {
            node.display = want_display;
        }
    }

    // Saat 3D menggambar ke texture (scaled), kamera UI harus membersihkan
    // window sebelum menggambar preview + UI. Saat 3D menggambar langsung ke
    // window, kamera UI tidak boleh menghapus hasil render 3D.
    let want_clear = if scaled {
        ClearColorConfig::Default
    } else {
        ClearColorConfig::None
    };
    for mut camera in &mut ui_cameras {
        let differs = match (&camera.clear_color, &want_clear) {
            (ClearColorConfig::Default, ClearColorConfig::Default) => false,
            (ClearColorConfig::None, ClearColorConfig::None) => false,
            (ClearColorConfig::Custom(old), ClearColorConfig::Custom(new)) => old != new,
            _ => true,
        };
        if differs {
            camera.clear_color = want_clear;
        }
    }
}

/// Kamera 2D yang menggambar preview 3D (bila diskalakan) dan seluruh UI ke window.
#[derive(Component)]
pub struct WorldUiCamera;

/// Node UI fullscreen yang menampilkan texture hasil render 3D (di bawah semua UI).
#[derive(Component)]
pub struct WorldPreview;

/// Komponen penanda untuk teks bahasa.
#[derive(Component)]
pub struct LanguageValueText;

pub fn apply_graphics_settings(
    settings: Res<Settings>,
    mut shadow_maps: ResMut<DirectionalLightShadowMap>,
    mut point_shadow_maps: ResMut<PointLightShadowMap>,
    mut global_volume: ResMut<GlobalVolume>,
    mut cameras: Query<(&mut Msaa, Option<&mut Fxaa>), With<Camera3d>>,
    mut lights: Query<(&mut DirectionalLight, &mut CascadeShadowConfig)>,
    mut room_lights: Query<(&RoomLight, &mut Visibility)>,
) {
    let size = settings.graphics.shadow_map_size();
    if shadow_maps.size != size {
        shadow_maps.size = size;
    }
    if point_shadow_maps.size != size.min(1024) {
        point_shadow_maps.size = size.min(1024);
    }
    global_volume.volume = Volume::Linear(settings.effective_volume());

    for (mut msaa, fxaa) in &mut cameras {
        let target = settings.graphics.msaa();
        if *msaa != target {
            *msaa = target;
        }
        if let Some(mut fxaa) = fxaa {
            let enabled = settings.graphics.fxaa_enabled();
            if fxaa.enabled != enabled {
                fxaa.enabled = enabled;
            }
        }
    }
    for (mut light, mut cascade) in &mut lights {
        let enabled = settings.graphics.shadows_enabled();
        if light.shadow_maps_enabled != enabled {
            light.shadow_maps_enabled = enabled;
        }
        let cascades = settings.graphics.shadow_cascades();
        if cascade.bounds.len() != cascades {
            *cascade = bevy::light::CascadeShadowConfigBuilder {
                num_cascades: cascades,
                ..default()
            }
            .build();
        }
    }
    let max_point_lights = settings.graphics.point_lights();
    for (index, mut visibility) in &mut room_lights {
        let visible = index.0 < max_point_lights;
        let target = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != target {
            *visibility = target;
        }
    }
}

/// Ambang FPS rata-rata jendela ukur untuk auto-turun.
pub const AUTO_DOWNGRADE_FPS: f32 = 26.0;
/// Panjang satu jendela ukur auto-turun (detik).
pub const AUTO_DOWNGRADE_WINDOW_SECS: f32 = 2.0;
/// Jendela buruk berurutan sebelum preset diturunkan (4 detik sustained).
pub const AUTO_DOWNGRADE_STRIKES: u32 = 2;
/// Jeda setelah turun sebelum boleh turun lagi (detik).
pub const AUTO_DOWNGRADE_COOLDOWN_SECS: f32 = 10.0;

/// Mesin auto-turun murni (bisa diuji tanpa Bevy/render).
/// Hitch sesaat (delta besar, mis. loading) diabaikan; preset hanya
/// turun satu tingkat per keputusan dan tidak pernah naik sendiri.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct AutoDowngrade {
    window_time: f32,
    window_frames: u32,
    strikes: u32,
    cooldown: f32,
    warmup: f32,
}

impl Default for AutoDowngrade {
    fn default() -> Self {
        Self {
            window_time: 0.0,
            window_frames: 0,
            strikes: 0,
            cooldown: 0.0,
            warmup: 0.5,
        }
    }
}

impl AutoDowngrade {
    /// Beri satu frame; kembalikan preset baru bila harus turun sekarang.
    pub fn observe(
        &mut self,
        delta_secs: f32,
        preset: GraphicsPreset,
        enabled: bool,
    ) -> Option<GraphicsPreset> {
        if !enabled || preset.lowered().is_none() {
            self.reset_window();
            self.strikes = 0;
            return None;
        }
        // Abaikan delta tidak wajar (loading/tab kembali) agar tidak
        // menghukum preset karena hitch sesaat.
        if !(0.0..=0.5).contains(&delta_secs) || delta_secs == 0.0 {
            return None;
        }
        if self.warmup > 0.0 {
            self.warmup -= delta_secs;
            return None;
        }
        if self.cooldown > 0.0 {
            self.cooldown -= delta_secs;
            self.reset_window();
            return None;
        }
        self.window_time += delta_secs;
        self.window_frames += 1;
        if self.window_time < AUTO_DOWNGRADE_WINDOW_SECS {
            return None;
        }
        let fps = self.window_frames as f32 / self.window_time;
        self.reset_window();
        if fps < AUTO_DOWNGRADE_FPS {
            self.strikes += 1;
        } else {
            self.strikes = 0;
        }
        if self.strikes >= AUTO_DOWNGRADE_STRIKES {
            self.strikes = 0;
            self.cooldown = AUTO_DOWNGRADE_COOLDOWN_SECS;
            return preset.lowered();
        }
        None
    }

    fn reset_window(&mut self) {
        self.window_time = 0.0;
        self.window_frames = 0;
    }
}

/// Sistem auto-turun: ukur frame nyata, turunkan preset + simpan + toast.
fn auto_downgrade_system(
    time: Res<Time>,
    mut settings: ResMut<Settings>,
    mut auto: ResMut<AutoDowngrade>,
    locale: Res<Locale>,
    dir: Res<DataDir>,
    toast: Option<ResMut<crate::ui::hud::Toast>>,
) {
    let Some(lower) = auto.observe(
        time.delta_secs(),
        settings.graphics,
        settings.auto_downgrade,
    ) else {
        return;
    };
    settings.graphics = lower;
    persist_settings(&settings, &dir);
    if let Some(mut toast) = toast {
        toast.show_text(locale.t_params(
            "hud.graphics_auto",
            &[("value", locale.t(lower.label_key()))],
        ));
    }
    info!("auto-turun preset grafik ke {:?}", lower);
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
        *settings = loaded.sanitized();
    }
    locale.set_lang(settings.lang);
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Settings>()
            .init_resource::<AutoDowngrade>()
            .init_resource::<WorldRenderTarget>()
            .add_systems(Startup, load_settings_startup)
            .add_systems(
                Update,
                apply_graphics_settings.run_if(resource_changed::<Settings>),
            )
            .add_systems(
                Update,
                apply_render_target.run_if(resource_exists::<Assets<Image>>),
            )
            .add_systems(Update, auto_downgrade_system);
    }
}
