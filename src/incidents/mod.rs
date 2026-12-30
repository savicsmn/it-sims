//! Generator task harian ter-seed dan definisi insiden.
//!
//! Milestone 1 membatasi diri pada satu insiden config bebas (DNS salah)
//! dengan SLA. Pool lengkap dan generator berbasis RON menyusul M3.

use bevy::prelude::*;

pub mod definitions;
pub mod generator;
pub mod sla;

pub use definitions::{IncidentKind, Priority};
pub use generator::incident_for_day;
pub use sla::format_mmss;

/// Status siklus hidup insiden aktif.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IncidentStatus {
    #[default]
    Inactive,
    Active,
    Resolved,
    Failed,
}

/// Satu insiden yang sedang berjalan dalam shift.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct ActiveIncident {
    pub kind: Option<IncidentKind>,
    pub status: IncidentStatus,
    pub sla_total: f32,
    pub sla_remaining: f32,
}

impl Default for ActiveIncident {
    fn default() -> Self {
        Self {
            kind: None,
            status: IncidentStatus::Inactive,
            sla_total: 0.0,
            sla_remaining: 0.0,
        }
    }
}

impl ActiveIncident {
    /// Mulai insiden baru dengan SLA penuh.
    pub fn begin(kind: IncidentKind, sla_secs: f32) -> Self {
        Self {
            kind: Some(kind),
            status: IncidentStatus::Active,
            sla_total: sla_secs,
            sla_remaining: sla_secs,
        }
    }

    pub fn is_active(&self) -> bool {
        self.status == IncidentStatus::Active
    }

    pub fn is_resolved(&self) -> bool {
        self.status == IncidentStatus::Resolved
    }

    /// Kurangi SLA; mengembalikan true tepat saat SLA habis.
    pub fn tick(&mut self, delta_secs: f32) -> bool {
        if !self.is_active() {
            return false;
        }
        self.sla_remaining = (self.sla_remaining - delta_secs).max(0.0);
        if self.sla_remaining <= 0.0 {
            self.status = IncidentStatus::Failed;
            true
        } else {
            false
        }
    }

    pub fn mark_resolved(&mut self) -> bool {
        if self.is_active() {
            self.status = IncidentStatus::Resolved;
            true
        } else {
            false
        }
    }

    pub fn mark_failed(&mut self) -> bool {
        if self.is_active() {
            self.status = IncidentStatus::Failed;
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Plugin insiden: resource insiden aktif. Logika murni ada di submodul.
pub struct IncidentsPlugin;

impl Plugin for IncidentsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveIncident>();
    }
}
