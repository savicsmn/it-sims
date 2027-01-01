//! LED indikator perangkat mengikuti kesehatan jaringan.
//!
//! Milestone 1: LED router berubah kuning saat insiden DNS aktif dan kembali
//! hijau setelah pulih. LED perangkat lain hijau selama link up.

use bevy::prelude::*;

/// Kondisi jaringan ringkas untuk LED.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NetworkStatus {
    #[default]
    Healthy,
    DnsFailure,
    Degraded,
    Outage,
}

/// Jenis LED yang dipasang di depan perangkat.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedKind {
    RouterStatus,
    SwitchLink,
    OltStatus,
    ServerStatus,
    ApStatus,
}

impl LedKind {
    pub const fn device_id(self) -> &'static str {
        match self {
            Self::RouterStatus => "router",
            Self::SwitchLink => "switch",
            Self::OltStatus => "olt",
            Self::ServerStatus => "server",
            Self::ApStatus => "ap",
        }
    }
}

/// Material LED yang dibuat sekali saat startup.
#[derive(Resource, Debug, Clone)]
pub struct LedMaterials {
    pub normal: Handle<StandardMaterial>,
    pub warning: Handle<StandardMaterial>,
    pub fault: Handle<StandardMaterial>,
    pub off: Handle<StandardMaterial>,
}

impl LedMaterials {
    fn for_state(&self, status: NetworkStatus, kind: LedKind) -> Handle<StandardMaterial> {
        match status {
            NetworkStatus::Outage => self.fault.clone(),
            NetworkStatus::Degraded => self.warning.clone(),
            NetworkStatus::DnsFailure if kind == LedKind::RouterStatus => self.warning.clone(),
            _ => self.normal.clone(),
        }
    }
}

pub fn prepare_led_materials(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let make = |materials: &mut Assets<StandardMaterial>,
                base: Color,
                emissive: LinearRgba|
     -> Handle<StandardMaterial> {
        materials.add(StandardMaterial {
            base_color: base,
            emissive,
            metallic: 0.1,
            perceptual_roughness: 0.4,
            ..default()
        })
    };

    commands.insert_resource(LedMaterials {
        normal: make(
            &mut materials,
            Color::srgb(0.05, 0.5, 0.24),
            LinearRgba::rgb(0.05, 1.4, 0.45),
        ),
        warning: make(
            &mut materials,
            Color::srgb(0.6, 0.35, 0.04),
            LinearRgba::rgb(1.8, 0.8, 0.08),
        ),
        fault: make(
            &mut materials,
            Color::srgb(0.5, 0.04, 0.04),
            LinearRgba::rgb(1.8, 0.08, 0.08),
        ),
        off: make(
            &mut materials,
            Color::srgb(0.05, 0.06, 0.07),
            LinearRgba::rgb(0.0, 0.0, 0.0),
        ),
    });
}

/// Pasang material LED sesuai status terbaru.
pub fn update_led_colors(
    status: Res<NetworkStatus>,
    materials: Option<Res<LedMaterials>>,
    mut leds: Query<(&LedKind, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let Some(materials) = materials else {
        return;
    };
    if !status.is_changed() && !materials.is_changed() {
        return;
    }
    for (kind, mut material) in &mut leds {
        material.0 = materials.for_state(*status, *kind);
    }
}
