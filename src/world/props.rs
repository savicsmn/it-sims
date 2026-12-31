//! Prop ruangan dan helper spawn geometri sederhana.

use bevy::prelude::*;

use super::{GameplayEntity, RoomKind};

/// Spawn kotak berwarna polos (lantai, dinding, meja kerja, panel).
pub fn spawn_colored_box(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    size: Vec3,
    position: Vec3,
    color: Color,
) -> Entity {
    spawn_colored_box_in(
        commands,
        meshes,
        materials,
        size,
        position,
        color,
        RoomKind::Noc,
    )
}

/// Kotak berwarna milik ruangan tertentu (NOC/kantor, M6). Ruangan kantor
/// mulai tersembunyi sampai karakter jalur kantor aktif.
#[allow(clippy::too_many_arguments)]
pub fn spawn_colored_box_in(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    size: Vec3,
    position: Vec3,
    color: Color,
    room: RoomKind,
) -> Entity {
    let mesh = meshes.add(Cuboid::new(size.x, size.y, size.z));
    let material = materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.82,
        ..default()
    });
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(position),
            GameplayEntity,
            room,
            room.initial_visibility(),
        ))
        .id()
}

/// Spawn kotak dengan material yang sudah ada (mis. bahan emissive lampu).
pub fn spawn_material_box(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    size: Vec3,
    position: Vec3,
    material: Handle<StandardMaterial>,
) -> Entity {
    spawn_material_box_in(commands, meshes, size, position, material, RoomKind::Noc)
}

/// Kotak material milik ruangan tertentu (M6).
pub fn spawn_material_box_in(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    size: Vec3,
    position: Vec3,
    material: Handle<StandardMaterial>,
    room: RoomKind,
) -> Entity {
    let mesh = meshes.add(Cuboid::new(size.x, size.y, size.z));
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(position),
            GameplayEntity,
            room,
            room.initial_visibility(),
        ))
        .id()
}
