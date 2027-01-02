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
