//! Kabel spline prosedural: Catmull-Rom + tube mesh + konektor.
//!
//! Ujung kabel terkunci ke port, titik tengah melorot (sagging) karena
//! gravitasi. Mesh dibangun sekali saat spawn dan dibekukan; tidak ada
//! update per frame. Tanpa dependensi baru: rumus Catmull-Rom standar
//! diimplementasikan di sini (spline bawaan Bevy tidak aktif di build ini).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::{GameplayEntity, RoomKind};

/// Jenis konektor di ujung kabel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectorKind {
    Rj45,
    Sc,
    Lc,
}

impl ConnectorKind {
    /// Ukuran kotak konektor (meter) dan warna khasnya.
    fn size_color(self) -> (Vec3, Color) {
        match self {
            Self::Rj45 => (
                Vec3::new(0.016, 0.014, 0.045),
                Color::srgb(0.85, 0.82, 0.70),
            ),
            Self::Sc => (
                Vec3::new(0.018, 0.018, 0.050),
                Color::srgb(0.10, 0.45, 0.25),
            ),
            Self::Lc => (
                Vec3::new(0.012, 0.014, 0.040),
                Color::srgb(0.15, 0.35, 0.75),
            ),
        }
    }
}

/// Titik kontrol kabel dari port A ke port B dengan melorot `sag` meter
/// di tengah. Ujung persis di A dan B.
pub fn cable_control_points(a: Vec3, b: Vec3, sag: f32) -> Vec<Vec3> {
    let mid1 = a.lerp(b, 0.33) - Vec3::Y * sag * 0.8;
    let mid2 = a.lerp(b, 0.66) - Vec3::Y * sag * 0.8;
    vec![a, mid1, mid2, b]
}

/// Sampel kurva Catmull-Rom melalui titik kontrol, `segments` ruas.
pub fn catmull_rom_points(control: &[Vec3], segments: usize) -> Vec<Vec3> {
    let segments = segments.min(256);
    if control.len() < 2 || segments == 0 {
        return control.to_vec();
    }
    let mut points = Vec::with_capacity(segments + 1);
    let last = control.len() - 1;
    for i in 0..=segments {
        let t = i as f32 / segments as f32 * last as f32;
        let idx = (t.floor() as usize).min(last - 1);
        let u = t - idx as f32;
        let p0 = control[idx.saturating_sub(1)];
        let p1 = control[idx];
        let p2 = control[idx + 1];
        let p3 = control[(idx + 2).min(last)];
        let u2 = u * u;
        let u3 = u2 * u;
        let point = 0.5
            * ((2.0 * p1)
                + (-p0 + p2) * u
                + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u2
                + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u3);
        points.push(point);
    }
    points
}

/// Tube mesh mengikuti titik kurva: penampang `sides` sisi, radius tetap.
pub fn cable_tube_mesh(points: &[Vec3], radius: f32, sides: usize) -> Mesh {
    let sides = sides.min(32);
    let points = &points[..points.len().min(512)];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    if points.len() < 2 || sides < 3 {
        return Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
    }
    for (i, point) in points.iter().enumerate() {
        let tangent = if i == 0 {
            points[1] - points[0]
        } else if i == points.len() - 1 {
            points[i] - points[i - 1]
        } else {
            points[i + 1] - points[i - 1]
        }
        .normalize_or_zero();
        let helper = if tangent.y.abs() > 0.9 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let side = tangent.cross(helper).normalize_or_zero();
        let up = side.cross(tangent).normalize_or_zero();
        for s in 0..sides {
            let angle = s as f32 / sides as f32 * std::f32::consts::TAU;
            let dir = side * angle.cos() + up * angle.sin();
            positions.push((*point + dir * radius).to_array());
            normals.push(dir.to_array());
        }
        if i > 0 {
            let base = (i * sides) as u32;
            let prev = base - sides as u32;
            for s in 0..sides {
                let s1 = (s + 1) % sides;
                indices.extend_from_slice(&[
                    prev + s as u32,
                    base + s as u32,
                    prev + s1 as u32,
                    prev + s1 as u32,
                    base + s as u32,
                    base + s1 as u32,
                ]);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Spawn satu kabel lengkap dengan konektor di kedua ujung.
#[allow(clippy::too_many_arguments)]
pub fn spawn_cable(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    a: Vec3,
    b: Vec3,
    sag: f32,
    radius: f32,
    color: Color,
    connector: ConnectorKind,
    room: RoomKind,
) {
    let control = cable_control_points(a, b, sag);
    let points = catmull_rom_points(&control, 24);
    let material = materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.55,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(cable_tube_mesh(&points, radius, 6))),
        MeshMaterial3d(material),
        Transform::IDENTITY,
        GameplayEntity,
        room,
        room.initial_visibility(),
    ));
    // Konektor kecil di ujung, menghadap mengikuti arah kabel.
    let (size, conn_color) = connector.size_color();
    let conn_material = materials.add(StandardMaterial {
        base_color: conn_color,
        perceptual_roughness: 0.4,
        ..default()
    });
    let conn_mesh = meshes.add(Cuboid::new(size.x, size.y, size.z));
    for (end, toward) in [
        (a, points.get(1).copied().unwrap_or(b)),
        (
            b,
            points
                .get(points.len().saturating_sub(2))
                .copied()
                .unwrap_or(a),
        ),
    ] {
        let dir = (toward - end).normalize_or_zero();
        let rotation = if dir.length_squared() > 0.5 {
            Quat::from_rotation_arc(Vec3::Z, dir)
        } else {
            Quat::IDENTITY
        };
        commands.spawn((
            Mesh3d(conn_mesh.clone()),
            MeshMaterial3d(conn_material.clone()),
            Transform::from_translation(end + dir * size.z * 0.4).with_rotation(rotation),
            GameplayEntity,
            room,
            room.initial_visibility(),
        ));
    }
}
