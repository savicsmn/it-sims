//! Generator task harian ter-seed dan definisi insiden.
//!
//! Milestone 3: pool insiden Junior+Engineer dan task rutin dari
//! `assets/data/incidents.ron`, generator harian ter-seed, SLA per task.

use bevy::prelude::*;

pub mod definitions;
pub mod generator;
pub mod sla;

pub use definitions::{
    IncidentDefinition, IncidentKind, Priority, TaskAction, definition, definitions,
    pool_for_company, pool_for_rank,
};
pub use generator::{
    CareerSimShift, DailyPlan, PlannedTask, SimShift, TaskVariables, activate_task,
    activate_task_event, event_task_id, generate_plan, generate_plan_full, incident_for_day,
    seed_for, simulate_career, simulate_shifts,
};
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

/// Satu task/insiden yang sedang berjalan dalam shift.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct ActiveIncident {
    pub kind: Option<IncidentKind>,
    /// ID definisi task M3 (mis. `dns_misconfig`, `check_dashboard`).
    pub definition_id: Option<String>,
    pub action: Option<TaskAction>,
    pub priority: Priority,
    pub base_xp: u32,
    pub rep_resolve: i32,
    pub rep_fail: i32,
    pub variables: Option<TaskVariables>,
    pub status: IncidentStatus,
    pub sla_total: f32,
    pub sla_remaining: f32,
}

impl Default for ActiveIncident {
    fn default() -> Self {
        Self {
            kind: None,
            definition_id: None,
            action: None,
            priority: Priority::Rendah,
            base_xp: 0,
            rep_resolve: 0,
            rep_fail: 0,
            variables: None,
            status: IncidentStatus::Inactive,
            sla_total: 0.0,
            sla_remaining: 0.0,
        }
    }
}

impl ActiveIncident {
    /// Mulai insiden baru dengan SLA penuh (kompatibilitas M1).
    pub fn begin(kind: IncidentKind, sla_secs: f32) -> Self {
        Self {
            kind: Some(kind),
            definition_id: Some(kind.id().to_string()),
            action: Some(TaskAction::Config),
            priority: kind.priority(),
            base_xp: kind.base_xp(),
            rep_resolve: 2,
            rep_fail: -4,
            variables: None,
            status: IncidentStatus::Active,
            sla_total: sla_secs,
            sla_remaining: sla_secs,
        }
    }

    /// Mulai task M3 dari definisinya.
    pub fn begin_task(def: &IncidentDefinition, sla_secs: f32, variables: TaskVariables) -> Self {
        Self {
            kind: Some(
                if matches!(def.id.as_str(), "dns_misconfig" | "office_dns_wrong") {
                    IncidentKind::DnsMisconfig
                } else {
                    IncidentKind::Other
                },
            ),
            definition_id: Some(def.id.clone()),
            action: Some(def.action),
            priority: def.priority,
            base_xp: def.base_xp,
            rep_resolve: def.rep_resolve,
            rep_fail: def.rep_fail,
            variables: Some(variables),
            status: IncidentStatus::Active,
            sla_total: sla_secs,
            sla_remaining: sla_secs,
        }
    }

    pub fn definition(&self) -> Option<&'static IncidentDefinition> {
        self.definition_id.as_deref().and_then(definition)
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
        app.init_resource::<ActiveIncident>()
            .init_resource::<DailyPlan>();
    }
}
