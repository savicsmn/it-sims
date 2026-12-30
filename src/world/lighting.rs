//! Pencahayaan ruangan NOC: ambient lembut, satu directional (jendela),
//! dua lampu plafon tanpa bayangan, dan bias biru dari layar dashboard.

use bevy::prelude::*;

use super::GameplayEntity;
use crate::settings::Settings;

pub fn spawn_lighting(commands: &mut Commands, settings: &Settings) {
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.62, 0.70, 0.82),
        brightness: 140.0,
        affects_lightmapped_meshes: true,
    });

    // Cahaya jendela dari sisi kanan; bayangan hanya preset Sedang/Tinggi.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.82, 0.90, 1.0),
            illuminance: 1_100.0,
            shadow_maps_enabled: settings.graphics.shadows_enabled(),
            ..default()
        },
        Transform::from_xyz(4.0, 4.5, 2.5).looking_at(Vec3::new(0.0, 1.0, -1.5), Vec3::Y),
        GameplayEntity,
    ));

    // Lampu plafon utama di atas meja NOC.
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.95, 0.86),
            intensity: 360_000.0,
            range: 9.5,
            radius: 0.12,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-1.4, 2.86, 0.5),
        GameplayEntity,
    ));

    // Lampu plafon kedua di depan rak.
    commands.spawn((
        PointLight {
            color: Color::srgb(0.92, 0.96, 1.0),
            intensity: 300_000.0,
            range: 9.0,
            radius: 0.12,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(2.4, 2.86, -0.4),
        GameplayEntity,
    ));

    // Bias biru lembut dari layar dashboard dinding.
    commands.spawn((
        PointLight {
            color: Color::srgb(0.25, 0.72, 0.82),
            intensity: 65_000.0,
            range: 4.2,
            radius: 0.25,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-1.5, 1.65, -2.55),
        GameplayEntity,
    ));
}
