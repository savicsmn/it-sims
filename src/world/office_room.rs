//! Ruang kantor jalur IT kantor (Milestone 6, PRD Bagian 7): meja karyawan
//! tanpa orang, PC, printer, AP plafon, switch kecil, ruang server kecil.
//! Tiket karyawan masuk sebagai teks di HUD, bukan NPC.
//!
//! Ukuran ruangan sama dengan ruang NOC (10 x 7 m) agar kontrol, kamera,
//! dan pencahayaan yang sama dipakai; hanya isi ruangan yang ditukar
//! visibilitasnya mengikuti jalur karakter. Router kantor diletakkan di
//! titik interaksi yang sama dengan router NOC agar form config bebas
//! bekerja tanpa cabang khusus.

use bevy::prelude::*;

use super::noc_room::{Aabb2, ROOM_HALF_D, ROOM_HALF_W, ROOM_HEIGHT};
use super::props::{spawn_colored_box_in, spawn_material_box_in};
use super::{GameplayEntity, RoomKind};
use crate::devices::catalog::DeviceCatalog;
use crate::devices::led::{LedKind, LedMaterials};
use crate::devices::spawn::spawn_led;

/// Penanda panel lantai aktif di dinding kantor (1..=4).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfficeFloorMarker(pub u8);

/// Collider ruang kantor: meja karyawan, meja printer, rak server,
/// meja rapat, dan tangga antarlantai.
pub fn office_colliders() -> Vec<Aabb2> {
    vec![
        Aabb2::new(-2.6, -1.1, 1.35, 0.42),
        Aabb2::new(-2.6, 0.55, 1.35, 0.42),
        Aabb2::new(3.9, 0.9, 0.55, 0.42),
        Aabb2::new(3.55, -2.85, 0.52, 0.57),
        Aabb2::new(2.92, -2.10, 0.47, 0.27),
        Aabb2::new(-4.55, 2.2, 0.36, 0.75),
        Aabb2::new(2.35, 2.25, 0.95, 0.48),
        Aabb2::new(-4.20, 2.75, 0.55, 0.55),
    ]
}

fn box_in(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    size: Vec3,
    position: Vec3,
    color: Color,
) {
    spawn_colored_box_in(
        commands,
        meshes,
        materials,
        size,
        position,
        color,
        RoomKind::Office,
    );
}

/// Bangun seluruh isi ruang kantor (geometri + model katalog + LED).
#[allow(clippy::too_many_arguments)]
pub fn spawn_office_room(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    _asset_server: &AssetServer,
    catalog: &DeviceCatalog,
    led_mats: &LedMaterials,
) {
    let floor = Color::srgb(0.16, 0.15, 0.14);
    let wall = Color::srgb(0.30, 0.31, 0.33);
    let accent_wall = Color::srgb(0.16, 0.24, 0.27);
    let ceiling = Color::srgb(0.20, 0.20, 0.21);
    let trim = Color::srgb(0.10, 0.10, 0.11);
    let desk_top = Color::srgb(0.42, 0.34, 0.24);
    let desk_body = Color::srgb(0.24, 0.25, 0.27);

    // Lantai, plafon, dinding (ukuran sama dengan ruang NOC).
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(10.2, 0.1, 7.2),
        Vec3::new(0.0, -0.05, 0.0),
        floor,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(10.2, 0.1, 7.2),
        Vec3::new(0.0, ROOM_HEIGHT + 0.05, 0.0),
        ceiling,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(10.2, ROOM_HEIGHT + 0.2, 0.1),
        Vec3::new(0.0, ROOM_HEIGHT / 2.0, -ROOM_HALF_D - 0.05),
        accent_wall,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(10.2, ROOM_HEIGHT + 0.2, 0.1),
        Vec3::new(0.0, ROOM_HEIGHT / 2.0, ROOM_HALF_D + 0.05),
        wall,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.1, ROOM_HEIGHT + 0.2, 7.2),
        Vec3::new(-ROOM_HALF_W - 0.05, ROOM_HEIGHT / 2.0, 0.0),
        wall,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.1, ROOM_HEIGHT + 0.2, 7.2),
        Vec3::new(ROOM_HALF_W + 0.05, ROOM_HEIGHT / 2.0, 0.0),
        wall,
    );

    // Panel jendela dinding kanan + lampu plafon emissive.
    let window_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.20, 0.30),
        emissive: LinearRgba::rgb(0.14, 0.30, 0.45),
        perceptual_roughness: 0.2,
        ..default()
    });
    spawn_material_box_in(
        commands,
        meshes,
        Vec3::new(0.03, 1.35, 2.4),
        Vec3::new(ROOM_HALF_W - 0.02, 1.95, -0.9),
        window_mat,
        RoomKind::Office,
    );
    let lamp_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.94, 0.88),
        emissive: LinearRgba::rgb(2.2, 2.1, 1.85),
        perceptual_roughness: 0.5,
        ..default()
    });
    for x in [-2.4, 0.4, 3.0] {
        spawn_material_box_in(
            commands,
            meshes,
            Vec3::new(1.05, 0.035, 0.34),
            Vec3::new(x, ROOM_HEIGHT - 0.035, 0.2),
            lamp_mat.clone(),
            RoomKind::Office,
        );
    }

    // Dua baris meja karyawan (tanpa orang): monitor PC, keyboard, kursi.
    for row_z in [-1.1, 0.55] {
        box_in(
            commands,
            meshes,
            materials,
            Vec3::new(2.7, 0.06, 0.84),
            Vec3::new(-2.6, 0.74, row_z),
            desk_top,
        );
        box_in(
            commands,
            meshes,
            materials,
            Vec3::new(2.55, 0.70, 0.70),
            Vec3::new(-2.6, 0.36, row_z),
            desk_body,
        );
        for dx in [-0.85, 0.0, 0.85] {
            let x = -2.6 + dx;
            // Set PC Vinish (monitor+tower+keyboard+mouse, CC BY 4.0)
            // di atas meja, menghadap kursi di sisi +z.
            commands.spawn((
                super::merge::DeferredModel("models/pc-kantor-vinish.glb#Scene0".to_string()),
                Transform::from_xyz(x - 0.18, 0.77, row_z - 0.05).with_scale(Vec3::splat(0.92)),
                GameplayEntity,
                RoomKind::Office,
                Visibility::Hidden,
            ));
            let chair = catalog.require("kursi-noc");
            commands.spawn((
                super::merge::DeferredModel(chair.scene_path()),
                Transform::from_xyz(x, 0.0, row_z + 0.72),
                GameplayEntity,
                RoomKind::Office,
                Visibility::Hidden,
            ));
        }
    }

    // Meja printer + printer jaringan (badan, tutup, kertas).
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(1.1, 0.06, 0.84),
        Vec3::new(3.9, 0.74, 0.9),
        desk_top,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.95, 0.70, 0.70),
        Vec3::new(3.9, 0.36, 0.9),
        desk_body,
    );
    // Printer laser Vinish (CC BY 4.0) di atas meja printer.
    commands.spawn((
        super::merge::DeferredModel("models/printer-laser-vinish.glb#Scene0".to_string()),
        Transform::from_xyz(3.9, 0.77, 0.9).with_scale(Vec3::splat(1.15)),
        GameplayEntity,
        RoomKind::Office,
        Visibility::Hidden,
    ));

    // Lemari arsip dinding kiri.
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.72, 1.9, 1.5),
        Vec3::new(-4.55, 0.95, 2.2),
        desk_body,
    );
    for z in [1.85, 2.2, 2.55] {
        box_in(
            commands,
            meshes,
            materials,
            Vec3::new(0.03, 1.7, 0.03),
            Vec3::new(-4.18, 0.95, z),
            trim,
        );
    }

    // Meja kecil router kantor di titik interaksi yang sama dengan NOC.
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.92, 0.05, 0.5),
        Vec3::new(2.92, 0.70, -2.1),
        desk_body,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.08, 0.68, 0.08),
        Vec3::new(2.52, 0.34, -2.32),
        trim,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.08, 0.68, 0.08),
        Vec3::new(3.32, 0.34, -2.32),
        trim,
    );
    // Meja laptop di samping router.
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.8, 0.05, 0.5),
        Vec3::new(1.55, 0.74, -2.1),
        desk_top,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.7, 0.70, 0.42),
        Vec3::new(1.55, 0.36, -2.1),
        desk_body,
    );

    // Model katalog kantor: rak server kecil, server, UPS, switch kecil,
    // router kantor, AP plafon, layar dashboard, laptop config.
    let placements: [(&str, f32, f32, f32); 10] = [
        ("rack-42u", 3.55, 0.0, -2.85),
        ("server-rackmount", 3.55, 1.98, -3.02),
        ("server-rackmount", 3.55, 1.62, -3.02),
        ("ups-rackmount", 3.55, 0.55, -2.27),
        ("switch-smb", 3.55, 1.98, -2.62),
        ("patch-panel", 3.55, 1.30, -2.27),
        ("router-kantor", 2.92, 0.73, -2.10),
        ("ap-kantor", 0.40, 2.95, 0.20),
        ("layar-dashboard", -1.50, 1.55, -3.25),
        ("laptop-config", 1.55, 0.78, -2.10),
    ];
    for (id, x, y, z) in placements {
        let spec = catalog.require(id);
        commands.spawn((
            super::merge::DeferredModel(spec.scene_path()),
            Transform::from_xyz(x, y, z),
            GameplayEntity,
            RoomKind::Office,
            Visibility::Hidden,
        ));
    }

    // Kabel spline kantor: PC baris depan ke switch kecil, printer ke
    // dinding, router ke switch. Mesh beku.
    for (a, b, color) in [
        (
            Vec3::new(-2.60, 0.95, -1.30),
            Vec3::new(3.35, 1.90, -2.40),
            Color::srgb(0.10, 0.30, 0.75),
        ),
        (
            Vec3::new(3.90, 1.00, 0.70),
            Vec3::new(4.85, 0.60, 0.90),
            Color::srgb(0.55, 0.57, 0.60),
        ),
        (
            Vec3::new(3.05, 0.82, -1.92),
            Vec3::new(3.35, 1.90, -2.40),
            Color::srgb(0.85, 0.70, 0.10),
        ),
    ] {
        super::cable::spawn_cable(
            commands,
            meshes,
            materials,
            a,
            b,
            0.18,
            0.007,
            color,
            super::cable::ConnectorKind::Rj45,
            RoomKind::Office,
        );
    }

    // Ruang rapat ringan: partisi kaca buram, meja, layar presentasi,
    // kursi sederhana. Semua kotak mesh/material bersama, tanpa NPC.
    let meeting_glass = Color::srgb(0.22, 0.38, 0.42);
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.05, 2.25, 2.35),
        Vec3::new(1.18, 1.12, 2.25),
        meeting_glass,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(2.35, 2.25, 0.05),
        Vec3::new(2.35, 1.12, 1.08),
        meeting_glass,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(1.90, 0.07, 0.96),
        Vec3::new(2.35, 0.76, 2.25),
        desk_top,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(1.65, 0.68, 0.72),
        Vec3::new(2.35, 0.37, 2.25),
        desk_body,
    );
    let meeting_screen = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.16, 0.24),
        emissive: LinearRgba::rgb(0.12, 0.35, 0.55),
        perceptual_roughness: 0.25,
        ..default()
    });
    spawn_material_box_in(
        commands,
        meshes,
        Vec3::new(1.55, 0.88, 0.04),
        Vec3::new(2.35, 1.78, 3.42),
        meeting_screen,
        RoomKind::Office,
    );
    for x in [1.65, 2.35, 3.05] {
        box_in(
            commands,
            meshes,
            materials,
            Vec3::new(0.46, 0.08, 0.46),
            Vec3::new(x, 0.48, 1.52),
            trim,
        );
        box_in(
            commands,
            meshes,
            materials,
            Vec3::new(0.46, 0.55, 0.07),
            Vec3::new(x, 0.82, 1.30),
            trim,
        );
    }

    // Tangga/lift antarlantai di sudut kiri depan + panel lantai
    // 1..=4. Hanya panel lantai perusahaan/aktif yang ditampilkan
    // oleh sistem sinkronisasi; geometri lantai lain tidak dirender.
    for step in 0..5 {
        box_in(
            commands,
            meshes,
            materials,
            Vec3::new(1.05, 0.16, 0.28),
            Vec3::new(-4.20, 0.10 + step as f32 * 0.18, 3.18 - step as f32 * 0.24),
            desk_body,
        );
    }
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.05, 1.05, 1.35),
        Vec3::new(-3.62, 0.85, 2.72),
        trim,
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(1.15, 2.35, 0.06),
        Vec3::new(-4.20, 1.18, 1.98),
        accent_wall,
    );
    let floor_active_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.55, 0.30),
        emissive: LinearRgba::rgb(0.15, 1.25, 0.45),
        perceptual_roughness: 0.35,
        ..default()
    });
    for floor in 1..=4u8 {
        let entity = spawn_material_box_in(
            commands,
            meshes,
            Vec3::new(0.34, 0.34, 0.04),
            Vec3::new(-0.75 + f32::from(floor - 1) * 0.50, 2.78, -3.42),
            floor_active_mat.clone(),
            RoomKind::Office,
        );
        commands
            .entity(entity)
            .insert((OfficeFloorMarker(floor), Visibility::Hidden));
    }

    // Tumpukan kertas printer + panel server file/email sebagai
    // penanda visual layanan yang disimulasikan di dashboard.
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.42, 0.10, 0.30),
        Vec3::new(3.42, 0.82, 0.62),
        Color::srgb(0.88, 0.88, 0.84),
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.52, 0.16, 0.04),
        Vec3::new(3.55, 1.78, -2.24),
        Color::srgb(0.12, 0.45, 0.70),
    );
    box_in(
        commands,
        meshes,
        materials,
        Vec3::new(0.52, 0.16, 0.04),
        Vec3::new(3.55, 1.42, -2.24),
        Color::srgb(0.65, 0.35, 0.12),
    );

    // LED indikator router/switch/server/AP.
    let led_mesh = meshes.add(Cuboid::new(0.04, 0.04, 0.025));
    for (kind, pos) in [
        (LedKind::RouterStatus, Vec3::new(3.12, 0.80, -1.84)),
        (LedKind::SwitchLink, Vec3::new(3.35, 1.99, -2.34)),
        (LedKind::ServerStatus, Vec3::new(3.35, 1.99, -2.74)),
        (LedKind::ApStatus, Vec3::new(0.40, 2.92, 0.20)),
    ] {
        let entity = spawn_led(commands, led_mesh.clone(), led_mats, kind, pos);
        commands
            .entity(entity)
            .insert((GameplayEntity, RoomKind::Office, Visibility::Hidden));
    }
}
