//! Sistem karier: XP, reputasi, gaji, promosi, perusahaan.

use bevy::prelude::*;

pub mod company;
pub mod promotion;
pub mod reputation;
pub mod salary;
pub mod xp;

/// Plugin karier. Milestone 1 belum memiliki sistem ECS sendiri; aturan
/// karier dipakai oleh `ShiftPlugin` dan UI. Event `XpGained` dan
/// `ReputationChanged` ditambahkan saat M3 membutuhkan pendengar.
pub struct CareerPlugin;

impl Plugin for CareerPlugin {
    fn build(&self, _app: &mut App) {}
}
