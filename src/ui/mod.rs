//! HUD shift, menu, dialog, dan tema UI.

pub mod actions;
pub mod company_screens;
pub mod dialogs;
pub mod education_screens;
pub mod hud;
pub mod menus;
pub mod theme;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::save::{ActiveGame, storage::DataDir};
use crate::states::GameState;
use crate::ui::actions::PendingAction;
use crate::ui::hud::Toast;
use crate::ui::menus::{NewCharacter, NewCharacterError, SelectedSlot, SettingsReturn};
use crate::ui::theme::{HudUi, ScreenUi};

/// Skala UI responsif dari ukuran logis window.
///
/// Layout dirancang pada kanvas 1280x720. Di HP landscape ukuran logis
/// jauh lebih pendek (mis. 873x393 karena density tinggi), jadi UI
/// diskala mengikuti sisi yang paling sempit agar tidak ada konten
/// terpotong atas/bawah. Di layar besar skala tetap 1.
pub fn responsive_ui_scale(logical_width: f32, logical_height: f32) -> f32 {
    if logical_width <= 0.0 || logical_height <= 0.0 {
        return 1.0;
    }
    (logical_width / 1280.0)
        .min(logical_height / 720.0)
        .clamp(0.45, 1.0)
}

/// Terapkan skala UI mengikuti ukuran window (rotasi/resize ikut).
fn sync_ui_scale(windows: Query<&Window, With<PrimaryWindow>>, mut ui_scale: ResMut<UiScale>) {
    let Ok(window) = windows.single() else {
        return;
    };
    let target = responsive_ui_scale(window.width(), window.height());
    if (ui_scale.0 - target).abs() > 0.001 {
        ui_scale.0 = target;
    }
}

/// Saat Boot: langsung masuk menu utama.
fn boot_to_menu(mut next: ResMut<NextState<GameState>>) {
    next.set(GameState::MainMenu);
}

/// Keluar dari Shift ke menu: pastikan karakter tersimpan.
fn save_on_leaving_shift(mut active: ResMut<ActiveGame>, dir: Res<DataDir>) {
    if active.is_ready()
        && let Err(err) = active.save(&dir)
    {
        warn!("simpan saat keluar shift gagal: {err}");
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(education_screens::EducationScreensPlugin)
            .add_plugins(company_screens::CompanyScreensPlugin)
            .init_resource::<PendingAction>()
            .init_resource::<SelectedSlot>()
            .init_resource::<NewCharacter>()
            .init_resource::<NewCharacterError>()
            .init_resource::<SettingsReturn>()
            .init_resource::<Toast>()
            .init_resource::<crate::live_network::LiveNetwork>()
            .add_observer(theme::on_activate)
            .add_systems(OnEnter(GameState::Boot), boot_to_menu)
            .add_systems(OnEnter(GameState::MainMenu), menus::spawn_main_menu)
            .add_systems(OnEnter(GameState::SlotSelect), menus::spawn_slot_select)
            .add_systems(
                OnEnter(GameState::CharacterCreate),
                menus::spawn_character_create,
            )
            .add_systems(OnEnter(GameState::Settings), menus::spawn_settings)
            .add_systems(OnEnter(GameState::About), menus::spawn_about)
            .add_systems(OnEnter(GameState::Shift), hud::spawn_hud)
            .add_systems(
                OnExit(GameState::MainMenu),
                theme::despawn_marked::<ScreenUi>,
            )
            .add_systems(
                OnExit(GameState::SlotSelect),
                theme::despawn_marked::<ScreenUi>,
            )
            .add_systems(
                OnExit(GameState::CharacterCreate),
                theme::despawn_marked::<ScreenUi>,
            )
            .add_systems(
                OnExit(GameState::Settings),
                theme::despawn_marked::<ScreenUi>,
            )
            .add_systems(OnExit(GameState::About), theme::despawn_marked::<ScreenUi>)
            .add_systems(OnExit(GameState::Shift), theme::despawn_marked::<HudUi>)
            .add_systems(OnExit(GameState::Shift), save_on_leaving_shift)
            .add_systems(Update, sync_ui_scale)
            .add_systems(Update, theme::button_visuals)
            .add_systems(Update, menus::character_keyboard_input)
            .add_systems(Update, menus::handle_menu_actions)
            .add_systems(Update, menus::refresh_value_labels)
            .add_systems(Update, hud::refresh_hud)
            .add_systems(Update, hud::refresh_fps)
            .add_systems(Update, hud::refresh_joystick);
    }
}
