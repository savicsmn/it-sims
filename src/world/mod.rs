//! Dunia 3D: ruang NOC, ruang kantor, pencahayaan, prop.

pub mod lighting;
pub mod noc_room;
pub mod office_room;
pub mod props;

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use crate::devices::catalog::DeviceCatalog;
use crate::devices::led::{LedKind, LedMaterials};
use crate::devices::spawn::spawn_led;
use crate::player::controller::Player;
use crate::settings::{
    PlayerRenderCamera, Settings, WorldPreview, WorldRenderTarget, WorldUiCamera,
    scaled_render_size,
};
use bevy::ui::IsDefaultUiCamera;

/// Penanda semua entity dunia gameplay (ruangan, perangkat, lampu, kamera).
#[derive(Component)]
pub struct GameplayEntity;

/// Ruangan pemilik entity (M6): hanya ruangan jalur karakter aktif yang
/// terlihat; ruangan lain disembunyikan, tidak di-spawn ulang.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Noc,
    Office,
}

impl RoomKind {
    pub fn initial_visibility(self) -> Visibility {
        match self {
            Self::Noc => Visibility::Inherited,
            Self::Office => Visibility::Hidden,
        }
    }
}

/// Sistem: tampilkan ruangan sesuai jalur karakter aktif (event-driven,
/// hanya berjalan saat data karakter berubah).
fn sync_room_visibility(
    active: Res<crate::save::ActiveGame>,
    mut rooms: Query<(&RoomKind, &mut Visibility)>,
) {
    if !active.is_changed() {
        return;
    }
    let office = active.data.path == crate::save::model::CareerPath::OfficeIt;
    for (kind, mut visibility) in &mut rooms {
        let want = match (kind, office) {
            (RoomKind::Office, true) | (RoomKind::Noc, false) => Visibility::Inherited,
            _ => Visibility::Hidden,
        };
        if *visibility != want {
            *visibility = want;
        }
    }
}

/// Kamera orang pertama pemain.
#[derive(Component)]
pub struct PlayerCamera;

/// Spawn seluruh isi ruang NOC: ruangan, perangkat katalog, LED, kamera pemain.
#[allow(clippy::too_many_arguments)]
fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut render_target: ResMut<WorldRenderTarget>,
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
            RoomKind::Noc,
        ));
    }
    // Genset di sudut kanan depan.
    let genset = catalog.require("genset");
    commands.spawn((
        WorldAssetRoot(asset_server.load(genset.scene_path())),
        Transform::from_xyz(4.25, 0.0, 2.55),
        GameplayEntity,
        RoomKind::Noc,
    ));

    // LED indikator di depan perangkat utama.
    let led_mesh = meshes.add(Cuboid::new(0.04, 0.04, 0.025));
    let led_entity = spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::RouterStatus,
        Vec3::new(3.12, 0.80, -1.84),
    );
    commands.entity(led_entity).insert(RoomKind::Noc);
    let led_entity = spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::SwitchLink,
        Vec3::new(2.10, 1.99, -2.34),
    );
    commands.entity(led_entity).insert(RoomKind::Noc);
    let led_entity = spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::OltStatus,
        Vec3::new(3.35, 1.99, -2.34),
    );
    commands.entity(led_entity).insert(RoomKind::Noc);
    let led_entity = spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::ServerStatus,
        Vec3::new(2.10, 1.99, -2.74),
    );
    commands.entity(led_entity).insert(RoomKind::Noc);
    let led_entity = spawn_led(
        &mut commands,
        led_mesh.clone(),
        &led_mats,
        LedKind::ServerStatus,
        Vec3::new(3.35, 1.99, -2.74),
    );
    commands.entity(led_entity).insert(RoomKind::Noc);
    let led_entity = spawn_led(
        &mut commands,
        led_mesh,
        &led_mats,
        LedKind::ApStatus,
        Vec3::new(0.80, 2.92, 0.80),
    );
    commands.entity(led_entity).insert(RoomKind::Noc);

    // Ruang kantor (M6) dibangun sekali, tersembunyi sampai jalur kantor.
    office_room::spawn_office_room(
        &mut commands,
        &mut meshes,
        &mut materials,
        &asset_server,
        &catalog,
        &led_mats,
    );

    // Texture target kamera 3D: ukuran fisik window x skala render preset.
    // Preset Rendah 0.75x (Bagian 14) benar-benar memperkecil resolusi 3D;
    // preset Sedang/Tinggi 1.0x.
    let (target_w, target_h) = scaled_render_size(1280, 720, settings.graphics.render_scale());
    let target_image =
        Image::new_target_texture(target_w, target_h, TextureFormat::Rgba8UnormSrgb, None);
    let target_handle = images.add(target_image);
    render_target.image = Some(target_handle.clone());

    // Node UI fullscreen di bawah semua UI yang menampilkan texture 3D ke window.
    commands.spawn((
        ImageNode {
            image: target_handle.clone(),
            image_mode: NodeImageMode::Stretch,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        GlobalZIndex(-1),
        Pickable::IGNORE,
        WorldPreview,
    ));

    // Kamera 2D pemilik semua UI; menggambar ke window di atas kamera 3D.
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            ..default()
        },
        Msaa::Off,
        IsDefaultUiCamera,
        WorldUiCamera,
    ));

    // Kamera orang pertama pemain; selalu menggambar ke texture target.
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 0,
            ..default()
        },
        RenderTarget::Image(target_handle.into()),
        // FXAA preset Sedang (M7); diaktifkan/dimatikan SettingsPlugin.
        bevy::anti_alias::fxaa::Fxaa {
            enabled: settings.graphics.fxaa_enabled(),
            ..default()
        },
        PlayerRenderCamera,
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
        )
        .add_systems(Update, sync_room_visibility);
    }
}
