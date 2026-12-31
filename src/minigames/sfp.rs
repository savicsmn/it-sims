//! Mini-game modul SFP (PRD Bagian 16):
//! matikan port -> lepas bail handle -> cabut modul rusak -> pasang
//! modul baru -> nyalakan -> cek link/LED. Salah urutan bisa diulang.

/// Kunci i18n langkah SFP, urut langkah yang benar.
pub const SFP_STEPS: [&str; 6] = [
    "minigame.sfp.step.0",
    "minigame.sfp.step.1",
    "minigame.sfp.step.2",
    "minigame.sfp.step.3",
    "minigame.sfp.step.4",
    "minigame.sfp.step.5",
];

/// State machine mini-game SFP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SfpGame {
    pub step: usize,
    pub mistakes: usize,
    pub done: bool,
}

impl SfpGame {
    pub fn new() -> Self {
        Self::default()
    }

    /// Kerjakan langkah `step` (indeks `SFP_STEPS`).
    pub fn do_step(&mut self, step: usize) -> bool {
        if self.done || step != self.step {
            if !self.done {
                self.mistakes += 1;
            }
            return false;
        }
        self.step += 1;
        if self.step >= SFP_STEPS.len() {
            self.done = true;
        }
        true
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}
