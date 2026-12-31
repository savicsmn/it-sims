//! Variasi visual per perusahaan: warna aksen, papan nama, susunan
//! rack/meja, dan merek dominan perangkat terasa beda memakai aset
//! yang ada, tanpa aset berat baru. Semua set perusahaan di-spawn
//! sekali lalu ditampilkan sesuai perusahaan aktif (event-driven).

use bevy::prelude::*;

use super::{GameplayEntity, RoomKind};
use crate::devices::catalog::DeviceCatalog;

/// Profil visual satu perusahaan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompanyVisual {
    pub company_id: &'static str,
    pub room: RoomKind,
    /// Warna aksen dinding/papan nama.
    pub accent: Color,
    /// Nama papan (merek dominan perusahaan).
    pub sign: &'static str,
    /// Jumlah rack/server tambahan yang tampil.
    pub extra_racks: usize,
    /// Offset susunan meja/rack tambahan.
    pub layout_offset: f32,
    /// ID aset perangkat dominan yang ditampilkan.
    pub device_id: &'static str,
}

pub const COMPANY_VISUALS: [CompanyVisual; 6] = [
    CompanyVisual {
        company_id: "local_isp",
        room: RoomKind::Noc,
        accent: Color::srgb(0.85, 0.45, 0.12),
        sign: "MakroTrik",
        extra_racks: 0,
        layout_offset: 0.0,
        device_id: "router-kantor",
    },
    CompanyVisual {
        company_id: "city_isp",
        room: RoomKind::Noc,
        accent: Color::srgb(0.12, 0.55, 0.85),
        sign: "Siska",
        extra_racks: 1,
        layout_offset: 0.45,
        device_id: "router-enterprise",
    },
    CompanyVisual {
        company_id: "carrier_big",
        room: RoomKind::Noc,
        accent: Color::srgb(0.45, 0.25, 0.85),
        sign: "Junipir",
        extra_racks: 2,
        layout_offset: 0.9,
        device_id: "router-carrier",
    },
    CompanyVisual {
        company_id: "kantor_kecil",
        room: RoomKind::Office,
        accent: Color::srgb(0.20, 0.70, 0.35),
        sign: "MakroTrik",
        extra_racks: 0,
        layout_offset: 0.0,
        device_id: "switch-kantor",
    },
    CompanyVisual {
        company_id: "kantor_menengah",
        room: RoomKind::Office,
        accent: Color::srgb(0.90, 0.65, 0.10),
        sign: "DeLinka",
        extra_racks: 1,
        layout_offset: 0.45,
        device_id: "switch-smb",
    },
    CompanyVisual {
        company_id: "kantor_besar",
        room: RoomKind::Office,
        accent: Color::srgb(0.85, 0.20, 0.35),
        sign: "Siska",
        extra_racks: 2,
        layout_offset: 0.9,
        device_id: "switch-enterprise",
    },
];

pub fn visual_for(company_id: &str) -> Option<&'static CompanyVisual> {
    COMPANY_VISUALS.iter().find(|v| v.company_id == company_id)
}

/// Penanda entity visual milik perusahaan tertentu.
#[derive(Component, Debug, Clone, Copy)]
pub struct CompanyVisualTag(pub &'static str);

fn spawn_box(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    visual: &CompanyVisual,
    size: Vec3,
    pos: Vec3,
    color: Color,
) {
    let mesh = meshes.add(Cuboid::new(size.x, size.y, size.z));
    let material = materials.add(StandardMaterial {
        base_color: color,
        emissive: LinearRgba::from(color) * 0.25,
        perceptual_roughness: 0.7,
        ..default()
    });
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(pos),
        GameplayEntity,
        visual.room,
        CompanyVisualTag(visual.company_id),
        Visibility::Hidden,
    ));
}

/// Spawn set visual semua perusahaan (aksen, papan, rack tambahan,
/// perangkat dominan). Hanya set perusahaan aktif yang terlihat.
pub fn spawn_company_visuals(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    catalog: &DeviceCatalog,
) {
    for visual in &COMPANY_VISUALS {
        let (sign_pos, strip_pos) = match visual.room {
            RoomKind::Noc => (Vec3::new(-1.5, 2.75, -3.42), Vec3::new(-1.5, 2.35, -3.42)),
            RoomKind::Office => (Vec3::new(0.0, 2.75, -3.42), Vec3::new(0.0, 2.35, -3.42)),
        };
        // Papan nama merek dominan + strip aksen dinding.
        spawn_box(
            commands,
            meshes,
            materials,
            visual,
            Vec3::new(2.2, 0.42, 0.06),
            sign_pos,
            visual.accent,
        );
        spawn_box(
            commands,
            meshes,
            materials,
            visual,
            Vec3::new(6.0, 0.14, 0.05),
            strip_pos,
            visual.accent,
        );
        // Aksen lantai susunan meja/rack bergeser per skala perusahaan.
        spawn_box(
            commands,
            meshes,
            materials,
            visual,
            Vec3::new(2.6, 0.03, 0.5),
            Vec3::new(-1.5 + visual.layout_offset, 0.02, 0.9),
            visual.accent,
        );
        // Perangkat merek dominan di meja/pedestal aksen.
        let spec = catalog.require(visual.device_id);
        let device_pos = match visual.room {
            RoomKind::Noc => Vec3::new(-3.4 + visual.layout_offset, 1.10, -3.05),
            RoomKind::Office => Vec3::new(-3.4 + visual.layout_offset, 1.10, -3.05),
        };
        commands.spawn((
            WorldAssetRoot(asset_server.load(spec.scene_path())),
            Transform::from_translation(device_pos),
            GameplayEntity,
            visual.room,
            CompanyVisualTag(visual.company_id),
            Visibility::Hidden,
        ));
    }
}

/// Tampilkan hanya visual perusahaan aktif, di ruangan jalurnya.
pub fn sync_company_visuals(
    active: Res<crate::save::ActiveGame>,
    mut tagged: Query<(&CompanyVisualTag, &RoomKind, &mut Visibility)>,
) {
    if !active.is_changed() {
        return;
    }
    let office = active.data.path == crate::save::model::CareerPath::OfficeIt;
    for (tag, room, mut visibility) in &mut tagged {
        let room_ok = matches!(
            (room, office),
            (RoomKind::Office, true) | (RoomKind::Noc, false)
        );
        let want = if room_ok && tag.0 == active.data.company {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != want {
            *visibility = want;
        }
    }
}
