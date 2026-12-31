//! Pencahayaan ruangan NOC: ambient lembut, satu directional (jendela),
//! dua lampu plafon tanpa bayangan, dan bias biru dari layar dashboard.

use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;

use super::GameplayEntity;
use crate::settings::{RoomLight, Settings};

pub fn spawn_lighting(commands: &mut Commands, settings: &Settings) {
    let preset = settings.graphics;
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.62, 0.70, 0.82),
        brightness: 175.0,
        affects_lightmapped_meshes: true,
    });

    // Cahaya jendela dari sisi kanan; bayangan hanya preset Sedang/Tinggi.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.82, 0.90, 1.0),
            illuminance: 1_100.0,
            shadow_maps_enabled: preset.shadows_enabled(),
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: preset.shadow_cascades(),
            ..default()
        }
        .build(),
        Transform::from_xyz(4.0, 4.5, 2.5).looking_at(Vec3::new(0.0, 1.0, -1.5), Vec3::Y),
        GameplayEntity,
    ));

    let point_lights = [
        // Lampu plafon utama di atas meja NOC.
        (
            PointLight {
                color: Color::srgb(1.0, 0.95, 0.86),
                intensity: 360_000.0,
                range: 9.5,
                radius: 0.22,
                shadow_maps_enabled: false,
                ..default()
            },
            Vec3::new(-1.4, 2.86, 0.5),
        ),
        // Lampu plafon kedua di depan rak.
        (
            PointLight {
                color: Color::srgb(0.92, 0.96, 1.0),
                intensity: 300_000.0,
                range: 9.0,
                radius: 0.22,
                shadow_maps_enabled: false,
                ..default()
            },
            Vec3::new(2.4, 2.86, -0.4),
        ),
        // Bias biru lembut dari layar dashboard dinding.
        (
            PointLight {
                color: Color::srgb(0.25, 0.72, 0.82),
                intensity: 65_000.0,
                range: 4.2,
                radius: 0.25,
                shadow_maps_enabled: false,
                ..default()
            },
            Vec3::new(-1.5, 1.65, -2.55),
        ),
    ];
    let active_point_lights = preset.point_lights();
    for (index, (light, position)) in point_lights.into_iter().enumerate() {
        let visibility = if index < active_point_lights {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        commands.spawn((
            light,
            Transform::from_translation(position),
            visibility,
            RoomLight(index),
            GameplayEntity,
        ));
    }
}
