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
        // Dua rack 42U di dinding belakang.
        Aabb2::new(2.30, -2.85, 0.52, 0.57),
        Aabb2::new(3.55, -2.85, 0.52, 0.57),
        // Meja kecil tempat router tepi.
        Aabb2::new(2.92, -2.10, 0.47, 0.27),
        // Meja alat di dinding kiri.
        Aabb2::new(-4.52, 0.35, 0.39, 1.10),
        // UPS tower di lantai dekat rak.
        Aabb2::new(1.55, -3.05, 0.17, 0.27),
        // Genset di sudut kanan depan.
        Aabb2::new(4.25, 2.55, 0.62, 0.37),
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

    // Kursi statis tidak perlu collider terpisah; kursi adalah model glTF di DevicesPlugin.
    let _ = GameplayEntity;
}
