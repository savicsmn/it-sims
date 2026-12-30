//! Mesin jaringan murni (tanpa ketergantungan Bevy UI): model, validasi,
//! simulasi, dan penjelasan mentor.

use bevy::prelude::*;

pub mod explain;
pub mod model;
pub mod simulate;
pub mod validate;

use model::{NetworkState, RouterConfig};

/// Plugin jaringan: resource `RouterConfig` (M1) dan `NetworkState` (M2).
/// Logika validasi dan simulasi tetap murni dan dapat diuji tanpa Bevy.
pub struct NetworkPlugin;

impl Plugin for NetworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RouterConfig>()
            .init_resource::<NetworkState>()
            .add_systems(Update, sync_router_config_to_graph);
    }
}

/// Sinkronkan perubahan `RouterConfig` (form M1) ke node `router-core` di graf.
fn sync_router_config_to_graph(router: Res<RouterConfig>, mut network: ResMut<NetworkState>) {
    if router.is_changed() {
        network.sync_from_router_config(&router);
    }
}
