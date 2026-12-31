//! State game utama sesuai SPESIFIKASI-AI.md Bagian 5.

use bevy::prelude::*;

/// Alur state global permainan.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Boot,
    MainMenu,
    SlotSelect,
    CharacterCreate,
    Tutorial,
    Shift,
    Sandbox,
    Glossary,
    Settings,
    About,
    PromotionExam,
    CompanyTransfer,
    Fired,
}

/// Sub-state saat berada di `GameState::Shift`.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShiftPhase {
    #[default]
    Briefing,
    Working,
    Paused,
    Recap,
}

/// Overlay yang menutupi gameplay tanpa mengganti state global.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveOverlay {
    #[default]
    None,
    Map,
    RouterConfig,
    Terminal,
    DeviceManager,
    /// Layar monitor meja NOC/IT: launcher aplikasi perangkat.
    Monitor,
    Store,
    Arrange,
}

/// Apakah kontrol pemain (gerak, lihat, interaksi) boleh aktif sekarang.
pub fn gameplay_input_enabled(
    state: &GameState,
    phase: &ShiftPhase,
    overlay: &ActiveOverlay,
) -> bool {
    *state == GameState::Shift && *phase == ShiftPhase::Working && *overlay == ActiveOverlay::None
}

/// Apakah timer shift/SLA boleh berjalan (berhenti saat jeda & briefing).
pub fn shift_timer_running(phase: &ShiftPhase) -> bool {
    *phase == ShiftPhase::Working
}
