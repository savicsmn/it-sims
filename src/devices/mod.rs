//! Katalog 58 aset, spawn glTF, dan LED indikator.

use bevy::prelude::*;

pub mod catalog;
pub mod led;
pub mod spawn;

pub use catalog::{DeviceCatalog, DeviceSpec};
pub use led::{LedKind, LedMaterials, NetworkStatus};

/// Plugin perangkat: memuat katalog tertanam, material LED, dan sistem LED.
pub struct DevicesPlugin;

impl Plugin for DevicesPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DeviceCatalog::load_or_fallback())
            .init_resource::<NetworkStatus>()
            .add_systems(Startup, led::prepare_led_materials)
            .add_systems(Update, led::update_led_colors);
    }
}
