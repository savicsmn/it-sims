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
