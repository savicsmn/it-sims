//! Dunia 3D: ruang NOC, ruang kantor, pencahayaan, prop.

pub mod lighting;
pub mod noc_room;
pub mod office_room;
pub mod props;

use bevy::prelude::*;

use crate::devices::catalog::DeviceCatalog;
use crate::devices::led::{LedKind, LedMaterials};
use crate::devices::spawn::spawn_led;
use crate::player::controller::Player;
use crate::settings::Settings;

/// Penanda semua entity dunia gameplay (ruangan, perangkat, lampu, kamera).
#[derive(Component)]
pub struct GameplayEntity;

/// Kamera orang pertama pemain.
#[derive(Component)]
pub struct PlayerCamera;

/// Spawn seluruh isi ruang NOC: ruangan, perangkat katalog, LED, kamera pemain.
#[allow(clippy::too_many_arguments)]
fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    catalog: Res<DeviceCatalog>,
    settings: Res<Settings>,
    led_mats: Res<LedMaterials>,
) {
    // Ruang dan pencahayaan.
    noc_room::spawn_room(&mut commands, &mut meshes, &mut materials);
    lighting::spawn_lighting(&mut commands, &settings);

    // Meja kecil tempat router tepi di depan rak.
    props::spawn_colored_box(
        &mut commands,
        &mut meshes,
        &mut materials,
        Vec3::new(0.92, 0.05, 0.5),
        Vec3::new(2.92, 0.70, -2.1),
        Color::srgb(0.2, 0.23, 0.26),
    );
    props::spawn_colored_box(
        &mut commands,
        &mut meshes,
        &mut materials,
        Vec3::new(0.08, 0.68, 0.08),
        Vec3::new(2.52, 0.34, -2.32),
        Color::srgb(0.14, 0.16, 0.18),
    );
    props::spawn_colored_box(
        &mut commands,
        &mut meshes,
        &mut materials,
        Vec3::new(0.08, 0.68, 0.08),
        Vec3::new(3.32, 0.34, -2.32),
        Color::srgb(0.14, 0.16, 0.18),
    );

    // Daftar model katalog yang tampil di ruangan (±22 dari 58).
    let placements: [(&str, f32, f32, f32); 23] = [
        ("rack-42u", 2.30, 0.0, -2.85),
        ("rack-42u", 3.55, 0.0, -2.85),
        ("router-carrier", 2.92, 0.73, -2.10),
        ("switch-kantor", 2.30, 1.98, -2.62),
        ("olt-carrier", 3.55, 1.98, -2.62),
        ("server-rackmount", 2.30, 1.98, -3.02),
        ("server-rackmount", 3.55, 1.98, -3.02),
        ("patch-panel", 2.30, 1.62, -2.27),
        ("pdu-rack", 1.70, 1.30, -3.38),
        ("ups-rackmount", 3.55, 0.55, -2.27),
        ("meja-noc", -1.50, 0.0, -0.55),
        ("kursi-noc", -1.50, 0.0, 0.30),
        ("layar-dashboard", -1.50, 1.55, -3.25),
        ("laptop-config", -4.55, 0.88, -0.30),
        ("cable-tester", -4.30, 0.88, 0.10),
        ("optical-power-meter", -4.45, 0.88, 0.42),
        ("vfl-laser", -4.55, 0.88, 0.68),
        ("multimeter", -4.48, 0.88, 0.92),
        ("tang-crimping", -4.40, 0.88, 1.18),
        ("obeng-set", -4.58, 0.88, 1.38),
        ("splicer-fiber", -4.48, 0.88, 1.55),
        ("ap-kantor", 0.80, 2.95, 0.80),
        ("ups-tower", 1.55, 0.0, -3.05),
    ];
    for (id, x, y, z) in placements {
        let spec = catalog.require(id);
        commands.spawn((
            WorldAssetRoot(asset_server.load(spec.scene_path())),
            Transform::from_xyz(x, y, z),
            GameplayEntity,
        ));
    }
    // Genset di sudut kanan depan.
    let genset = catalog.require("genset");
    commands.spawn((
        WorldAssetRoot(asset_server.load(genset.scene_path())),
        Transform::from_xyz(4.25, 0.0, 2.55),
        GameplayEntity,
    ));

    // LED indikator di depan perangkat utama.
    let led_mesh = meshes.add(Cuboid::new(0.04, 0.04, 0.025));
    spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::RouterStatus,
        Vec3::new(3.12, 0.80, -1.84),
    );
    spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::SwitchLink,
        Vec3::new(2.10, 1.99, -2.34),
    );
    spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::OltStatus,
        Vec3::new(3.35, 1.99, -2.34),
    );
    spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::ServerStatus,
        Vec3::new(2.10, 1.99, -2.74),
    );
    spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::ServerStatus,
        Vec3::new(3.35, 1.99, -2.74),
    );
    spawn_led(
        &mut commands,
        led_mesh,
        &led_mats,
        LedKind::ApStatus,
        Vec3::new(0.80, 2.92, 0.80),
    );

    // Kamera orang pertama pemain.
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(noc_room::PLAYER_START).looking_to(Vec3::NEG_Z, Vec3::Y),
        Player {
            yaw: 0.0,
            pitch: 0.0,
        },
        PlayerCamera,
    ));
}

/// Plugin dunia: membangun ruang NOC sekali saat startup.
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            setup_world.after(crate::devices::led::prepare_led_materials),
        );
    }
}
