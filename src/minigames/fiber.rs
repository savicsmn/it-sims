//! Mini-game konektor fiber SC/APC (PRD Bagian 16):
//! pilih konektor -> bersihkan -> colok SC/APC -> cek OPM.
//!
//! Salah urutan tidak game over: kesalahan dicatat, redaman tetap
//! tinggi, langkah bisa diulang. Redaman dihitung dari insertion loss
//! splitter PLC nominal (tipikal datasheet): 1:4 = 7,2 dB,
//! 1:8 = 10,5 dB, 1:16 = 13,8 dB, terhadap anggaran PON 28 dB.

/// Kunci i18n langkah fiber, urut langkah yang benar.
pub const FIBER_STEPS: [&str; 4] = [
    "minigame.fiber.step.0",
    "minigame.fiber.step.1",
    "minigame.fiber.step.2",
    "minigame.fiber.step.3",
];

/// Insertion loss nominal splitter PLC 1:4 (dB).
pub const SPLITTER_LOSS_1X4_DB: f32 = 7.2;
/// Insertion loss nominal splitter PLC 1:8 (dB).
pub const SPLITTER_LOSS_1X8_DB: f32 = 10.5;
/// Insertion loss nominal splitter PLC 1:16 (dB).
pub const SPLITTER_LOSS_1X16_DB: f32 = 13.8;
/// Anggaran redaman profil PON GPON B+ (dB).
pub const PON_BUDGET_DB: f32 = 28.0;
/// Redaman sehat jalur latihan: splitter 1:8 + fiber/konektor/splice,
/// sama dengan link OLT-pelanggan topologi default (19,5 dB).
pub const HEALTHY_ATTENUATION_DB: f32 = 19.5;
/// Penalti konektor kotor sebelum dibersihkan dan dicolok benar.
pub const DIRTY_CONNECTOR_PENALTY_DB: f32 = 12.0;

/// Insertion loss nominal splitter 1:`ratio`; `None` untuk rasio lain.
pub fn splitter_loss_db(ratio: u32) -> Option<f32> {
    match ratio {
        4 => Some(SPLITTER_LOSS_1X4_DB),
        8 => Some(SPLITTER_LOSS_1X8_DB),
        16 => Some(SPLITTER_LOSS_1X16_DB),
        _ => None,
    }
}

/// State machine mini-game fiber.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FiberGame {
    pub step: usize,
    pub mistakes: usize,
    pub done: bool,
    pub attenuation_db: f32,
}

impl Default for FiberGame {
    fn default() -> Self {
        Self::new()
    }
}

impl FiberGame {
    /// Mulai dengan konektor kotor: redaman di atas anggaran PON.
    pub fn new() -> Self {
        Self {
            step: 0,
            mistakes: 0,
            done: false,
            attenuation_db: HEALTHY_ATTENUATION_DB + DIRTY_CONNECTOR_PENALTY_DB,
        }
    }

    /// Kerjakan langkah `step` (indeks `FIBER_STEPS`). Benar bila sesuai
    /// urutan; salah urutan menambah kesalahan tanpa mengunci permainan.
    /// Setelah bersih + colok (langkah 2 selesai) redaman turun sehat.
    pub fn do_step(&mut self, step: usize) -> bool {
        if self.done || step != self.step {
            if !self.done {
                self.mistakes += 1;
            }
            return false;
        }
        self.step += 1;
        if self.step >= 3 {
            self.attenuation_db = HEALTHY_ATTENUATION_DB;
        }
        if self.step >= FIBER_STEPS.len() {
            self.done = true;
        }
        true
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}
