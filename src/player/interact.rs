//! Deteksi perangkat interaktif dalam jarak dan sudut pandang.
//!
//! Di mode NOC perangkat fisik ada di ruang server (rack, router core,
//! switch, OLT, server, patch panel, UPS/PDU, genset); di mode kantor
//! router kantor, PC, dan printer. Target terdekat yang dihadapi pemain
//! menjadi prompt HUD dan tujuan tombol Interaksi.

use bevy::prelude::*;

use crate::player::controller::Player;
use crate::world::noc_room::ROUTER_CENTER;

/// Perangkat yang bisa diinteraksi langsung di ruangan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceTarget {
    /// Monitor meja NOC/IT: membuka layar monitor (launcher aplikasi).
    Monitor,
    Router,
    RackServer,
    Switch,
    Olt,
    PatchPanel,
    UpsPdu,
    Genset,
    OfficePc,
    OfficePrinter,
    OfficeStairs,
}

impl DeviceTarget {
    /// Kunci i18n prompt HUD perangkat ini.
    pub fn prompt_key(self) -> &'static str {
        match self {
            Self::Monitor => "hud.prompt.monitor",
            Self::Router => "hud.prompt.router",
            Self::RackServer => "hud.prompt.rack",
            Self::Switch => "hud.prompt.switch",
            Self::Olt => "hud.prompt.olt",
            Self::PatchPanel => "hud.prompt.patch",
            Self::UpsPdu => "hud.prompt.ups",
            Self::Genset => "hud.prompt.genset",
            Self::OfficePc => "hud.prompt.pc",
            Self::OfficePrinter => "hud.prompt.printer",
            Self::OfficeStairs => "hud.prompt.stairs",
        }
    }

    /// Mini-game tangan yang dibuka perangkat ini (indeks MinigameOpen),
    /// None untuk router (membuka form config).
    pub fn minigame(self) -> Option<u8> {
        match self {
            Self::Monitor | Self::Router | Self::OfficeStairs => None,
            Self::Olt | Self::PatchPanel => Some(0), // fiber
            Self::Switch | Self::RackServer => Some(1), // SFP
            Self::OfficePc | Self::OfficePrinter => Some(2), // kabel LAN
            Self::UpsPdu | Self::Genset => Some(3),  // PSU/UPS
        }
    }
}

/// Posisi perangkat interaktif mode NOC (ruang server, x > 1,0).
pub const NOC_TARGETS: [(DeviceTarget, Vec3); 8] = [
    // Monitor di meja NOC ruang NOC (x < 1,0), bukan di rack.
    (DeviceTarget::Monitor, Vec3::new(-1.50, 1.20, -0.90)),
    (DeviceTarget::Router, ROUTER_CENTER),
    (DeviceTarget::RackServer, Vec3::new(2.30, 1.60, -2.62)),
    (DeviceTarget::Switch, Vec3::new(2.30, 1.98, -2.42)),
    (DeviceTarget::Olt, Vec3::new(3.55, 1.98, -2.42)),
    (DeviceTarget::PatchPanel, Vec3::new(2.30, 1.62, -2.27)),
    (DeviceTarget::UpsPdu, Vec3::new(3.55, 0.75, -2.27)),
    (DeviceTarget::Genset, Vec3::new(4.25, 0.90, 2.55)),
];

/// Posisi perangkat interaktif mode kantor.
pub const OFFICE_TARGETS: [(DeviceTarget, Vec3); 5] = [
    // Monitor meja IT kantor (laptop config di samping router).
    (DeviceTarget::Monitor, Vec3::new(1.55, 1.00, -2.10)),
    (DeviceTarget::Router, ROUTER_CENTER),
    (DeviceTarget::OfficePc, Vec3::new(-2.60, 1.00, -1.10)),
    (DeviceTarget::OfficePrinter, Vec3::new(3.90, 1.00, 0.90)),
    // Tangga/lift antarlantai; lantai lain disimulasikan data dan
    // ruangan ini mewakili lantai aktif agar tidak render bertumpuk.
    (DeviceTarget::OfficeStairs, Vec3::new(-4.20, 1.00, 2.55)),
];

/// Jarak maksimal interaksi perangkat (meter, horizontal).
pub const INTERACT_DISTANCE: f32 = 2.3;
const INTERACT_DOT: f32 = 0.45;

/// Perangkat terdekat yang sedang dihadapi pemain, bila ada.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct InteractionState {
    pub target: Option<DeviceTarget>,
}

impl InteractionState {
    pub fn router_in_range(&self) -> bool {
        self.target == Some(DeviceTarget::Router)
    }

    pub fn in_range(&self) -> bool {
        self.target.is_some()
    }
}

/// Pilih target terdekat dalam jarak dan kerucut pandang. Murni, diuji.
pub fn pick_target(eye: Vec3, yaw: f32, targets: &[(DeviceTarget, Vec3)]) -> Option<DeviceTarget> {
    let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let mut best: Option<(DeviceTarget, f32)> = None;
    for (target, center) in targets {
        let to = Vec3::new(center.x - eye.x, 0.0, center.z - eye.z);
        let dist = to.length();
        if dist > INTERACT_DISTANCE || dist < 0.001 {
            continue;
        }
        if forward.dot(to / dist) <= INTERACT_DOT {
            continue;
        }
        if best.is_none_or(|(_, best_dist)| dist < best_dist) {
            best = Some((*target, dist));
        }
    }
    best.map(|(target, _)| target)
}

/// Perbarui status interaksi tiap frame mengikuti jalur karakter.
pub fn update_interaction_target(
    player: Query<(&Player, &Transform)>,
    active: Res<crate::save::ActiveGame>,
    mut interaction: ResMut<InteractionState>,
) {
    let Ok((look, transform)) = player.single() else {
        interaction.target = None;
        return;
    };
    if active.data.path == crate::save::model::CareerPath::OfficeIt {
        interaction.target = pick_target(transform.translation, look.yaw, &OFFICE_TARGETS);
        return;
    }
    // Target perangkat mengikuti rack terbeli dan slotnya saat ini:
    // rack belum terbeli tidak bisa diinteraksi, rack digeser target ikut.
    let mut targets: Vec<(DeviceTarget, Vec3)> = vec![
        (DeviceTarget::Monitor, Vec3::new(-1.50, 1.20, -0.90)),
        (DeviceTarget::Router, ROUTER_CENTER),
        (DeviceTarget::Genset, Vec3::new(4.25, 0.90, 2.55)),
    ];
    for (rack_id, target) in [
        ("network", DeviceTarget::Switch),
        ("olt", DeviceTarget::Olt),
        ("server", DeviceTarget::RackServer),
        ("patch", DeviceTarget::PatchPanel),
        ("power", DeviceTarget::UpsPdu),
    ] {
        if let Some(place) = crate::career::racks::placement_of(&active.data, rack_id) {
            let pos = Vec3::new(place.x, 0.0, place.z);
            let yaw = place.yaw_deg;
            let front = Vec3::new(
                yaw.to_radians().sin() * 0.48,
                0.0,
                yaw.to_radians().cos() * 0.48,
            );
            targets.push((target, pos + front + Vec3::Y * 1.60));
        }
    }
    interaction.target = pick_target(transform.translation, look.yaw, &targets);
}
