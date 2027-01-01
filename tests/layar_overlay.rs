//! Regresi audit layar/overlay sesudah bug briefing (1 Jan 2027):
//! dialog jeda menutupi tutorial, tombol Menu Utama briefing ditelan
//! handler menu, tombol mute pengaturan tidak pernah diambil, dan
//! resume jeda me-reset posisi pemain.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use it_sims::i18n::Locale;
use it_sims::player::controller::Player;
use it_sims::player::controller::reset_player_on_shift_start;
use it_sims::save::ActiveGame;
use it_sims::save::storage::DataDir;
use it_sims::settings::Settings;
use it_sims::shift::recap::LastRecap;
use it_sims::states::{GameState, ShiftPhase};
use it_sims::tutorial::TutorialState;
use it_sims::ui::actions::{PendingAction, UiAction};
use it_sims::ui::dialogs::{FiredUi, PauseUi, RecapUi, sync_phase_dialogs};
use it_sims::ui::menus::{NewCharacter, NewCharacterError, SettingsReturn, handle_menu_actions};

fn count<T: Component>(app: &mut App) -> usize {
    app.world_mut()
        .query_filtered::<Entity, With<T>>()
        .iter(app.world())
        .count()
}

fn set_state(app: &mut App, state: GameState) {
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(state);
    app.update();
    app.update();
}

fn set_phase(app: &mut App, phase: ShiftPhase) {
    app.world_mut()
        .resource_mut::<NextState<ShiftPhase>>()
        .set(phase);
    app.update();
    app.update();
}

#[test]
fn phase_dialogs_follow_state_and_phase_exactly() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin));
    app.init_state::<GameState>();
    app.init_state::<ShiftPhase>();
    app.init_resource::<Locale>();
    app.init_resource::<LastRecap>();
    app.init_resource::<ActiveGame>();
    app.add_systems(Update, sync_phase_dialogs);
    app.update();
    app.update();
    assert_eq!(count::<PauseUi>(&mut app), 0);
    assert_eq!(count::<RecapUi>(&mut app), 0);
    assert_eq!(count::<FiredUi>(&mut app), 0);

    set_state(&mut app, GameState::Shift);
    set_phase(&mut app, ShiftPhase::Paused);
    assert_eq!(count::<PauseUi>(&mut app), 1);

    // Jeda -> tutorial: dialog jeda tidak boleh tertinggal di atas
    // tutorial dan menelan kliknya.
    set_state(&mut app, GameState::Tutorial);
    assert_eq!(count::<PauseUi>(&mut app), 0);

    // Kembali ke jeda: muncul lagi tepat satu.
    set_state(&mut app, GameState::Shift);
    assert_eq!(count::<PauseUi>(&mut app), 1);

    set_phase(&mut app, ShiftPhase::Recap);
    assert_eq!(count::<PauseUi>(&mut app), 0);
    assert_eq!(count::<RecapUi>(&mut app), 1);

    // Beli alat/rack di rekap mengubah uang: rekap dibangun ulang
    // (label dimiliki/uang segar), tetap tepat satu root.
    let before = app
        .world_mut()
        .query_filtered::<Entity, With<RecapUi>>()
        .single(app.world())
        .unwrap();
    app.world_mut().resource_mut::<ActiveGame>().data.money += 1000;
    app.update();
    app.update();
    assert_eq!(count::<RecapUi>(&mut app), 1);
    let after = app
        .world_mut()
        .query_filtered::<Entity, With<RecapUi>>()
        .single(app.world())
        .unwrap();
    assert_ne!(before, after);

    set_state(&mut app, GameState::Fired);
    assert_eq!(count::<RecapUi>(&mut app), 0);
    assert_eq!(count::<FiredUi>(&mut app), 1);

    set_state(&mut app, GameState::MainMenu);
    assert_eq!(count::<FiredUi>(&mut app), 0);
}

#[test]
fn menu_handler_does_not_swallow_shift_go_main_menu_and_mute_works() {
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

    // Di Shift, GoMainMenu milik handler dialog: antrean utuh.
    set_state(&mut app, GameState::Shift);
    app.world_mut()
        .resource_mut::<PendingAction>()
        .push(UiAction::GoMainMenu);
    app.update();
    assert!(!app.world().resource::<PendingAction>().is_empty());

    // Tombol mute di pengaturan benar-benar diambil dan bekerja.
    set_state(&mut app, GameState::Settings);
    let muted_before = app.world().resource::<Settings>().muted;
    app.world_mut()
        .resource_mut::<PendingAction>()
        .push(UiAction::SettingsMuteToggle);
    app.update();
    assert_ne!(app.world().resource::<Settings>().muted, muted_before);
}

#[test]
fn resume_from_pause_does_not_reset_player_position() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin));
    app.init_state::<GameState>();
    app.init_state::<ShiftPhase>();
    app.add_systems(Update, reset_player_on_shift_start);
    let player = app
        .world_mut()
        .spawn((
            Player {
                yaw: 1.0,
                pitch: 0.0,
            },
            Transform::from_xyz(3.0, 1.6, -2.0),
        ))
        .id();

    set_state(&mut app, GameState::Shift);
    set_phase(&mut app, ShiftPhase::Working);
    // Mulai shift dari briefing: posisi direset ke titik awal.
    let pos = app.world().get::<Transform>(player).unwrap().translation;
    assert!(pos.x.abs() < 1.0 && pos.z > 0.0, "pos awal: {pos:?}");

    // Jalan ke tempat lain, jeda, resume: posisi tidak berubah.
    app.world_mut()
        .get_mut::<Transform>(player)
        .unwrap()
        .translation = Vec3::new(3.0, 1.6, -2.0);
    set_phase(&mut app, ShiftPhase::Paused);
    set_phase(&mut app, ShiftPhase::Working);
    let pos = app.world().get::<Transform>(player).unwrap().translation;
    assert_eq!(pos, Vec3::new(3.0, 1.6, -2.0));
}
