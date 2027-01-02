//! Regresi churn alokasi/bebas GPU sesudah PR #18 masih force
//! close di Oppo A58: resize render target beruntun, ganti ukuran
//! shadow map saat auto-turun, dan pacing load model.

use it_sims::settings::{GraphicsPreset, RENDER_TARGET_RESIZE_MIN_SECS, render_target_resize_due};
use it_sims::world::merge::load_interval_secs;

#[test]
fn resize_render_target_direm_jeda_dan_ambang() {
    let old = (1200, 540);
    // Perubahan kecil resolusi dinamis (5%) tidak me-resize.
    assert!(!render_target_resize_due(old, (1140, 513), 60.0));
    // Perubahan besar tetapi jeda belum lewat tidak me-resize.
    assert!(!render_target_resize_due(
        old,
        (900, 405),
        RENDER_TARGET_RESIZE_MIN_SECS - 0.1
    ));
    // Perubahan besar sesudah jeda boleh resize sekali.
    assert!(render_target_resize_due(
        old,
        (900, 405),
        RENDER_TARGET_RESIZE_MIN_SECS
    ));
    // Ukuran sama tidak pernah resize.
    assert!(!render_target_resize_due(old, old, 60.0));
}

#[test]
fn auto_turun_sedang_ke_rendah_tidak_ganti_shadow_map() {
    assert_eq!(
        GraphicsPreset::Low.shadow_map_size(),
        GraphicsPreset::Medium.shadow_map_size()
    );
}

#[test]
fn pacing_load_model_mode_aman_paling_lambat() {
    assert!(load_interval_secs(true) > load_interval_secs(false));
    assert!(load_interval_secs(true) >= 0.35);
}

#[test]
fn preset_tinggi_tersimpan_di_mali_dipaksa_aman() {
    use it_sims::settings::{GpuClass, Settings, enforce_weak_gpu_safety};
    // Keadaan persis bukti screenshot: preset Tinggi tersimpan,
    // auto-preset sudah pernah jalan, GPU Mali-G52.
    let mut settings = Settings {
        graphics: GraphicsPreset::High,
        graphics_auto_applied: true,
        ..Default::default()
    };
    assert!(enforce_weak_gpu_safety(&mut settings, GpuClass::MaliLow));
    assert!(settings.weak_gpu);
    assert_eq!(settings.graphics, GraphicsPreset::Low);
    assert!(settings.crash_safe_mode);
    assert!(settings.merged_models_only());
    // Siklus manual tidak bisa masuk Tinggi lagi di GPU lemah.
    settings.cycle_graphics();
    assert_eq!(settings.graphics, GraphicsPreset::Medium);
    settings.cycle_graphics();
    assert_eq!(settings.graphics, GraphicsPreset::Low);
    assert!(settings.merged_models_only());
}

#[test]
fn gpu_kuat_tetap_boleh_tinggi() {
    use it_sims::settings::{GpuClass, Settings, enforce_weak_gpu_safety};
    let mut settings = Settings {
        graphics: GraphicsPreset::High,
        graphics_auto_applied: true,
        ..Default::default()
    };
    enforce_weak_gpu_safety(&mut settings, GpuClass::Adreno);
    assert!(!settings.weak_gpu);
    assert_eq!(settings.graphics, GraphicsPreset::High);
    assert!(!settings.merged_models_only());
}

#[test]
fn resize_menunggu_ukuran_stabil_dan_window_masuk_akal() {
    use it_sims::settings::{RENDER_TARGET_STABLE_SECS, RenderTargetResizeGate};
    let mut gate = RenderTargetResizeGate::default();
    let old = (512, 364);
    let new = (720, 324);
    // Kandidat pertama belum stabil: tidak resize.
    assert!(!gate.observe(old, new, (2400, 1080), true, 0.0));
    assert!(!gate.observe(
        old,
        new,
        (2400, 1080),
        true,
        RENDER_TARGET_STABLE_SECS - 0.1
    ));
    // Stabil penuh: resize sekali.
    assert!(gate.observe(old, new, (2400, 1080), true, RENDER_TARGET_STABLE_SECS));
    // Ukuran transien kecil / window tidak fokus tidak pernah resize.
    let mut gate = RenderTargetResizeGate::default();
    assert!(!gate.observe(old, new, (608, 432), true, 0.0));
    assert!(!gate.observe(old, new, (608, 432), true, 60.0));
    assert!(!gate.observe(old, new, (2400, 1080), false, 61.0));
    assert!(!gate.observe(old, new, (2400, 1080), false, 120.0));
    // Portrait transien dan window raksasa juga bukan dasar resize.
    assert!(!gate.observe(old, new, (720, 1600), true, 180.0));
    assert!(!gate.observe(old, new, (8192, 4096), true, 240.0));
    // Kandidat berubah-ubah (lifecycle recreation) mereset stabil.
    let mut gate = RenderTargetResizeGate::default();
    assert!(!gate.observe(old, new, (2400, 1080), true, 0.0));
    assert!(!gate.observe(old, (800, 360), (2400, 1080), true, 0.9));
    assert!(!gate.observe(old, new, (2400, 1080), true, 1.8));
    assert!(gate.observe(old, new, (2400, 1080), true, 2.8));
}

#[test]
fn target_tetap_gpu_lemah_tidak_pernah_resize() {
    use bevy::camera::RenderTarget;
    use bevy::prelude::*;
    use bevy::render::render_resource::TextureFormat;
    use bevy::window::{PrimaryWindow, WindowResolution};
    use it_sims::settings::{
        DynamicResolution, PlayerRenderCamera, Settings, WorldPreview, WorldRenderTarget,
        WorldUiCamera, apply_render_target, initial_render_target_size,
    };

    // Ukuran awal jalur tetap masuk akal walau window transien.
    let weak_low = Settings {
        graphics: GraphicsPreset::Low,
        weak_gpu: true,
        ..Default::default()
    };
    assert!(weak_low.fixed_render_target());
    assert_eq!(
        initial_render_target_size(Some((608, 432)), &weak_low),
        (960, 540)
    );
    assert_eq!(
        initial_render_target_size(Some((2400, 1080)), &weak_low),
        (1200, 540)
    );
    // Faktor resolusi dinamis diabaikan jalur tetap.
    let mut dynamic = DynamicResolution::default();
    dynamic.set_factor(0.60);
    assert_eq!(weak_low.effective_render_scale(&dynamic), 0.50);

    // Bukti screenshot sesudah PR #20: resize 304x216 -> 720x324
    // panic descriptor. Di GPU lemah resize itu tidak boleh
    // terjadi sama sekali, berapa lama pun kandidat stabil dan
    // seberapa jauh window/faktor dinamis berubah.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins.build().disable::<bevy::time::TimePlugin>());
    app.init_resource::<Assets<Image>>();
    app.insert_resource(weak_low);
    app.insert_resource(WorldRenderTarget::default());
    app.insert_resource(dynamic);
    app.insert_resource(Time::<()>::default());
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(2400, 1080),
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    let handle = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::new_target_texture(
            960,
            540,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
    app.world_mut().resource_mut::<WorldRenderTarget>().image = Some(handle.clone());
    app.world_mut().spawn((
        Camera::default(),
        RenderTarget::Window(bevy::window::WindowRef::Primary),
        PlayerRenderCamera,
    ));
    app.world_mut().spawn((
        Node::default(),
        ImageNode::new(handle.clone()),
        WorldPreview,
    ));
    app.world_mut().spawn((Camera::default(), WorldUiCamera));
    app.add_systems(Update, apply_render_target);

    for secs in [2, 30, 120] {
        app.update();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(secs));
        app.update();
        let images = app.world().resource::<Assets<Image>>();
        let image = images.get(&handle).unwrap();
        assert_eq!((image.width(), image.height()), (960, 540));
    }
    // Window berubah ukuran pun target tetap.
    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .resolution = WindowResolution::new(1600, 720);
    app.update();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs(120));
    app.update();
    let images = app.world().resource::<Assets<Image>>();
    let image = images.get(&handle).unwrap();
    assert_eq!((image.width(), image.height()), (960, 540));
}

#[test]
fn event_loop_hanya_diklaim_sekali_seumur_proses() {
    use std::sync::atomic::AtomicBool;
    let started = AtomicBool::new(false);
    assert!(it_sims::claim_process_start(&started));
    // Pemanggilan main kedua (activity dibuat ulang) ditolak
    // sebelum membangun App/event loop lagi: tidak ada panic
    // RecreationAttempt.
    assert!(!it_sims::claim_process_start(&started));
    assert!(!it_sims::claim_process_start(&started));
}
