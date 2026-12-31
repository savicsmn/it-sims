//! Mini-game urutan daya PSU/UPS (PRD Bagian 16):
//! nyalakan core dulu, lalu distribusi, akses, terakhir AP/ONT remote.
//! Salah urutan bisa diulang tanpa game over.

/// Kunci i18n langkah PSU, urut langkah yang benar.
pub const PSU_STEPS: [&str; 4] = [
    "minigame.psu.step.0",
    "minigame.psu.step.1",
    "minigame.psu.step.2",
    "minigame.psu.step.3",
];

/// State machine mini-game PSU/UPS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PsuGame {
    pub step: usize,
    pub mistakes: usize,
    pub done: bool,
}

impl PsuGame {
    pub fn new() -> Self {
        Self::default()
    }

    /// Kerjakan langkah `step` (indeks `PSU_STEPS`).
    pub fn do_step(&mut self, step: usize) -> bool {
        if self.done || step != self.step {
            if !self.done {
                self.mistakes += 1;
            }
            return false;
        }
        self.step += 1;
        if self.step >= PSU_STEPS.len() {
            self.done = true;
        }
        true
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}
