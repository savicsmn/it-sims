//! Tampilan FPS di HUD shift (permintaan pengguna 1 Jan 2027):
//! kecil di pojok, update per detik, bisa dimatikan di pengaturan,
//! dan tidak memblokir klik.

use std::time::Duration;

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use it_sims::i18n::Locale;
use it_sims::save::ActiveGame;
use it_sims::save::storage::DataDir;
use it_sims::settings::Settings;
use it_sims::states::{GameState, ShiftPhase};
use it_sims::tutorial::TutorialState;
use it_sims::ui::actions::{PendingAction, UiAction};
use it_sims::ui::hud::{FpsMeter, FpsText, refresh_fps, spawn_hud};
use it_sims::ui::menus::{NewCharacter, NewCharacterError, SettingsReturn, handle_menu_actions};

#[test]
fn fps_meter_updates_once_per_second() {
    let mut meter = FpsMeter::default();
    // 59 frame dalam <1 detik: teks belum diperbarui.
    for _ in 0..59 {
        assert_eq!(meter.observe(1.0 / 60.0), None);
    }
    // Frame ke-60 menutup jendela satu detik: 60 FPS.
    assert_eq!(meter.observe(1.0 / 60.0), Some(60));
    // Jendela berikutnya mulai dari nol.
    assert_eq!(meter.observe(0.5), None);
    assert_eq!(meter.observe(0.5), Some(2));
    // Delta tidak wajar diabaikan, bukan membuat angka runtuh.
    assert_eq!(meter.observe(0.0), None);
    assert_eq!(meter.observe(f32::NAN), None);
}

#[test]
fn fps_label_shows_in_shift_and_hides_when_disabled() {
    let mut app = App::new();
    app.add_plugins(StatesPlugin);
    app.init_state::<GameState>();
    app.init_state::<ShiftPhase>();
    app.init_resource::<Settings>();
    app.insert_resource(Time::<()>::default());
    app.add_systems(Startup, spawn_hud);
    app.add_systems(Update, refresh_fps);
    app.update();

    // Di luar shift label tersembunyi dan tidak memblokir klik.
    {
        let mut query = app
            .world_mut()
            .query_filtered::<(&Node, &Pickable), With<FpsText>>();
        let (node, pickable) = query.single(app.world()).expect("label FPS ada");
        assert_eq!(node.display, Display::None);
        assert!(!pickable.should_block_lower);
        assert!(!pickable.is_hoverable);
    }

    // Masuk shift fase Working: label tampil, angka muncul
    // sesudah jendela satu detik (2 frame x 0,5 detik = 2 FPS).
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Shift);
    app.world_mut()
        .resource_mut::<NextState<ShiftPhase>>()
        .set(ShiftPhase::Working);
    app.update();
    app.update();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(500));
    app.update();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(500));
    app.update();
    {
        let mut query = app
            .world_mut()
            .query_filtered::<(&Node, &Text), With<FpsText>>();
        let (node, text) = query.single(app.world()).expect("label FPS ada");
        assert_eq!(node.display, Display::Flex);
        assert_eq!(text.as_str(), "FPS 2");
    }

    // Dimatikan di pengaturan: label hilang lagi.
    app.world_mut().resource_mut::<Settings>().show_fps = false;
    app.update();
    let mut query = app.world_mut().query_filtered::<&Node, With<FpsText>>();
    let node = query.single(app.world()).expect("label FPS ada");
    assert_eq!(node.display, Display::None);
}

#[test]
fn fps_setting_defaults_on_and_toggle_works() {
    assert!(Settings::default().show_fps);

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin));
    app.init_state::<GameState>();
    app.init_state::<ShiftPhase>();
    app.init_resource::<PendingAction>();
    app.init_resource::<Settings>();
    app.init_resource::<Locale>();
    app.insert_resource(DataDir(std::env::temp_dir()));
    app.init_resource::<ActiveGame>();
    app.init_resource::<NewCharacter>();
    app.init_resource::<NewCharacterError>();
    app.init_resource::<SettingsReturn>();
    app.init_resource::<TutorialState>();
    app.add_systems(Update, handle_menu_actions);

    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Settings);
    app.update();
    app.update();
    app.world_mut()
        .resource_mut::<PendingAction>()
        .push(UiAction::SettingsFpsToggle);
    app.update();
    assert!(!app.world().resource::<Settings>().show_fps);
}
