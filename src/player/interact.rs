//! Deteksi objek interaktif dalam jarak dan sudut pandang.

use bevy::prelude::*;

use crate::player::controller::Player;
use crate::world::noc_room::ROUTER_CENTER;

/// Jarak maksimal interaksi router (meter, horizontal).
pub const INTERACT_DISTANCE: f32 = 2.3;
const INTERACT_DOT: f32 = 0.45;

/// Apakah pemain sedang dekat & menghadap router.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct InteractionState {
    pub router_in_range: bool,
}

/// Perbarui status interaksi tiap frame.
pub fn update_interaction_target(
    player: Query<(&Player, &Transform)>,
    mut interaction: ResMut<InteractionState>,
) {
    let Ok((look, transform)) = player.single() else {
        interaction.router_in_range = false;
        return;
    };
    let eye = transform.translation;
    let to = Vec3::new(ROUTER_CENTER.x - eye.x, 0.0, ROUTER_CENTER.z - eye.z);
    let dist = to.length();
    let forward = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
    let facing = if dist > 0.001 {
        forward.dot(to / dist) > INTERACT_DOT
    } else {
        false
    };
    interaction.router_in_range = dist <= INTERACT_DISTANCE && facing;
}
