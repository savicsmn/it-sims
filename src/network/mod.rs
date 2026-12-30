//! Mesin jaringan murni (tanpa ketergantungan Bevy UI): model, validasi,
//! simulasi, dan penjelasan mentor.

use bevy::prelude::*;

pub mod explain;
pub mod model;
pub mod simulate;
pub mod validate;

use model::RouterConfig;

/// Plugin jaringan: resource config router tepi. Logika validasi tetap murni
/// dan dapat diuji tanpa menjalankan Bevy.
pub struct NetworkPlugin;

impl Plugin for NetworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RouterConfig>();
    }
}
