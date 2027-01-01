//! Prop ruangan dan helper spawn geometri sederhana.
//!
//! Semua kotak memakai satu mesh kubus satuan yang sama (ukuran
//! lewat skala Transform) dan material berwarna sama dipakai
//! bersama. Mesh+material yang sama membuat Bevy bisa me-batch
//! draw call kotak-kotak ruangan, penting di CPU/GPU HP kelas
//! Helio G85. Pencarian cache hanya saat spawn (startup), bukan
//! per frame.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::{GameplayEntity, RoomKind};

/// Mesh kubus 1x1x1 bersama; dibuat sekali lalu ditemukan lagi
/// dari isi `Assets<Mesh>` berdasarkan posisi vertex-nya.
fn unit_cube_mesh(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    let expected: Mesh = Cuboid::new(1.0, 1.0, 1.0).into();
    let Some(VertexAttributeValues::Float32x3(expected_pos)) =
        expected.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return meshes.add(expected);
    };
    let found =
        meshes.iter().find_map(
            |(id, mesh)| match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(pos)) if pos == expected_pos => Some(id),
                _ => None,
            },
        );
    if let Some(handle) = found.and_then(|id| meshes.get_strong_handle(id)) {
        return handle;
    }
    meshes.add(expected)
}

/// Material polos berwarna sama dipakai bersama antar kotak.
fn shared_material(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
) -> Handle<StandardMaterial> {
    let found = materials.iter().find_map(|(id, material)| {
        (material.base_color == color
            && material.perceptual_roughness == 0.82
            && material.metallic == 0.0
            && material.base_color_texture.is_none()
            && material.emissive == LinearRgba::BLACK)
            .then_some(id)
    });
    if let Some(handle) = found.and_then(|id| materials.get_strong_handle(id)) {
        return handle;
    }
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.82,
        ..default()
    })
}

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
    let mesh = unit_cube_mesh(meshes);
    let material = shared_material(materials, color);
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(position).with_scale(size),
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
    let mesh = unit_cube_mesh(meshes);
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(position).with_scale(size),
            GameplayEntity,
            room,
            room.initial_visibility(),
        ))
        .id()
}
