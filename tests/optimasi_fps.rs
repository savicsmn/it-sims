//! Uji optimisasi preset Sedang target ~60 FPS di Helio G85/Mali-G52
//! (Oppo A58 4G): tanpa MSAA, render 0,85x + resolusi dinamis,
//! cascade/lampu dikurangi, anggaran piksel jauh di bawah native.

use bevy::prelude::*;

use it_sims::settings::{DynamicResolution, GraphicsPreset, cascade_config, scaled_render_size};

#[test]
fn preset_sedang_ringan_untuk_mali() {
    let m = GraphicsPreset::Medium;
    assert_eq!(m.msaa(), Msaa::Off);
    assert!(!m.fxaa_enabled());
    assert_eq!(m.render_scale(), 0.65);
    assert_eq!(m.shadow_cascades(), 1);
    assert_eq!(m.point_lights(), 0);
    assert_eq!(m.anisotropy(), 2);
    assert!(!m.shadows_enabled());
    // Tinggi tidak ikut diturunkan.
    assert_eq!(GraphicsPreset::High.msaa(), Msaa::Sample4);
    assert_eq!(GraphicsPreset::High.render_scale(), 1.0);
}

#[test]
fn anggaran_piksel_sedang_jauh_di_bawah_native_msaa4() {
    // Oppo A58 4G landscape 2400x1080.
    let native_samples = 2400u64 * 1080 * 4; // MSAA 4x lama
    let (w, h) = scaled_render_size(2400, 1080, GraphicsPreset::Medium.render_scale());
    let medium_pixels = u64::from(w) * u64::from(h);
    assert_eq!((w, h), (1560, 702));
    // Sampel fragment turun lebih dari 5x dibanding native MSAA 4x.
    assert!(
        medium_pixels * 5 < native_samples,
        "{medium_pixels} vs {native_samples}"
    );
}

#[test]
fn resolusi_dinamis_turun_dan_naik_berbatas() {
    let mut dyn_res = DynamicResolution::default();
    let preset = GraphicsPreset::Medium;
    assert_eq!(dyn_res.factor(), 1.0);
    // 30 FPS selama jendela ukur: faktor turun satu langkah.
    for _ in 0..60 {
        dyn_res.observe(1.0 / 30.0, preset, true);
    }
    assert!(dyn_res.factor() < 1.0);
    // Terus lambat: mentok di batas bawah preset, tidak lebih.
    for _ in 0..60 * 30 {
        dyn_res.observe(1.0 / 30.0, preset, true);
    }
    assert_eq!(dyn_res.factor(), preset.dynamic_min_factor());
    assert!((dyn_res.effective_scale(preset) - 0.65 * 0.60).abs() < 1e-6);
    // 60 FPS berkelanjutan: naik kembali sampai 1,0, tidak lebih.
    for _ in 0..60 * 30 {
        dyn_res.observe(1.0 / 60.0, preset, true);
    }
    assert_eq!(dyn_res.factor(), 1.0);
    // Tidak aktif (menu): faktor tidak berubah.
    for _ in 0..60 * 5 {
        assert!(!dyn_res.observe(1.0 / 30.0, preset, false));
    }
    assert_eq!(dyn_res.factor(), 1.0);
}

#[test]
fn cascade_bayangan_sesuai_ukuran_ruangan() {
    let config = cascade_config(GraphicsPreset::Medium);
    assert_eq!(config.bounds.len(), 1);
    assert!(*config.bounds.last().unwrap() <= 20.1);
    let high = cascade_config(GraphicsPreset::High);
    assert_eq!(high.bounds.len(), 4);
    assert!(*high.bounds.last().unwrap() <= 20.1);
}
