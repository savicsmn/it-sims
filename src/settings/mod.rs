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
use crate::save::storage::{
    DataDir, arm_startup_guard, clear_startup_guard, load_settings, previous_run_unclean,
    read_breadcrumb, read_crash_log, save_settings,
};

pub mod gpu;
pub use gpu::{GpuClass, classify_gpu};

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

    /// FXAA di Rendah/Sedang (MSAA mati). MSAA 4x di resolusi native
    /// adalah beban bandwidth terbesar di GPU kelas Mali-G52
    /// (Oppo A58: 2400x1080 x 4 sample), jadi hanya Tinggi yang
    /// memakainya; FXAA jauh lebih murah dan tetap menghaluskan tepi.
    /// Sample count 2 tidak didukung format Rgba8UnormSrgb/
    /// Depth32Float di WebGPU dan banyak GPU Android (terbukti error
    /// validasi render), jadi tidak dipakai.
    pub const fn fxaa_enabled(self) -> bool {
        // Tanpa FXAA di Rendah/Sedang: pass fullscreen tambahan di
        // resolusi native mahal di Mali/Adreno kelas bawah (FPS 9
        // terukur di Oppo A58) dan shader-nya rawan driver lama.
        // Render 3D diskalakan, tepinya memang lebih lembut.
        false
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
            // Rendah = Sedang: auto-turun Sedang -> Rendah tidak
            // boleh mengalokasi ulang shadow map di tengah shift.
            // Alokasi/bebas tekstur + descriptor beruntun adalah
            // kelas pemicu fragmentasi pool Vulkan Mali-G52 yang
            // sama dengan panic descriptor.rs:208. Bayangan sendiri
            // hanya aktif di Tinggi; ukuran ini hanya alokasi awal.
            Self::Low => 512,
            Self::Medium => 512,
            Self::High => 2048,
        }
    }

    pub const fn shadows_enabled(self) -> bool {
        // Bayangan directional menggandakan draw call scene; di HP
        // kelas Helio G85/Snapdragon bawah itu penyebab FPS anjlok.
        // Sedang memakai bayangan kontak murah di lantai.
        matches!(self, Self::High)
    }

    /// MSAA per preset: Rendah/Sedang mati (+FXAA), Tinggi 4x.
    pub const fn msaa(self) -> Msaa {
        match self {
            Self::Low | Self::Medium => Msaa::Off,
            Self::High => Msaa::Sample4,
        }
    }

    /// Anisotropic filtering tekstur per preset.
    pub const fn anisotropy(self) -> u16 {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 8,
        }
    }

    /// Skala resolusi render kamera 3D: Rendah 0,75x, Sedang 0,85x
    /// (target ~60 FPS di Helio G85/Mali-G52; UI tetap resolusi
    /// penuh, hanya 3D yang diskalakan), Tinggi 1,0x. Di atasnya
    /// resolusi dinamis boleh turun lagi saat FPS kurang.
    pub const fn render_scale(self) -> f32 {
        match self {
            Self::Low => 0.50,
            Self::Medium => 0.65,
            Self::High => 1.0,
        }
    }

    /// Faktor resolusi dinamis terendah relatif skala preset.
    pub const fn dynamic_min_factor(self) -> f32 {
        match self {
            Self::Low => 0.60,
            Self::Medium => 0.60,
            Self::High => 0.80,
        }
    }

    /// Jumlah lampu PointLight ruangan yang dinyalakan (Rendah: lampu sederhana).
    pub const fn point_lights(self) -> usize {
        match self {
            // Rendah/Sedang tanpa PointLight: tiap lampu titik
            // menambah biaya PBR per piksel di semua permukaan.
            // Ambient + directional cukup untuk ruangan kecil;
            // model perangkat unlit hasil penggabungan tidak
            // memakai lampu sama sekali.
            Self::Low => 0,
            Self::Medium => 0,
            Self::High => 3,
        }
    }

    /// Jumlah cascade bayangan directional di preset non-Rendah.
    pub const fn shadow_cascades(self) -> usize {
        match self {
            Self::Low => 1,
            // Ruangan kecil (~10 m): 2 cascade Sedang sudah rapat,
            // 4 cascade menggandakan render shadow map tanpa guna.
            Self::Medium => 1,
            Self::High => 4,
        }
    }
}

/// Konfigurasi cascade bayangan sesuai ukuran ruangan: jarak
/// maksimum 20 m (bawaan Bevy 100 m membuang texel shadow map
/// untuk area yang tidak pernah terlihat di ruangan ~10 m).
pub fn cascade_config(preset: GraphicsPreset) -> CascadeShadowConfig {
    bevy::light::CascadeShadowConfigBuilder {
        num_cascades: preset.shadow_cascades(),
        minimum_distance: 0.1,
        maximum_distance: 20.0,
        first_cascade_far_bound: 7.0,
        ..default()
    }
    .build()
}

/// Resolusi dinamis: faktor skala render yang menyesuaikan FPS
/// nyata selama shift berjalan. Turun bertahap 0,05 bila FPS
/// rata-rata jendela < 50, naik lagi bila >= 59, dibatasi
/// `dynamic_min_factor` preset. Tujuannya menjaga ~60 FPS di
/// preset Sedang HP kelas Helio G85 tanpa menurunkan preset.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct DynamicResolution {
    factor: f32,
    window_time: f32,
    window_frames: u32,
}

impl Default for DynamicResolution {
    fn default() -> Self {
        Self {
            factor: 1.0,
            window_time: 0.0,
            window_frames: 0,
        }
    }
}

/// Panjang jendela ukur resolusi dinamis (detik).
pub const DYNAMIC_WINDOW_SECS: f32 = 1.5;
/// Di bawah FPS ini faktor diturunkan satu langkah.
pub const DYNAMIC_DROP_FPS: f32 = 50.0;
/// Di atas FPS ini faktor dinaikkan satu langkah.
pub const DYNAMIC_RAISE_FPS: f32 = 59.0;
/// Besar satu langkah faktor.
pub const DYNAMIC_STEP: f32 = 0.05;

impl DynamicResolution {
    pub fn factor(&self) -> f32 {
        self.factor
    }

    /// Paksa faktor awal (mode aman sesudah crash: mulai dari
    /// resolusi terendah, naik sendiri hanya bila FPS terbukti
    /// >= 59). Dijepit ke rentang dinamis yang sah.
    pub fn set_factor(&mut self, factor: f32) {
        if factor.is_finite() {
            self.factor = factor.clamp(0.60, 1.0);
        }
        self.window_time = 0.0;
        self.window_frames = 0;
    }

    /// Skala render efektif = skala preset x faktor dinamis.
    pub fn effective_scale(&self, preset: GraphicsPreset) -> f32 {
        preset.render_scale() * self.factor
    }

    /// Beri satu frame; kembalikan true bila faktor berubah.
    /// `active` false (menu/jeda) mereset jendela tanpa mengubah
    /// faktor, karena kamera 3D tidak menggambar di sana.
    pub fn observe(&mut self, delta_secs: f32, preset: GraphicsPreset, active: bool) -> bool {
        if !active || !(0.0..=0.5).contains(&delta_secs) || delta_secs == 0.0 {
            self.window_time = 0.0;
            self.window_frames = 0;
            return false;
        }
        self.window_time += delta_secs;
        self.window_frames += 1;
        if self.window_time < DYNAMIC_WINDOW_SECS {
            return false;
        }
        let fps = self.window_frames as f32 / self.window_time;
        self.window_time = 0.0;
        self.window_frames = 0;
        let min = preset.dynamic_min_factor();
        let old = self.factor;
        if fps < DYNAMIC_DROP_FPS {
            // FPS sangat rendah (mis. 8): turun besar sekaligus,
            // jangan menunggu banyak jendela 1,5 detik.
            let step = if fps < 20.0 {
                DYNAMIC_STEP * 3.0
            } else if fps < 35.0 {
                DYNAMIC_STEP * 2.0
            } else {
                DYNAMIC_STEP
            };
            self.factor = (self.factor - step).max(min);
        } else if fps >= DYNAMIC_RAISE_FPS {
            self.factor = (self.factor + DYNAMIC_STEP).min(1.0);
        }
        // Preset berganti ke yang batas bawahnya lebih tinggi.
        self.factor = self.factor.max(min);
        (self.factor - old).abs() > f32::EPSILON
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
    /// Preset otomatis berdasarkan GPU sudah diterapkan sekali.
    /// File lama tanpa field ini dianggap belum, jadi HP yang
    /// crash di Sedang otomatis turun ke preset aman GPU-nya.
    pub graphics_auto_applied: bool,
    /// Mode aman agresif sesudah force close / GPU kelas bawah:
    /// merge model satu per jeda panjang, tekstur tidak disentuh
    /// saat merge, resolusi dinamis mulai dari faktor terendah.
    /// Persisten agar crash-loop tidak mengulang beban yang sama;
    /// pilihan preset manual pemain mematikannya.
    #[serde(default)]
    pub crash_safe_mode: bool,
    /// GPU kelas bawah terdeteksi (Mali-G52 dan sekelasnya):
    /// preset Tinggi dilarang persisten karena jalur glTF asli
    /// preset Tinggi memfragmentasi pool descriptor Vulkan
    /// driver-nya (panic descriptor.rs:208, bukti screenshot
    /// crash tahap memuat models/kursi-noc.gltf). Diisi ulang
    /// tiap startup dari nama adapter, bukan sekali saja.
    #[serde(default)]
    pub weak_gpu: bool,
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
            graphics_auto_applied: false,
            crash_safe_mode: false,
            weak_gpu: false,
        }
    }
}

impl Settings {
    pub fn cycle_graphics(&mut self) {
        self.graphics = self.graphics.next();
        // GPU kelas bawah tidak boleh masuk Tinggi sama sekali:
        // Tinggi memuat scene glTF asli yang terbukti panic
        // descriptor di Mali-G52. Siklusnya Rendah <-> Sedang.
        if self.weak_gpu && self.graphics == GraphicsPreset::High {
            self.graphics = GraphicsPreset::Low;
        }
        // Pilihan manual pemain tidak boleh ditimpa auto-preset,
        // dan keluar dari mode aman agresif atas keputusannya.
        // weak_gpu sendiri tidak pernah dimatikan manual.
        self.graphics_auto_applied = true;
        self.crash_safe_mode = false;
    }

    /// Apakah jalur model gabungan wajib dipakai (tidak pernah
    /// scene glTF asli): preset bukan Tinggi, GPU kelas bawah,
    /// atau mode aman sesudah crash.
    pub fn merged_models_only(&self) -> bool {
        self.graphics != GraphicsPreset::High || self.weak_gpu || self.crash_safe_mode
    }

    /// Texture target render 3D tetap seumur sesi: tidak pernah
    /// di-resize, resolusi dinamis tidak berlaku.
    ///
    /// Bukti screenshot crash sesudah PR #20: tahap "resize
    /// render target 304x216 -> 720x324" + panic descriptor
    /// Vulkan yang sama. Resize `Image` membebaskan tekstur +
    /// depth + descriptor set lama lalu mengalokasi baru;
    /// di driver Mali-G52 alokasi sesudah pembebasan itu
    /// membalas `VK_ERROR_FRAGMENTED_POOL` dan wgpu panic.
    /// Rem jeda/stabil tidak cukup: satu resize saja sudah
    /// bisa jadi pemicunya. Jadi di GPU kelas bawah / mode
    /// aman ukuran target dipilih sekali saat startup dari
    /// skala preset dan tidak disentuh lagi; ganti preset
    /// manual/auto-turun baru mengubah ukuran pada startup
    /// berikutnya.
    pub fn fixed_render_target(&self) -> bool {
        self.weak_gpu || self.crash_safe_mode
    }

    /// Skala render efektif memperhitungkan target tetap:
    /// jalur tetap memakai skala preset apa adanya, faktor
    /// resolusi dinamis diabaikan.
    pub fn effective_render_scale(&self, dynamic: &DynamicResolution) -> f32 {
        if self.fixed_render_target() {
            self.graphics.render_scale()
        } else {
            dynamic.effective_scale(self.graphics)
        }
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

/// Sisi panjang minimum texture target render 3D.
pub const MIN_RENDER_TARGET_LONG_SIDE: u32 = 512;
/// Sisi pendek minimum texture target render 3D.
pub const MIN_RENDER_TARGET_SHORT_SIDE: u32 = 288;
/// Sisi maksimum texture target; window rusak/transien tidak boleh
/// meminta alokasi GPU raksasa.
pub const MAX_RENDER_TARGET_SIDE: u32 = 8192;

/// Ukuran texture target untuk skala render tertentu.
///
/// Skala tidak finite dijepit, ukuran dibatasi maksimum, dan
/// hasil terlalu kecil dinaikkan proporsional sampai sisi
/// panjang >= 512 dan sisi pendek >= 288. Bukti screenshot crash:
/// target awal 304x216 (window Android transien sebelum
/// fullscreen/orientasi stabil) lalu resize ke 720x324; target
/// sekecil itu tidak masuk akal untuk game landscape dan hanya
/// menambah churn alokasi tekstur/descriptor.
pub fn scaled_render_size(width: u32, height: u32, scale: f32) -> (u32, u32) {
    let scale = if scale.is_finite() {
        scale.clamp(0.1, 1.0)
    } else {
        0.5
    };
    let mut w = ((width as f32) * scale)
        .round()
        .clamp(1.0, MAX_RENDER_TARGET_SIDE as f32);
    let mut h = ((height as f32) * scale)
        .round()
        .clamp(1.0, MAX_RENDER_TARGET_SIDE as f32);
    let long = w.max(h);
    let short = w.min(h);
    let grow = (MIN_RENDER_TARGET_LONG_SIDE as f32 / long)
        .max(MIN_RENDER_TARGET_SHORT_SIDE as f32 / short)
        .max(1.0);
    w = (w * grow).round().clamp(1.0, MAX_RENDER_TARGET_SIDE as f32);
    h = (h * grow).round().clamp(1.0, MAX_RENDER_TARGET_SIDE as f32);
    (w as u32, h as u32)
}

/// Apakah ukuran fisik window cukup masuk akal untuk dijadikan
/// dasar resize render target. Ukuran transien Android saat
/// surface/activity dibuat ulang (mis. 608x432 sebelum fullscreen
/// landscape stabil) diabaikan, bukan dikejar dengan resize.
pub fn plausible_window_size(width: u32, height: u32) -> bool {
    if width < 640 || height < 360 || width <= height {
        return false;
    }
    let aspect = width as f32 / height as f32;
    (1.2..=2.8).contains(&aspect) && u64::from(width) * u64::from(height) <= 8_294_400
}

/// Ukuran texture render 3D berdasarkan ukuran fisik window dan skala preset.
pub fn render_target_size(window: &Window, preset: GraphicsPreset) -> (u32, u32) {
    scaled_render_size(
        window.physical_width(),
        window.physical_height(),
        preset.render_scale(),
    )
}

/// Ukuran texture target saat startup, dipilih sekali.
///
/// Window fisik yang masuk akal dipakai apa adanya. Bila window
/// masih transien (Android sebelum fullscreen/orientasi stabil),
/// jalur target tetap memakai asumsi layar HP 1920x1080 agar
/// target awalnya masuk akal (Rendah 960x540, Sedang 1248x702)
/// karena tidak akan pernah di-resize mengejar ukuran asli;
/// jalur biasa memakai 1280x720 dan resize menyusul lewat
/// gerbang stabil.
pub fn initial_render_target_size(
    window_physical: Option<(u32, u32)>,
    settings: &Settings,
) -> (u32, u32) {
    let (win_w, win_h) = window_physical
        .filter(|(w, h)| plausible_window_size(*w, *h))
        .unwrap_or(if settings.fixed_render_target() {
            (1920, 1080)
        } else {
            (1280, 720)
        });
    scaled_render_size(win_w, win_h, settings.graphics.render_scale())
}

/// Jeda minimum antar resize texture target render (detik).
pub const RENDER_TARGET_RESIZE_MIN_SECS: f32 = 10.0;

/// Apakah resize texture target layak dilakukan sekarang.
///
/// Resize `Image` membebaskan tekstur GPU + depth texture +
/// descriptor set lama dan mengalokasi yang baru. Resolusi
/// dinamis mengubah faktor tiap jendela 1,5 detik, jadi tanpa
/// rem ini shift di HP lemah me-resize render target beruntun
/// persis saat FPS rendah: churn alokasi/bebas yang sama kelasnya
/// dengan fragmentasi pool descriptor Vulkan Mali-G52
/// (panic descriptor.rs:208). Resize hanya bila ukuran berubah
/// cukup besar (>= 8% salah satu sisi) dan jeda minimum lewat.
pub fn render_target_resize_due(
    old: (u32, u32),
    new: (u32, u32),
    secs_since_last_resize: f32,
) -> bool {
    if old == new || old.0 == 0 || old.1 == 0 {
        return old != new;
    }
    // Aspek berubah (rotasi/resize window) harus langsung
    // menyesuaikan; yang direm hanya perubahan skala se-aspek
    // dari resolusi dinamis.
    let old_aspect = old.0 as f32 / old.1 as f32;
    let new_aspect = new.0 as f32 / new.1 as f32;
    if (new_aspect - old_aspect).abs() / old_aspect >= 0.02 {
        return true;
    }
    if secs_since_last_resize < RENDER_TARGET_RESIZE_MIN_SECS {
        return false;
    }
    let dw = (new.0 as f32 - old.0 as f32).abs() / old.0 as f32;
    let dh = (new.1 as f32 - old.1 as f32).abs() / old.1 as f32;
    dw >= 0.08 || dh >= 0.08
}

/// Berapa lama ukuran kandidat harus stabil sebelum resize.
pub const RENDER_TARGET_STABLE_SECS: f32 = 1.0;

/// Gerbang resize render target: kandidat ukuran harus sama
/// terus selama [`RENDER_TARGET_STABLE_SECS`], window fokus dan
/// ukurannya masuk akal, baru resize boleh jalan (tetap tunduk
/// rem jeda [`render_target_resize_due`]).
///
/// Ini mencegah resize saat Android membuat ulang surface/
/// activity atau orientasi/fullscreen belum stabil: ukuran
/// transien yang berubah-ubah tidak pernah mencapai stabil,
/// jadi tidak ada alokasi/bebas tekstur+descriptor beruntun di
/// tengah lifecycle recreation.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RenderTargetResizeGate {
    candidate: Option<(u32, u32)>,
    candidate_since_secs: f32,
    last_resize_secs: Option<f32>,
}

impl RenderTargetResizeGate {
    pub fn observe(
        &mut self,
        old: (u32, u32),
        new: (u32, u32),
        window_physical: (u32, u32),
        window_focused: bool,
        now_secs: f32,
    ) -> bool {
        if !now_secs.is_finite() || old == new {
            self.candidate = None;
            return false;
        }
        if !window_focused || !plausible_window_size(window_physical.0, window_physical.1) {
            self.candidate = None;
            return false;
        }
        if self.candidate != Some(new) {
            self.candidate = Some(new);
            self.candidate_since_secs = now_secs;
            return false;
        }
        if now_secs - self.candidate_since_secs < RENDER_TARGET_STABLE_SECS {
            return false;
        }
        let secs_since = self
            .last_resize_secs
            .map(|last| now_secs - last)
            .unwrap_or(f32::INFINITY);
        if !render_target_resize_due(old, new, secs_since) {
            return false;
        }
        self.candidate = None;
        self.last_resize_secs = Some(now_secs);
        true
    }
}

/// Pasang/hapus texture target kamera 3D sesuai skala render preset.
/// Saat skala < 1.0 (Rendah 0.75x), kamera 3D menggambar ke texture kecil dan
/// node [`WorldPreview`] menampilkannya fullscreen. Saat skala 1.0, kamera 3D
/// menggambar langsung ke window dan node preview disembunyikan.
#[allow(clippy::too_many_arguments)]
pub fn apply_render_target(
    settings: Res<Settings>,
    dynamic: Res<DynamicResolution>,
    render_target: Res<WorldRenderTarget>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut previews: Query<&mut Node, With<WorldPreview>>,
    mut cameras: Query<&mut RenderTarget, With<PlayerRenderCamera>>,
    mut ui_cameras: Query<&mut Camera, (With<WorldUiCamera>, Without<PlayerRenderCamera>)>,
    time: Res<Time>,
    dir: Option<Res<DataDir>>,
    mut resize_gate: Local<RenderTargetResizeGate>,
) {
    let Some(handle) = render_target.image.clone() else {
        return;
    };
    let Ok(mut target) = cameras.single_mut() else {
        return;
    };
    let scale = settings.effective_render_scale(&dynamic);
    let scaled = scale < 1.0;

    // GPU kelas bawah / mode aman: texture target tidak pernah
    // di-resize seumur sesi. Satu resize saja membebaskan +
    // mengalokasi ulang tekstur/depth/descriptor dan terbukti
    // panic fragmentasi pool di Mali-G52 (screenshot tahap
    // resize 304x216 -> 720x324 sesudah PR #20).
    if scaled
        && !settings.fixed_render_target()
        && let Ok(window) = windows.single()
    {
        let (width, height) =
            scaled_render_size(window.physical_width(), window.physical_height(), scale);
        let Some(old_size) = images
            .get(&handle)
            .map(|image| (image.width(), image.height()))
        else {
            return;
        };
        // Kandidat harus stabil, window fokus, dan ukuran fisik
        // masuk akal dulu; resize pertama sesi pun tidak boleh
        // mengejar ukuran transien Android.
        if resize_gate.observe(
            old_size,
            (width, height),
            (window.physical_width(), window.physical_height()),
            window.focused,
            time.elapsed_secs(),
        ) && let Some(mut image) = images.get_mut(&handle)
        {
            if let Some(dir) = &dir {
                crate::save::storage::write_breadcrumb(
                    &dir.0,
                    &format!(
                        "resize render target {}x{} -> {}x{}",
                        old_size.0, old_size.1, width, height
                    ),
                );
            }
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
    // Tetap 256 di semua preset ringan: ganti ukuran shadow map
    // = alokasi ulang tekstur/descriptor di tengah shift.
    if point_shadow_maps.size != 256 {
        point_shadow_maps.size = 256;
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
        let want = cascade_config(settings.graphics);
        if cascade.bounds != want.bounds {
            *cascade = want;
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
pub const AUTO_DOWNGRADE_FPS: f32 = 30.0;
/// Panjang satu jendela ukur auto-turun (detik).
pub const AUTO_DOWNGRADE_WINDOW_SECS: f32 = 1.5;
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
    crate::save::storage::write_breadcrumb(
        &dir.0,
        &format!("auto-turun preset grafik ke {lower:?}"),
    );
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

/// Sistem resolusi dinamis: hanya mengukur saat shift berjalan
/// (kamera 3D aktif), faktor dipakai `apply_render_target`.
fn dynamic_resolution_system(
    time: Res<Time>,
    settings: Res<Settings>,
    state: Res<State<crate::states::GameState>>,
    phase: Res<State<crate::states::ShiftPhase>>,
    mut dynamic: ResMut<DynamicResolution>,
) {
    // Target tetap (GPU lemah/mode aman): resolusi dinamis mati
    // total, faktor tidak pernah berubah dan tidak dipakai.
    let active = !settings.fixed_render_target()
        && crate::world::world_render_active(*state.get(), *phase.get());
    dynamic.observe(time.delta_secs(), settings.graphics, active);
}

/// Simpan pengaturan global setiap berubah.
pub fn persist_settings(settings: &Settings, dir: &DataDir) {
    if let Err(err) = save_settings(dir, settings) {
        warn!("gagal menyimpan pengaturan: {err}");
    }
}

/// Mode aman sesudah sesi sebelumnya force close: paksa preset
/// Rendah (merge mesh, tanpa bayangan/MSAA/point light, render
/// 0,50x) dan tandai auto-preset selesai agar tidak ditimpa lagi.
/// Pemain tetap bisa menaikkan preset manual sesudah game stabil.
pub fn apply_crash_safe_mode(settings: &mut Settings) {
    settings.graphics = GraphicsPreset::Low;
    settings.graphics_auto_applied = true;
    settings.crash_safe_mode = true;
}

/// Detik sesi harus stabil sebelum penanda crash-loop dihapus.
pub const STARTUP_STABLE_SECS: f32 = 20.0;

/// Keadaan penanda crash-loop sesi ini.
#[derive(Resource, Debug, Default)]
pub struct StartupGuard {
    key: Option<(crate::states::GameState, crate::states::ShiftPhase)>,
    stable_secs: f32,
    cleared: bool,
}

impl StartupGuard {
    /// Beri satu frame; kembalikan true tepat saat penanda boleh
    /// dihapus (stabil cukup lama di keadaan yang sama). Pindah
    /// keadaan (mis. masuk shift) mengulang hitungan dan meminta
    /// penanda ditulis ulang lewat `needs_rearm`.
    pub fn observe(
        &mut self,
        delta_secs: f32,
        key: (crate::states::GameState, crate::states::ShiftPhase),
    ) -> bool {
        if self.key != Some(key) {
            self.key = Some(key);
            self.stable_secs = 0.0;
            self.cleared = false;
            return false;
        }
        if self.cleared || !(0.0..=0.5).contains(&delta_secs) {
            return false;
        }
        self.stable_secs += delta_secs;
        if self.stable_secs >= STARTUP_STABLE_SECS {
            self.cleared = true;
            return true;
        }
        false
    }

    pub fn needs_rearm(&self) -> bool {
        !self.cleared && self.stable_secs == 0.0
    }
}

/// Tulis ulang penanda saat pindah keadaan, hapus sesudah stabil.
fn startup_guard_system(
    time: Res<Time>,
    state: Res<State<crate::states::GameState>>,
    phase: Res<State<crate::states::ShiftPhase>>,
    mut guard: ResMut<StartupGuard>,
    dir: Res<DataDir>,
) {
    let key = (*state.get(), *phase.get());
    let was_new_key = guard.key != Some(key);
    if guard.observe(time.delta_secs(), key) {
        clear_startup_guard(&dir);
        info!("sesi stabil {STARTUP_STABLE_SECS} detik, penanda crash-loop dihapus");
    } else if was_new_key {
        arm_startup_guard(&dir);
    }
}

/// Muat pengaturan saat startup lalu selaraskan bahasa aktif.
pub(crate) fn load_settings_startup(
    mut settings: ResMut<Settings>,
    mut locale: ResMut<Locale>,
    mut dynamic: ResMut<DynamicResolution>,
    dir: Res<DataDir>,
) {
    if let Some(loaded) = load_settings(&dir) {
        *settings = loaded.sanitized();
    }
    if previous_run_unclean(&dir) {
        // Sesi sebelumnya force close sebelum stabil: jangan
        // ulangi preset yang sama, masuk mode aman Rendah.
        apply_crash_safe_mode(&mut settings);
        persist_settings(&settings, &dir);
        if let Some(crumb) = read_breadcrumb(&dir) {
            warn!("tahap terakhir sebelum force close: {crumb}");
        }
        match read_crash_log(&dir) {
            Some(log) => {
                warn!("sesi sebelumnya force close, mode aman Rendah. Panic terakhir: {log}")
            }
            None => warn!(
                "sesi sebelumnya berakhir tidak bersih (tanpa panic tercatat;                  kemungkinan OOM/driver dibunuh sistem), mode aman Rendah"
            ),
        }
    }
    if settings.crash_safe_mode {
        // Mulai dari resolusi dinamis terendah; naik hanya bila
        // FPS nyata terbukti tinggi (lihat DynamicResolution).
        dynamic.set_factor(GraphicsPreset::Low.dynamic_min_factor());
    }
    arm_startup_guard(&dir);
    locale.set_lang(settings.lang);
}

/// Tegakkan keamanan GPU kelas bawah pada pengaturan tersimpan.
/// Kembalikan true bila ada yang berubah (perlu disimpan).
///
/// Bukti screenshot crash sesudah PR #18: tahap "memuat model
/// models/kursi-noc.gltf#Scene0" + panic descriptor yang sama.
/// Jalur itu persis preset Tinggi tersimpan: hanya Tinggi yang
/// memuat scene glTF asli, Rendah/Sedang memuat .mergedbin.
/// Auto-preset lama hanya jalan sekali (`graphics_auto_applied`),
/// jadi preset Tinggi manual/file lama tidak pernah dikoreksi.
/// Sekarang tiap startup: GPU kelas bawah ditandai `weak_gpu`,
/// preset Tinggi diturunkan ke Rendah + mode aman, dan siklus
/// manual tidak bisa masuk Tinggi lagi (lihat cycle_graphics).
pub fn enforce_weak_gpu_safety(settings: &mut Settings, class: GpuClass) -> bool {
    let weak = class.recommended_preset() == GraphicsPreset::Low;
    let mut changed = false;
    if settings.weak_gpu != weak {
        settings.weak_gpu = weak;
        changed = true;
    }
    if !settings.graphics_auto_applied {
        settings.graphics = class.recommended_preset();
        settings.graphics_auto_applied = true;
        if weak {
            settings.crash_safe_mode = true;
        }
        changed = true;
    } else if weak && settings.graphics == GraphicsPreset::High {
        settings.graphics = GraphicsPreset::Low;
        settings.crash_safe_mode = true;
        changed = true;
    }
    changed
}

/// Terapkan preset aman berdasarkan GPU sesudah adapter render
/// diketahui, dan tegakkan larangan preset Tinggi di GPU kelas
/// bawah pada SETIAP startup (bukan sekali saja).
fn apply_gpu_preset_once(
    adapter: Option<Res<bevy::render::renderer::RenderAdapterInfo>>,
    mut settings: ResMut<Settings>,
    dir: Res<DataDir>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    let Some(adapter) = adapter else {
        return;
    };
    *done = true;
    let class = classify_gpu(&adapter.name);
    if enforce_weak_gpu_safety(&mut settings, class) {
        persist_settings(&settings, &dir);
    }
    info!(
        "GPU {} ({:?}, backend {:?}): preset {:?}, weak_gpu {}",
        adapter.name, class, adapter.backend, settings.graphics, settings.weak_gpu
    );
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        // Ukuran shadow map awal langsung yang ringan: bawaan
        // Bevy lebih besar, dan apply_graphics_settings frame
        // pertama akan mengecilkan = alokasi ulang tekstur +
        // descriptor sebelum shift mulai. Preset Tinggi (GPU
        // kuat) tetap menaikkannya sekali lewat apply.
        app.insert_resource(DirectionalLightShadowMap { size: 512 })
            .insert_resource(PointLightShadowMap { size: 256 })
            .init_resource::<Settings>()
            .init_resource::<AutoDowngrade>()
            .init_resource::<DynamicResolution>()
            .init_resource::<WorldRenderTarget>()
            .init_resource::<StartupGuard>()
            .add_systems(Startup, load_settings_startup)
            .add_systems(
                Update,
                apply_graphics_settings.run_if(resource_changed::<Settings>),
            )
            .add_systems(
                Update,
                apply_render_target.run_if(resource_exists::<Assets<Image>>),
            )
            .add_systems(Update, auto_downgrade_system)
            .add_systems(Update, dynamic_resolution_system)
            .add_systems(Update, apply_gpu_preset_once)
            .add_systems(Update, startup_guard_system);
    }
}
