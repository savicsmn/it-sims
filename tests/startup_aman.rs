//! Regresi: force close langsung saat dibuka di Oppo A58
//! sesudah prioritas wgpu diganti WebGPU + backend GL.
//! Startup Android harus memakai Vulkan dan limit adapter asli.

use bevy::render::settings::{Backends, WgpuSettingsPriority};
use it_sims::safe_android_wgpu_settings;

#[test]
fn startup_android_vulkan_dan_limit_adapter() {
    // Env diagnosis tidak dipakai di CI; abaikan bila disetel.
    if std::env::var_os("WGPU_BACKEND").is_some() {
        return;
    }
    let settings = safe_android_wgpu_settings();
    assert_eq!(settings.backends, Some(Backends::VULKAN));
    assert!(matches!(
        settings.priority,
        WgpuSettingsPriority::Functionality
    ));
    // Fitur bawaan Bevy tidak boleh dikosongkan.
    assert!(!settings.features.is_empty());
}

use it_sims::save::storage::{
    DataDir, arm_startup_guard, clear_startup_guard, previous_run_unclean, read_breadcrumb,
    read_crash_log, write_breadcrumb, write_crash_log,
};
use it_sims::settings::{GraphicsPreset, Settings, StartupGuard, apply_crash_safe_mode};
use it_sims::states::{GameState, ShiftPhase};

fn dir_sementara(nama: &str) -> DataDir {
    let dir = std::env::temp_dir().join(format!("it-sims-{nama}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    DataDir(dir)
}

#[test]
fn penanda_crash_loop_memicu_mode_aman_rendah() {
    let dir = dir_sementara("guard");
    assert!(!previous_run_unclean(&dir));
    arm_startup_guard(&dir);
    assert!(
        previous_run_unclean(&dir),
        "sesi crash meninggalkan penanda"
    );
    let mut settings = Settings {
        graphics: GraphicsPreset::High,
        ..Settings::default()
    };
    apply_crash_safe_mode(&mut settings);
    assert_eq!(settings.graphics, GraphicsPreset::Low);
    assert!(settings.graphics_auto_applied);
    assert!(settings.crash_safe_mode, "mode aman agresif persisten");
    clear_startup_guard(&dir);
    assert!(!previous_run_unclean(&dir));
    let _ = std::fs::remove_dir_all(&dir.0);
}

#[test]
fn guard_hanya_bersih_sesudah_stabil_di_keadaan_sama() {
    let mut guard = StartupGuard::default();
    let menu = (GameState::MainMenu, ShiftPhase::Briefing);
    let shift = (GameState::Shift, ShiftPhase::Working);
    assert!(!guard.observe(0.1, menu));
    // Pindah ke shift mengulang hitungan.
    assert!(!guard.observe(0.1, shift));
    for _ in 0..199 {
        assert!(!guard.observe(0.1, shift));
    }
    assert!(guard.observe(0.1, shift), "20 detik stabil membersihkan");
    assert!(!guard.observe(0.1, shift), "hanya sekali");
}

#[test]
fn log_panic_tersimpan_untuk_startup_berikutnya() {
    let dir = dir_sementara("crashlog");
    assert!(read_crash_log(&dir).is_none());
    write_crash_log(&dir.0, "panicked at src/world/merge.rs: contoh");
    assert!(read_crash_log(&dir).unwrap().contains("merge.rs"));
    let _ = std::fs::remove_dir_all(&dir.0);
}

#[test]
fn breadcrumb_mencatat_tahap_terakhir_sebelum_crash() {
    let dir = dir_sementara("breadcrumb");
    assert!(read_breadcrumb(&dir).is_none());
    write_breadcrumb(
        &dir.0,
        "merge model models/rack.glb (31 primitive, akar ke-7)",
    );
    assert!(read_breadcrumb(&dir).unwrap().contains("akar ke-7"));
    let _ = std::fs::remove_dir_all(&dir.0);
}
