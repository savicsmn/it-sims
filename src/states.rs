//! State game utama sesuai SPESIFIKASI-AI.md Bagian 5.

use bevy::prelude::States;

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
