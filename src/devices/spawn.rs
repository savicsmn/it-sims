//! Pemuat model glTF ke ruangan dan helper LED.

use bevy::prelude::*;

use super::catalog::DeviceCatalog;
use super::led::{LedKind, LedMaterials};

/// Spawn satu model katalog sebagai `SceneRoot` (skala 1.0, satuan meter).
pub fn spawn_device(
    commands: &mut Commands,
    asset_server: &AssetServer,
    catalog: &DeviceCatalog,
    id: &str,
    transform: Transform,
) -> Entity {
    let spec = catalog.require(id);
    let _ = asset_server;
    commands
        .spawn((
            crate::world::merge::DeferredModel(spec.scene_path()),
            transform,
            Visibility::Inherited,
        ))
        .id()
}

/// Spawn LED kecil di depan perangkat. Mesh LED dibagi bersama oleh semua LED.
pub fn spawn_led(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    materials: &LedMaterials,
    kind: LedKind,
    position: Vec3,
) -> Entity {
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(materials.normal.clone()),
            Transform::from_translation(position),
            kind,
        ))
        .id()
}
