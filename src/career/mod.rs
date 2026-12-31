//! Sistem karier: XP, reputasi, gaji, promosi, perusahaan.

use bevy::prelude::*;

pub mod company;
pub mod office;
pub mod promotion;
pub mod racks;
pub mod reputation;
pub mod salary;
pub mod xp;

/// Event XP bertambah (HUD/toast bisa mendengarkan tanpa polling).
#[derive(Message, Debug, Clone, Copy)]
pub struct XpGained(pub u32);

/// Event reputasi berubah.
#[derive(Message, Debug, Clone, Copy)]
pub struct ReputationChanged(pub i32);

/// Plugin karier M3: event XP/reputasi. Aturan murni ada di submodul dan
/// diterapkan oleh `ShiftPlugin` saat task selesai/gagal.
pub struct CareerPlugin;

impl Plugin for CareerPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<XpGained>()
            .add_message::<ReputationChanged>();
    }
}
