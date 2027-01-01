//! Deretan 6 rack 42U ruang server, tiap rack beda tipe dan isi:
//! network, OLT/GPON, server, patch panel/fiber, power UPS/PDU,
//! dan rack kosong/cadangan. Beda label, warna aksen, susunan unit,
//! LED, dan kabel antar rack. Aset katalog yang ada, mesh kabel beku.

use bevy::prelude::*;

use super::{GameplayEntity, cable};
use crate::devices::catalog::DeviceCatalog;

/// Profil satu rack ruang server.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RackDef {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub accent: Color,
    pub position: Vec3,
    /// Rotasi Y (derajat): 0 menghadap lorong, -90 di dinding kanan.
    pub yaw_deg: f32,
    /// ID aset isi rack dari bawah ke atas.
    pub contents: &'static [&'static str],
    /// Warna kabel khas rack ini.
    pub cable_color: Color,
}

pub const SERVER_RACKS: [RackDef; 6] = [
    RackDef {
        id: "network",
        label: "R1 NETWORK",
        kind: "switch/router",
        accent: Color::srgb(0.10, 0.75, 0.70),
        position: Vec3::new(1.50, 0.0, -2.92),
        yaw_deg: 0.0,
        contents: &["switch-enterprise", "router-enterprise", "switch-kantor"],
        cable_color: Color::srgb(0.10, 0.30, 0.85),
    },
    RackDef {
        id: "olt",
        label: "R2 OLT GPON",
        kind: "olt/gpon",
        accent: Color::srgb(0.95, 0.70, 0.10),
        position: Vec3::new(2.42, 0.0, -2.92),
        yaw_deg: 0.0,
        contents: &["olt-carrier", "splitter-1x8", "panel-distribusi-fiber"],
        cable_color: Color::srgb(0.90, 0.75, 0.10),
    },
    RackDef {
        id: "server",
        label: "R3 SERVER",
        kind: "server",
        accent: Color::srgb(0.35, 0.55, 0.95),
        position: Vec3::new(3.34, 0.0, -2.92),
        yaw_deg: 0.0,
        contents: &["server-rackmount", "server-rackmount", "server-rackmount"],
        cable_color: Color::srgb(0.55, 0.57, 0.60),
    },
    RackDef {
        id: "patch",
        label: "R4 PATCH FIBER",
        kind: "patch panel/fiber",
        accent: Color::srgb(0.20, 0.85, 0.40),
        position: Vec3::new(4.26, 0.0, -2.92),
        yaw_deg: 0.0,
        contents: &["patch-panel", "odp", "splitter-1x16"],
        cable_color: Color::srgb(0.15, 0.80, 0.35),
    },
    RackDef {
        id: "power",
        label: "R5 POWER",
        kind: "ups/pdu",
        accent: Color::srgb(0.95, 0.35, 0.25),
        position: Vec3::new(4.58, 0.0, -1.35),
        yaw_deg: -90.0,
        contents: &["ups-rackmount", "pdu-rack", "ups-tower"],
        cable_color: Color::srgb(0.08, 0.08, 0.09),
    },
    RackDef {
        id: "spare",
        label: "R6 CADANGAN",
        kind: "kosong/cadangan",
        accent: Color::srgb(0.60, 0.62, 0.68),
        position: Vec3::new(4.58, 0.0, -0.15),
        yaw_deg: -90.0,
        contents: &["kabel-set"],
        cable_color: Color::srgb(0.60, 0.62, 0.68),
    },
];

/// Posisi slot rack ruang server (indeks = slot save).
pub fn slot_transform(slot: usize) -> (Vec3, f32) {
    let rack = &SERVER_RACKS[slot.min(5)];
    (rack.position, rack.yaw_deg)
}

fn front_offset(yaw_deg: f32, dist: f32) -> Vec3 {
    let yaw = yaw_deg.to_radians();
    Vec3::new(-yaw.sin() * -dist, 0.0, yaw.cos() * dist)
}

/// Akar satu rack terbeli; posisi mengikuti slot di save.
#[derive(Component, Debug, Clone, Copy)]
pub struct RackRoot(pub &'static str);

/// Penanda slot kosong bertanda harga rack berikutnya.
#[derive(Component, Debug, Clone, Copy)]
pub struct EmptyRackSlot(pub usize);

/// Kabel antar rack; mesh dibangun ulang hanya saat susunan berubah.
#[derive(Component, Debug, Clone, Copy)]
pub struct RackCable {
    pub a: &'static str,
    pub b: &'static str,
    pub color: Color,
    pub kind: cable::ConnectorKind,
}

/// Spawn rack per tipe (tersembunyi sampai terbeli), penanda slot
/// kosong, dan kabel antar rack. Susunan awal dari save disinkronkan
/// sistem `sync_rack_layout`.
pub fn spawn_server_racks(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    _asset_server: &AssetServer,
    catalog: &DeviceCatalog,
) {
    let rack_spec = catalog.require("rack-42u");
    for rack in &SERVER_RACKS {
        let rotation = Quat::from_rotation_y(rack.yaw_deg.to_radians());
        commands
            .spawn((
                RackRoot(rack.id),
                Transform::from_translation(rack.position).with_rotation(rotation),
                Visibility::Hidden,
                GameplayEntity,
            ))
            .with_children(|root| {
                root.spawn((
                    super::merge::DeferredModel(rack_spec.scene_path()),
                    Transform::IDENTITY,
                    Visibility::Inherited,
                ));
                for (i, id) in rack.contents.iter().enumerate() {
                    let spec = catalog.require(id);
                    let y = 0.45 + i as f32 * 0.62;
                    root.spawn((
                        super::merge::DeferredModel(spec.scene_path()),
                        Transform::from_xyz(0.0, y, 0.34),
                        Visibility::Inherited,
                    ));
                }
                let plate_mesh = meshes.add(Cuboid::new(0.66, 0.15, 0.03));
                let plate_mat = materials.add(StandardMaterial {
                    base_color: rack.accent,
                    emissive: LinearRgba::from(rack.accent) * 0.35,
                    perceptual_roughness: 0.6,
                    ..default()
                });
                root.spawn((
                    Mesh3d(plate_mesh),
                    MeshMaterial3d(plate_mat),
                    Transform::from_xyz(0.0, 2.04, 0.44),
                ));
                root.spawn((
                    Text2d::new(rack.label),
                    TextFont {
                        font_size: FontSize::Px(30.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.03, 0.05, 0.06)),
                    Transform::from_xyz(0.0, 2.04, 0.47).with_scale(Vec3::splat(0.0042)),
                ));
                for i in 0..3 {
                    let led_mesh = meshes.add(Cuboid::new(0.035, 0.035, 0.02));
                    let led_mat = materials.add(StandardMaterial {
                        base_color: rack.accent,
                        emissive: LinearRgba::from(rack.accent) * 1.6,
                        ..default()
                    });
                    root.spawn((
                        Mesh3d(led_mesh),
                        MeshMaterial3d(led_mat),
                        Transform::from_xyz((i as f32 - 1.0) * 0.16, 1.92, 0.47),
                    ));
                }
            });
    }
    // Penanda slot kosong: alas lantai + label harga di Store.
    for (slot, rack) in SERVER_RACKS.iter().enumerate() {
        let price = crate::career::racks::rack_product(rack.id).map_or(0, |r| r.price);
        let rotation = Quat::from_rotation_y(rack.yaw_deg.to_radians());
        commands
            .spawn((
                EmptyRackSlot(slot),
                Transform::from_translation(rack.position).with_rotation(rotation),
                Visibility::Inherited,
                GameplayEntity,
            ))
            .with_children(|root| {
                let base_mesh = meshes.add(Cuboid::new(0.80, 0.03, 0.90));
                let base_mat = materials.add(StandardMaterial {
                    base_color: Color::srgba(0.35, 0.55, 0.60, 0.55),
                    emissive: LinearRgba::rgb(0.05, 0.20, 0.22),
                    perceptual_roughness: 0.7,
                    ..default()
                });
                root.spawn((
                    Mesh3d(base_mesh),
                    MeshMaterial3d(base_mat),
                    Transform::from_xyz(0.0, 0.02, 0.0),
                ));
                root.spawn((
                    Text2d::new(format!(
                        "SLOT {} KOSONG\n{} Rp{}",
                        slot + 1,
                        rack.label,
                        crate::ui::hud::format_rupiah(price)
                    )),
                    TextFont {
                        font_size: FontSize::Px(30.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.75, 0.95, 0.95)),
                    Transform::from_xyz(0.0, 1.05, 0.45).with_scale(Vec3::splat(0.0042)),
                ));
            });
    }
    // Kabel antar rack (mesh awal kosong, diisi sync_rack_layout).
    for (a, b, color, kind) in [
        (
            "network",
            "olt",
            Color::srgb(0.90, 0.75, 0.10),
            cable::ConnectorKind::Sc,
        ),
        (
            "olt",
            "patch",
            Color::srgb(0.15, 0.80, 0.35),
            cable::ConnectorKind::Sc,
        ),
        (
            "network",
            "server",
            Color::srgb(0.10, 0.30, 0.85),
            cable::ConnectorKind::Rj45,
        ),
        (
            "power",
            "server",
            Color::srgb(0.08, 0.08, 0.09),
            cable::ConnectorKind::Rj45,
        ),
        (
            "patch",
            "power",
            Color::srgb(0.90, 0.75, 0.10),
            cable::ConnectorKind::Lc,
        ),
    ] {
        let material = materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.55,
            ..default()
        });
        commands.spawn((
            RackCable { a, b, color, kind },
            Mesh3d(meshes.add(Mesh::new(
                bevy::mesh::PrimitiveTopology::TriangleList,
                bevy::asset::RenderAssetUsages::default(),
            ))),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            Visibility::Hidden,
            GameplayEntity,
        ));
    }
}

/// Sinkronkan rack terbeli, slot kosong, dan kabel dengan save.
/// Hanya bekerja saat susunan berubah (event-driven, ringan).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_rack_layout(
    active: Res<crate::save::ActiveGame>,
    players: Query<&Transform, (With<crate::player::controller::Player>, Without<RackRoot>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<u64>>,
    mut racks: Query<
        (&RackRoot, &mut Transform, &mut Visibility),
        (Without<EmptyRackSlot>, Without<RackCable>),
    >,
    mut empties: Query<(&EmptyRackSlot, &mut Visibility), (Without<RackRoot>, Without<RackCable>)>,
    mut cables: Query<
        (&RackCable, &Mesh3d, &mut Visibility),
        (Without<RackRoot>, Without<EmptyRackSlot>),
    >,
) {
    let data = &active.data;
    let office = data.path == crate::save::model::CareerPath::OfficeIt;
    let zone = players
        .single()
        .map(|t| super::player_zone(t.translation.x))
        .unwrap_or(super::PlayerZone::Doorway);
    let signature = {
        use std::hash::{Hash, Hasher};
        let mut h = crate::ui::theme::FnvHasher::default();
        data.owned_racks.hash(&mut h);
        data.rack_slots.hash(&mut h);
        data.rack_placements.hash(&mut h);
        office.hash(&mut h);
        std::mem::discriminant(&zone).hash(&mut h);
        h.finish()
    };
    if *last == Some(signature) {
        return;
    }
    *last = Some(signature);
    for (root, mut transform, mut visibility) in &mut racks {
        match crate::career::racks::placement_of(data, root.0) {
            Some(place) if !office => {
                let pos = Vec3::new(place.x, 0.0, place.z);
                let yaw = place.yaw_deg;
                *transform = Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_y(yaw.to_radians()));
                *visibility = if super::occlusion_visible(zone, pos.x) {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            _ => *visibility = Visibility::Hidden,
        }
    }
    for (empty, mut visibility) in &mut empties {
        let occupied = data.rack_slots.get(empty.0).is_some_and(|s| !s.is_empty());
        let (pos, _) = slot_transform(empty.0);
        *visibility = if !office && !occupied && super::occlusion_visible(zone, pos.x) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (link, mesh, mut visibility) in &mut cables {
        let ends = (
            crate::career::racks::placement_of(data, link.a),
            crate::career::racks::placement_of(data, link.b),
        );
        if let (Some(place_a), Some(place_b)) = ends
            && !office
        {
            let pa = Vec3::new(place_a.x, 0.0, place_a.z);
            let ya = place_a.yaw_deg;
            let pb = Vec3::new(place_b.x, 0.0, place_b.z);
            let yb = place_b.yaw_deg;
            let a = pa + front_offset(ya, 0.48) + Vec3::Y * 1.75;
            let b = pb + front_offset(yb, 0.48) + Vec3::Y * 1.75;
            let points = cable::catmull_rom_points(&cable::cable_control_points(a, b, 0.18), 24);
            if let Some(mut asset) = meshes.get_mut(&mesh.0) {
                *asset = cable::cable_tube_mesh(&points, 0.008, 6);
            }
            *visibility = if super::occlusion_visible(zone, pa.x) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}
