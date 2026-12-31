//! Pemain orang pertama: kontrol sentuh dua tangan dan desktop.

pub mod controller;
pub mod hands;
pub mod interact;
pub mod touch;

use bevy::prelude::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(hands::HandsPlugin)
            .init_resource::<touch::TouchControls>()
            .init_resource::<interact::InteractionState>()
            .add_systems(
                OnEnter(crate::states::ShiftPhase::Working),
                controller::reset_player,
            )
            .add_systems(
                Update,
                (
                    touch::read_touch,
                    interact::update_interaction_target,
                    controller::update_cursor_grab,
                    controller::look_system,
                    controller::movement_system,
                    controller::escape_system,
                )
                    .chain(),
            );
    }
}
