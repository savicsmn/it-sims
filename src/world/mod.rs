//! Dunia 3D: ruang NOC, ruang kantor, pencahayaan, prop.

pub mod cable;
pub mod company_visual;
pub mod lighting;
pub mod merge;
pub mod noc_room;
pub mod office_room;
pub mod props;
pub mod racks;

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use crate::devices::catalog::DeviceCatalog;
use crate::devices::led::{LedKind, LedMaterials};
use crate::devices::spawn::spawn_led;
use crate::player::controller::Player;
use crate::settings::{
    PlayerRenderCamera, Settings, WorldPreview, WorldRenderTarget, WorldUiCamera,
    initial_render_target_size, load_settings_startup,
};
use bevy::ui::IsDefaultUiCamera;

use crate::states::{GameState, ShiftPhase};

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
    mut rooms: Query<(&RoomKind, &mut Visibility), Without<company_visual::CompanyVisualTag>>,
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

/// Tampilkan hanya panel lantai aktif perusahaan kantor. Berjalan
/// hanya saat perusahaan/lantai berubah, bukan membangun UI/geometri
/// baru per frame.
fn sync_office_floor_markers(
    active: Res<crate::save::ActiveGame>,
    live: Res<crate::live_network::LiveNetwork>,
    mut cache: Local<Option<(String, u8, bool)>>,
    mut markers: Query<(&office_room::OfficeFloorMarker, &mut Visibility)>,
) {
    let office = active.data.path == crate::save::model::CareerPath::OfficeIt;
    let key = (
        active.data.company.clone(),
        live.office_state.current_floor,
        office,
    );
    if cache.as_ref() == Some(&key) {
        return;
    }
    *cache = Some(key);
    let floors = if office {
        crate::career::company::company_by_id(&active.data.company)
            .map(|company| company.towers as u8)
            .unwrap_or(1)
    } else {
        0
    };
    for (marker, mut visibility) in &mut markers {
        let want =
            if office && marker.0 <= floors && marker.0 == live.office_state.current_floor.max(1) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        if *visibility != want {
            *visibility = want;
        }
    }
}

/// Zona pemain untuk occlusion antar ruangan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerZone {
    NocRoom,
    Doorway,
    ServerRoom,
}

/// Zona dari posisi x pemain; partisi di x=1,0, zona pintu lebar
/// 0,2..1,8 agar dua ruangan tampil sebelum melewati pintu (anti pop-in).
pub fn player_zone(player_x: f32) -> PlayerZone {
    if player_x < 0.2 {
        PlayerZone::NocRoom
    } else if player_x > 1.8 {
        PlayerZone::ServerRoom
    } else {
        PlayerZone::Doorway
    }
}

/// Apakah entity di `entity_x` dirender untuk zona pemain ini.
/// Di ruang NOC isi ruang server (x > 1,6) disembunyikan, sebaliknya
/// di ruang server isi ruang NOC (x < 0,4) disembunyikan; dekat pintu
/// semuanya tampil. Partisi/dinding tengah selalu tampil.
pub fn occlusion_visible(zone: PlayerZone, entity_x: f32) -> bool {
    match zone {
        PlayerZone::Doorway => true,
        PlayerZone::NocRoom => entity_x <= 1.6,
        PlayerZone::ServerRoom => entity_x >= 0.4,
    }
}

/// Sistem occlusion: hanya berjalan saat pemain pindah zona.
fn sync_room_occlusion(
    active: Res<crate::save::ActiveGame>,
    players: Query<&Transform, With<Player>>,
    mut last_zone: Local<Option<PlayerZone>>,
    mut entities: Query<
        (&RoomKind, &Transform, &mut Visibility),
        Without<company_visual::CompanyVisualTag>,
    >,
) {
    if active.data.path == crate::save::model::CareerPath::OfficeIt {
        return;
    }
    let Ok(player) = players.single() else {
        return;
    };
    let zone = player_zone(player.translation.x);
    if *last_zone == Some(zone) && !active.is_changed() {
        return;
    }
    *last_zone = Some(zone);
    for (kind, transform, mut visibility) in &mut entities {
        if *kind != RoomKind::Noc {
            continue;
        }
        let want = if occlusion_visible(zone, transform.translation.x) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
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
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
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
    let placements: [(&str, f32, f32, f32); 13] = [
        ("router-carrier", 2.92, 0.73, -2.10),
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
    ];
    for (id, x, y, z) in placements {
        let spec = catalog.require(id);
        commands.spawn((
            merge::DeferredModel(spec.scene_path()),
            Transform::from_xyz(x, y, z),
            Visibility::Inherited,
            GameplayEntity,
            RoomKind::Noc,
        ));
    }
    // Bayangan kontak murah: bidang gelap tipis di bawah rack/meja/
    // genset agar perangkat tidak terlihat melayang. Tanpa SSAO berat.
    for (size, pos) in [
        (Vec3::new(1.25, 0.012, 1.35), Vec3::new(2.30, 0.012, -2.85)),
        (Vec3::new(1.25, 0.012, 1.35), Vec3::new(3.55, 0.012, -2.85)),
        (Vec3::new(2.0, 0.012, 1.0), Vec3::new(-1.50, 0.012, -0.55)),
        (Vec3::new(1.4, 0.012, 0.95), Vec3::new(4.25, 0.012, 2.55)),
        (Vec3::new(0.55, 0.012, 0.75), Vec3::new(1.55, 0.012, -3.05)),
    ] {
        props::spawn_colored_box(
            &mut commands,
            &mut meshes,
            &mut materials,
            size,
            pos,
            Color::srgba(0.02, 0.03, 0.04, 0.55),
        );
    }

    // Genset di sudut kanan depan.
    let genset = catalog.require("genset");
    commands.spawn((
        merge::DeferredModel(genset.scene_path()),
        Transform::from_xyz(4.25, 0.0, 2.55),
        Visibility::Inherited,
        GameplayEntity,
        RoomKind::Noc,
    ));

    // Kabel spline ruang server: patch panel ke switch/OLT/router,
    // fiber kuning ke OLT, kabel daya UPS ke rack. Mesh beku, ringan.
    let patch_blue = Color::srgb(0.10, 0.30, 0.75);
    let patch_grey = Color::srgb(0.55, 0.57, 0.60);
    let fiber_yellow = Color::srgb(0.85, 0.70, 0.10);
    for (a, b, sag, radius, color, kind) in [
        (
            Vec3::new(2.10, 1.62, -2.24),
            Vec3::new(2.10, 1.98, -2.40),
            0.10,
            0.008,
            patch_blue,
            cable::ConnectorKind::Rj45,
        ),
        (
            Vec3::new(2.50, 1.62, -2.24),
            Vec3::new(3.35, 1.98, -2.40),
            0.16,
            0.008,
            patch_grey,
            cable::ConnectorKind::Rj45,
        ),
        (
            Vec3::new(3.35, 1.98, -2.40),
            Vec3::new(3.05, 0.82, -1.92),
            0.22,
            0.006,
            fiber_yellow,
            cable::ConnectorKind::Sc,
        ),
        (
            Vec3::new(2.30, 1.98, -2.40),
            Vec3::new(2.80, 0.82, -1.92),
            0.20,
            0.008,
            patch_blue,
            cable::ConnectorKind::Rj45,
        ),
        (
            Vec3::new(3.55, 0.80, -2.24),
            Vec3::new(3.55, 1.30, -2.60),
            0.08,
            0.011,
            Color::srgb(0.08, 0.08, 0.09),
            cable::ConnectorKind::Rj45,
        ),
        (
            Vec3::new(1.70, 1.30, -3.30),
            Vec3::new(2.10, 1.62, -2.60),
            0.14,
            0.006,
            fiber_yellow,
            cable::ConnectorKind::Lc,
        ),
    ] {
        cable::spawn_cable(
            &mut commands,
            &mut meshes,
            &mut materials,
            a,
            b,
            sag,
            radius,
            color,
            kind,
            RoomKind::Noc,
        );
    }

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

    // Deretan 6 rack beda tipe ruang server.
    racks::spawn_server_racks(
        &mut commands,
        &mut meshes,
        &mut materials,
        &asset_server,
        &catalog,
    );

    // Variasi visual per perusahaan (aksen, papan, rack, merek dominan).
    company_visual::spawn_company_visuals(
        &mut commands,
        &mut meshes,
        &mut materials,
        &asset_server,
        &catalog,
    );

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
    // preset Sedang 0,85x, Tinggi 1,0x.
    // Ukuran dari window fisik sejak awal: target 1280x720 yang
    // langsung di-resize ke resolusi HP pada frame pertama adalah
    // alokasi/bebas tekstur + descriptor yang tidak perlu.
    // Ukuran transien Android sebelum fullscreen/orientasi
    // stabil (bukti target awal 304x216) tidak dijadikan dasar
    // alokasi. GPU lemah/mode aman: ukuran ini tetap seumur
    // sesi (resize texture target terbukti panic descriptor
    // Mali-G52), jadi fallback-nya asumsi layar HP masuk akal.
    let window_physical = windows
        .single()
        .map(|w| (w.physical_width(), w.physical_height()))
        .ok();
    let (target_w, target_h) = initial_render_target_size(window_physical, &settings);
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
    let camera = commands
        .spawn((
            Camera3d::default(),
            // Ruangan hanya ~10 m; far 30 m (bawaan 1000 m)
            // memperketat frustum culling dan presisi depth.
            Projection::Perspective(PerspectiveProjection {
                far: 30.0,
                ..default()
            }),
            Camera {
                order: 0,
                ..default()
            },
            RenderTarget::Image(target_handle.into()),
            // MSAA mati sejak spawn: bawaan Camera3d Sample4 akan
            // dialokasi lalu dibebaskan apply_graphics_settings
            // frame pertama di preset Rendah/Sedang (churn
            // tekstur/descriptor yang sama kelasnya dengan panic
            // Mali). Preset Tinggi menaikkannya sekali lewat apply.
            Msaa::Off,
            // Tanpa komponen FXAA: fxaa_enabled() selalu false di
            // semua preset, komponen mati tetap bisa mengalokasi
            // pipeline/pass fullscreen di driver HP lemah.
            PlayerRenderCamera,
            Transform::from_translation(noc_room::PLAYER_START).looking_to(Vec3::NEG_Z, Vec3::Y),
            Player {
                yaw: 0.0,
                pitch: 0.0,
            },
            PlayerCamera,
        ))
        .id();
    // Tangan orang pertama PSX menempel di kamera.
    crate::player::hands::spawn_hands(&mut commands, &asset_server, camera);
}

/// Kamera 3D hanya menggambar saat shift benar-benar berjalan.
/// Di menu/briefing/jeda/rekap layar tertutup UI buram, jadi render
/// ruangan + bayangan + MSAA di belakangnya hanya membuang frame
/// dan membuat klik menu terasa lambat di HP.
pub fn world_render_active(state: GameState, phase: ShiftPhase) -> bool {
    state == GameState::Shift && phase == ShiftPhase::Working
}

fn sync_world_camera_active(
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut cameras: Query<&mut Camera, With<PlayerRenderCamera>>,
) {
    let active = world_render_active(*state.get(), *phase.get());
    for mut camera in &mut cameras {
        if camera.is_active != active {
            camera.is_active = active;
        }
    }
}

/// Plugin dunia: membangun ruang NOC sekali saat startup.
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.register_asset_loader(merge::MergedMeshLoader)
            .init_resource::<crate::live_network::LiveNetwork>()
            .init_resource::<merge::MergeStats>()
            .init_resource::<merge::MergePacer>()
            .init_resource::<merge::LoadPacer>()
            .add_systems(
                Startup,
                setup_world
                    .after(crate::devices::led::prepare_led_materials)
                    .after(load_settings_startup),
            )
            .add_systems(
                Update,
                (
                    sync_world_camera_active,
                    sync_room_visibility,
                    sync_office_floor_markers,
                    company_visual::sync_company_visuals,
                    sync_room_occlusion,
                    racks::sync_rack_layout,
                    merge::load_deferred_models,
                    merge::merge_static_models,
                ),
            );
    }
}
