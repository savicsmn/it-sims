//! Regresi halaman Briefing Shift membeku/tidak bisa dipencet (HP,
//! 1 Jan 2027): briefing dulu di-spawn saat startup (fase default)
//! sebelum karakter dipilih, lalu HUD full-screen di-spawn sesudahnya
//! saat masuk Shift dan menutupi/memblokir tombol briefing.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use it_sims::i18n::Locale;
use it_sims::save::ActiveGame;
use it_sims::states::{GameState, ShiftPhase};
use it_sims::ui::dialogs::{BriefingUi, sync_briefing_ui};
use it_sims::ui::hud::spawn_hud;
use it_sims::ui::theme::HudUi;

fn briefing_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin));
    app.init_state::<GameState>();
    app.init_state::<ShiftPhase>();
    app.init_resource::<Locale>();
    app.init_resource::<ActiveGame>();
    app.add_systems(Update, sync_briefing_ui);
    app
}

fn briefing_count(app: &mut App) -> usize {
    app.world_mut()
        .query_filtered::<Entity, With<BriefingUi>>()
        .iter(app.world())
        .count()
}

#[test]
fn briefing_only_exists_inside_shift_briefing_phase() {
    let mut app = briefing_app();
    // Startup: GameState::Boot + ShiftPhase::Briefing (default).
    // Briefing tidak boleh muncul sebelum karakter dipilih.
    app.update();
    app.update();
    assert_eq!(briefing_count(&mut app), 0);

    // Masuk Shift fase Briefing: briefing muncul tepat satu.
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Shift);
    app.update();
    app.update();
    assert_eq!(briefing_count(&mut app), 1);

    // Mulai shift: briefing hilang, tidak menutupi gameplay.
    app.world_mut()
        .resource_mut::<NextState<ShiftPhase>>()
        .set(ShiftPhase::Working);
    app.update();
    app.update();
    assert_eq!(briefing_count(&mut app), 0);

    // Hari berikutnya kembali Briefing: muncul lagi tepat satu.
    app.world_mut()
        .resource_mut::<NextState<ShiftPhase>>()
        .set(ShiftPhase::Briefing);
    app.update();
    app.update();
    assert_eq!(briefing_count(&mut app), 1);

    // Keluar ke menu: briefing dibuang.
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::MainMenu);
    app.update();
    app.update();
    assert_eq!(briefing_count(&mut app), 0);
}

#[test]
fn hud_root_starts_hidden_and_never_blocks_clicks() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_systems(Startup, spawn_hud);
    app.update();

    let mut query = app
        .world_mut()
        .query_filtered::<(&Node, &Pickable), With<HudUi>>();
    let (node, pickable) = query.single(app.world()).expect("akar HUD ada");
    // Tersembunyi sampai refresh_hud menampilkannya saat Working/Paused,
    // dan akar full-screen-nya tidak menangkap klik tombol di bawahnya.
    assert_eq!(node.display, Display::None);
    assert!(!pickable.should_block_lower);
    assert!(!pickable.is_hoverable);
}
