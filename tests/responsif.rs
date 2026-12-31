//! Responsif klik + layout layar pendek (laporan HP 1 Jan 2027):
//! klik terasa lambat terbuka dan homepage terpotong atas/bawah.

use it_sims::states::{GameState, ShiftPhase};
use it_sims::ui::responsive_ui_scale;
use it_sims::world::world_render_active;

#[test]
fn ui_scale_fits_short_phone_landscape() {
    // Kanvas desain persis: skala 1.
    assert_eq!(responsive_ui_scale(1280.0, 720.0), 1.0);
    // HP landscape density tinggi: ukuran logis pendek, UI mengecil
    // mengikuti tinggi agar tidak terpotong atas/bawah.
    let phone = responsive_ui_scale(873.0, 393.0);
    assert!(phone < 0.56, "skala HP pendek harus < 0,56, dapat {phone}");
    assert!(720.0 * phone <= 393.0 + 0.01);
    // Layar lebih besar tidak diperbesar melewati desain.
    assert_eq!(responsive_ui_scale(1920.0, 1080.0), 1.0);
    // Ukuran tidak valid aman.
    assert_eq!(responsive_ui_scale(0.0, 0.0), 1.0);
}

#[test]
fn world_3d_only_renders_during_working_shift() {
    assert!(world_render_active(GameState::Shift, ShiftPhase::Working));
    // Menu/briefing/jeda/rekap tertutup UI: 3D tidak digambar.
    assert!(!world_render_active(
        GameState::MainMenu,
        ShiftPhase::Working
    ));
    assert!(!world_render_active(GameState::Shift, ShiftPhase::Briefing));
    assert!(!world_render_active(GameState::Shift, ShiftPhase::Paused));
    assert!(!world_render_active(GameState::Shift, ShiftPhase::Recap));
}
