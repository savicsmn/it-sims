//! Kompatibilitas GPU MediaTek (Mali/PowerVR) dan Snapdragon
//! (Adreno): klasifikasi adapter dan preset awal aman.

use it_sims::settings::{GpuClass, GraphicsPreset, Settings, classify_gpu};

#[test]
fn mali_kelas_bawah_mulai_rendah() {
    for name in ["Mali-G52", "Mali-G57 MC2", "Mali-G610", "Mali-G31"] {
        assert_eq!(classify_gpu(name), GpuClass::MaliLow, "{name}");
        assert_eq!(classify_gpu(name).recommended_preset(), GraphicsPreset::Low);
    }
    assert_eq!(classify_gpu("Mali-G720"), GpuClass::Mali);
    assert_eq!(
        classify_gpu("Mali-G720").recommended_preset(),
        GraphicsPreset::Medium
    );
}

#[test]
fn adreno_kelas_bawah_mulai_rendah() {
    for name in [
        "Adreno (TM) 610",
        "Adreno (TM) 619",
        "Adreno (TM) 642L",
        "Adreno (TM) 730",
    ] {
        assert_eq!(classify_gpu(name), GpuClass::AdrenoLow, "{name}");
        assert_eq!(classify_gpu(name).recommended_preset(), GraphicsPreset::Low);
    }
    // 720 lebih baru dari 730, mengikuti filter Bevy.
    assert_eq!(classify_gpu("Adreno (TM) 720"), GpuClass::Adreno);
    assert_eq!(classify_gpu("Adreno (TM) 740"), GpuClass::Adreno);
    assert_eq!(
        classify_gpu("Adreno (TM) 740").recommended_preset(),
        GraphicsPreset::Medium
    );
}

#[test]
fn mali_menengah_dan_immortalis_tidak_dihukum_rendah() {
    for name in ["Mali-G68", "Mali-G77", "Mali-G78", "Mali-G710"] {
        assert_eq!(classify_gpu(name), GpuClass::Mali, "{name}");
        assert_eq!(
            classify_gpu(name).recommended_preset(),
            GraphicsPreset::Medium
        );
    }
    assert_eq!(classify_gpu("Mali-Immortalis-G715"), GpuClass::Mali);
}

#[test]
fn exynos_xclipse_mulai_sedang() {
    for name in ["Samsung Xclipse 920", "Xclipse 940"] {
        assert_eq!(classify_gpu(name), GpuClass::Xclipse, "{name}");
        assert_eq!(
            classify_gpu(name).recommended_preset(),
            GraphicsPreset::Medium
        );
    }
}

#[test]
fn powervr_dan_tidak_dikenal() {
    assert_eq!(classify_gpu("PowerVR Rogue GE8320"), GpuClass::PowerVr);
    assert_eq!(
        classify_gpu("PowerVR Rogue GE8320").recommended_preset(),
        GraphicsPreset::Low
    );
    assert_eq!(classify_gpu("NVIDIA GeForce RTX 4060"), GpuClass::Other);
    assert_eq!(classify_gpu(""), GpuClass::Other);
}

#[test]
fn preset_rendah_aman_untuk_driver_lama() {
    let low = GraphicsPreset::Low;
    assert!(!low.fxaa_enabled());
    assert!(!low.shadows_enabled());
    assert_eq!(low.msaa(), bevy::prelude::Msaa::Off);
    assert_eq!(low.render_scale(), 0.50);
    assert_eq!(low.anisotropy(), 1);
    assert_eq!(low.point_lights(), 0);
}

#[test]
fn pilihan_manual_tidak_ditimpa_auto_preset() {
    let mut settings = Settings::default();
    assert!(!settings.graphics_auto_applied);
    settings.cycle_graphics();
    assert!(settings.graphics_auto_applied);
}
