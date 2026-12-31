//! Ruang NOC contoh berukuran 10 × 7 m.
//!
//! Tata letak: meja NOC di kiri-tengah, rak perangkat di kanan-belakang,
//! layar dashboard di dinding belakang, meja alat di dinding kiri. Semua
//! koordinat memakai satuan meter, Y ke atas.

use bevy::prelude::*;

use super::props::{spawn_colored_box, spawn_material_box};
use crate::world::GameplayEntity;

pub const ROOM_HALF_W: f32 = 5.0;
pub const ROOM_HALF_D: f32 = 3.5;
pub const ROOM_HEIGHT: f32 = 3.2;

pub const EYE_HEIGHT: f32 = 1.65;
pub const PLAYER_RADIUS: f32 = 0.28;
pub const PLAYER_START: Vec3 = Vec3::new(0.2, EYE_HEIGHT, 2.6);

/// Posisi tengah perangkat router untuk deteksi interaksi.
pub const ROUTER_CENTER: Vec3 = Vec3::new(2.92, 0.86, -2.10);
/// Tinggi permukaan atas meja NOC (model meja 1,045 m).
pub const DESK_TOP: f32 = 1.06;
/// Tinggi permukaan atas meja alat di dinding kiri.
pub const WORKBENCH_TOP: f32 = 0.90;

/// Dinding pemisah ruang NOC (x < 1,0) dan ruang server (x > 1,0).
pub const PARTITION_X: f32 = 1.0;
/// Lubang pintu di partisi: z dari DOOR_Z_MIN sampai DOOR_Z_MAX.
pub const DOOR_Z_MIN: f32 = 0.2;
pub const DOOR_Z_MAX: f32 = 1.4;
pub const DOOR_HEIGHT: f32 = 2.15;

/// AABB sederhana pada bidang XZ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb2 {
    pub center: Vec2,
    pub half: Vec2,
}

impl Aabb2 {
    pub const fn new(cx: f32, cz: f32, hx: f32, hz: f32) -> Self {
        Self {
            center: Vec2::new(cx, cz),
            half: Vec2::new(hx, hz),
        }
    }

    pub fn intersects_circle(&self, point: Vec2, radius: f32) -> bool {
        let dx = (point.x - self.center.x).abs();
        let dz = (point.y - self.center.y).abs();
        dx < self.half.x + radius && dz < self.half.y + radius
    }
}

/// Collider tetap ruangan. Meja dan rak tidak bisa ditembus pemain.
pub fn room_colliders() -> Vec<Aabb2> {
    vec![
        // Meja NOC (x -2.4..-0.6, z -0.95..-0.15).
        Aabb2::new(-1.5, -0.55, 0.90, 0.40),
        // Deretan rack 42U dinding belakang (R1-R4), lorong di depannya.
        Aabb2::new(1.50, -2.92, 0.44, 0.50),
        Aabb2::new(2.42, -2.92, 0.44, 0.50),
        Aabb2::new(3.34, -2.92, 0.44, 0.50),
        Aabb2::new(4.26, -2.92, 0.44, 0.50),
        // Rack dinding kanan (R5 power, R6 cadangan).
        Aabb2::new(4.58, -1.35, 0.42, 0.44),
        Aabb2::new(4.58, -0.15, 0.42, 0.44),
        // Meja kecil tempat router tepi.
        Aabb2::new(2.92, -2.10, 0.47, 0.27),
        // Meja alat di dinding kiri.
        Aabb2::new(-4.52, 0.35, 0.39, 1.10),
        // UPS tower di lantai dekat rak.
        Aabb2::new(1.55, -3.05, 0.17, 0.27),
        // Genset di sudut kanan depan (ruang server).
        Aabb2::new(4.25, 2.55, 0.62, 0.37),
        // Partisi ruang NOC | ruang server, menyisakan lubang pintu
        // z 0,2..1,4 yang bisa dilewati pemain.
        Aabb2::new(PARTITION_X, -1.65, 0.06, 1.85),
        Aabb2::new(PARTITION_X, 2.45, 0.06, 1.05),
    ]
}

/// Bangun geometri ruangan: lantai, dinding, plafon, pintu, jendela, meja alat.
pub fn spawn_room(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let floor = Color::srgb(0.105, 0.135, 0.165);
    let wall = Color::srgb(0.215, 0.245, 0.285);
    let accent_wall = Color::srgb(0.13, 0.18, 0.22);
    let ceiling = Color::srgb(0.11, 0.13, 0.155);
    let trim = Color::srgb(0.07, 0.09, 0.115);
    let metal = Color::srgb(0.16, 0.19, 0.22);
    let wood = Color::srgb(0.32, 0.25, 0.18);

    // Lantai, plafon, dan empat dinding.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(10.2, 0.1, 7.2),
        Vec3::new(0.0, -0.05, 0.0),
        floor,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(10.2, 0.1, 7.2),
        Vec3::new(0.0, ROOM_HEIGHT + 0.05, 0.0),
        ceiling,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(10.2, ROOM_HEIGHT + 0.2, 0.1),
        Vec3::new(0.0, ROOM_HEIGHT / 2.0, -ROOM_HALF_D - 0.05),
        accent_wall,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(10.2, ROOM_HEIGHT + 0.2, 0.1),
        Vec3::new(0.0, ROOM_HEIGHT / 2.0, ROOM_HALF_D + 0.05),
        wall,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.1, ROOM_HEIGHT + 0.2, 7.2),
        Vec3::new(-ROOM_HALF_W - 0.05, ROOM_HEIGHT / 2.0, 0.0),
        wall,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.1, ROOM_HEIGHT + 0.2, 7.2),
        Vec3::new(ROOM_HALF_W + 0.05, ROOM_HEIGHT / 2.0, 0.0),
        wall,
    );

    // Plint lantai gelap di dinding belakang dan samping.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(10.0, 0.14, 0.05),
        Vec3::new(0.0, 0.07, -ROOM_HALF_D + 0.025),
        trim,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.05, 0.14, 7.0),
        Vec3::new(-ROOM_HALF_W + 0.025, 0.07, 0.0),
        trim,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.05, 0.14, 7.0),
        Vec3::new(ROOM_HALF_W - 0.025, 0.07, 0.0),
        trim,
    );

    // Panel jendela bercahaya di dinding kanan.
    let window_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.16, 0.25),
        emissive: LinearRgba::rgb(0.10, 0.24, 0.38),
        perceptual_roughness: 0.2,
        metallic: 0.0,
        ..default()
    });
    spawn_material_box(
        commands,
        meshes,
        Vec3::new(0.03, 1.35, 2.4),
        Vec3::new(ROOM_HALF_W - 0.02, 1.95, -0.9),
        window_mat,
    );
    // Kusen jendela.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.06, 1.5, 0.08),
        Vec3::new(ROOM_HALF_W - 0.05, 1.95, 0.34),
        trim,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.06, 1.5, 0.08),
        Vec3::new(ROOM_HALF_W - 0.05, 1.95, -2.14),
        trim,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.06, 0.08, 2.5),
        Vec3::new(ROOM_HALF_W - 0.05, 2.68, -0.9),
        trim,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.06, 0.08, 2.5),
        Vec3::new(ROOM_HALF_W - 0.05, 1.22, -0.9),
        trim,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.06, 1.38, 0.07),
        Vec3::new(ROOM_HALF_W - 0.05, 1.95, -0.9),
        trim,
    );

    // Panel lampu plafon (emissive).
    let lamp_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.94, 0.88),
        emissive: LinearRgba::rgb(2.2, 2.1, 1.85),
        perceptual_roughness: 0.5,
        ..default()
    });
    spawn_material_box(
        commands,
        meshes,
        Vec3::new(1.05, 0.035, 0.34),
        Vec3::new(-1.4, ROOM_HEIGHT - 0.035, 0.5),
        lamp_mat.clone(),
    );
    spawn_material_box(
        commands,
        meshes,
        Vec3::new(1.05, 0.035, 0.34),
        Vec3::new(2.4, ROOM_HEIGHT - 0.035, -0.4),
        lamp_mat,
    );

    // Pintu di dinding depan (belakang pemain saat mulai).
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(1.08, 2.18, 0.06),
        Vec3::new(-3.4, 1.09, ROOM_HALF_D - 0.035),
        trim,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.86, 1.96, 0.04),
        Vec3::new(-3.4, 1.0, ROOM_HALF_D - 0.075),
        Color::srgb(0.16, 0.21, 0.25),
    );
    let handle_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.55, 0.22),
        emissive: LinearRgba::rgb(0.35, 0.22, 0.05),
        metallic: 0.7,
        perceptual_roughness: 0.3,
        ..default()
    });
    spawn_material_box(
        commands,
        meshes,
        Vec3::new(0.12, 0.035, 0.05),
        Vec3::new(-3.02, 1.04, ROOM_HALF_D - 0.11),
        handle_mat,
    );
    let exit_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.36, 0.22),
        emissive: LinearRgba::rgb(0.10, 1.0, 0.45),
        perceptual_roughness: 0.4,
        ..default()
    });
    spawn_material_box(
        commands,
        meshes,
        Vec3::new(0.36, 0.13, 0.035),
        Vec3::new(-3.4, 2.42, ROOM_HALF_D - 0.085),
        exit_mat,
    );

    // Meja alat di dinding kiri: kabinet gelap + daun meja kayu.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.72, 0.80, 2.12),
        Vec3::new(-4.55, 0.40, 0.35),
        metal,
    );
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.78, 0.07, 2.20),
        Vec3::new(-4.52, 0.845, 0.35),
        wood,
    );
    // Laci-laci dekoratif menghadap ruangan.
    for z in [-0.25, 0.35, 0.95] {
        spawn_colored_box(
            commands,
            meshes,
            materials,
            Vec3::new(0.025, 0.22, 0.52),
            Vec3::new(-4.18, 0.46, z),
            trim,
        );
        spawn_colored_box(
            commands,
            meshes,
            materials,
            Vec3::new(0.035, 0.025, 0.16),
            Vec3::new(-4.16, 0.50, z),
            Color::srgb(0.42, 0.45, 0.47),
        );
    }

    // Jalur kabel kuning tipis di lantai menuju rak.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(2.6, 0.015, 0.06),
        Vec3::new(2.7, 0.012, -1.55),
        Color::srgb(0.62, 0.48, 0.12),
    );

    // Partisi ruang NOC | ruang server: dua segmen dinding + ambang atas
    // pintu + kusen. Pintu terbuka permanen agar alur shift tidak tersendat.
    let partition = Color::srgb(0.19, 0.22, 0.26);
    // Segmen belakang: z -3,5..0,2.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.12, ROOM_HEIGHT, 3.7),
        Vec3::new(PARTITION_X, ROOM_HEIGHT / 2.0, -1.65),
        partition,
    );
    // Segmen depan: z 1,4..3,5.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.12, ROOM_HEIGHT, 2.1),
        Vec3::new(PARTITION_X, ROOM_HEIGHT / 2.0, 2.45),
        partition,
    );
    // Ambang di atas pintu.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(0.12, ROOM_HEIGHT - DOOR_HEIGHT, DOOR_Z_MAX - DOOR_Z_MIN),
        Vec3::new(
            PARTITION_X,
            (ROOM_HEIGHT + DOOR_HEIGHT) / 2.0,
            (DOOR_Z_MIN + DOOR_Z_MAX) / 2.0,
        ),
        partition,
    );
    // Kusen pintu aksen teal tipis di kedua sisi lubang.
    let frame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.35, 0.38),
        emissive: LinearRgba::rgb(0.02, 0.35, 0.38),
        perceptual_roughness: 0.5,
        ..default()
    });
    for z in [DOOR_Z_MIN, DOOR_Z_MAX] {
        spawn_material_box(
            commands,
            meshes,
            Vec3::new(0.16, DOOR_HEIGHT, 0.07),
            Vec3::new(PARTITION_X, DOOR_HEIGHT / 2.0, z),
            frame_mat.clone(),
        );
    }
    spawn_material_box(
        commands,
        meshes,
        Vec3::new(0.16, 0.07, DOOR_Z_MAX - DOOR_Z_MIN + 0.07),
        Vec3::new(PARTITION_X, DOOR_HEIGHT, (DOOR_Z_MIN + DOOR_Z_MAX) / 2.0),
        frame_mat,
    );
    // Papan nama ruangan: panel gelap + strip LED di atas pintu kedua sisi.
    for x in [PARTITION_X - 0.09, PARTITION_X + 0.09] {
        spawn_colored_box(
            commands,
            meshes,
            materials,
            Vec3::new(0.03, 0.34, 1.3),
            Vec3::new(x, 2.55, (DOOR_Z_MIN + DOOR_Z_MAX) / 2.0),
            trim,
        );
    }
    let sign_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.60, 0.35),
        emissive: LinearRgba::rgb(0.10, 1.1, 0.45),
        perceptual_roughness: 0.4,
        ..default()
    });
    for x in [PARTITION_X - 0.11, PARTITION_X + 0.11] {
        spawn_material_box(
            commands,
            meshes,
            Vec3::new(0.02, 0.06, 1.1),
            Vec3::new(x, 2.55, (DOOR_Z_MIN + DOOR_Z_MAX) / 2.0),
            sign_mat.clone(),
        );
    }
    // Lantai ruang server sedikit lebih gelap: alas tipis di atas lantai.
    spawn_colored_box(
        commands,
        meshes,
        materials,
        Vec3::new(ROOM_HALF_W - PARTITION_X, 0.012, 7.0),
        Vec3::new((PARTITION_X + ROOM_HALF_W) / 2.0, 0.006, 0.0),
        Color::srgb(0.07, 0.09, 0.11),
    );

    // Kursi statis tidak perlu collider terpisah; kursi adalah model glTF di DevicesPlugin.
    let _ = GameplayEntity;
}
