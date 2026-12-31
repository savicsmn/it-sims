//! Mini-game crimping kabel LAN T568B (PRD Bagian 16).
//!
//! Pemain menyusun 8 warna urutan standar T568B; warna salah dicatat
//! sebagai kesalahan dan tidak terkunci, bisa dicoba lagi.

/// Urutan warna standar T568B (pin 1..=8).
pub const T568B: [&str; 8] = [
    "white_orange",
    "orange",
    "white_green",
    "blue",
    "white_blue",
    "green",
    "white_brown",
    "brown",
];

/// Kunci i18n nama warna T568B, sejajar indeks `T568B`.
pub const T568B_KEYS: [&str; 8] = [
    "minigame.cable.color.white_orange",
    "minigame.cable.color.orange",
    "minigame.cable.color.white_green",
    "minigame.cable.color.blue",
    "minigame.cable.color.white_blue",
    "minigame.cable.color.green",
    "minigame.cable.color.white_brown",
    "minigame.cable.color.brown",
];

/// State machine mini-game kabel: warna yang sudah terpasang benar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CableGame {
    /// Indeks warna `T568B` yang sudah terpasang, urut pin 1..=8.
    pub placed: Vec<usize>,
    pub mistakes: usize,
    pub done: bool,
}

impl CableGame {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pin berikutnya yang harus diisi (0..=8).
    pub fn step(&self) -> usize {
        self.placed.len()
    }

    /// Pasang warna `color_index` (indeks `T568B`) di pin berikutnya.
    /// Benar bila sesuai urutan T568B; salah menambah kesalahan dan
    /// warna tidak terpasang, pemain bisa mencoba lagi.
    pub fn place(&mut self, color_index: usize) -> bool {
        if self.done {
            return false;
        }
        if color_index == self.placed.len() {
            self.placed.push(color_index);
            if self.placed.len() >= T568B.len() {
                self.done = true;
            }
            true
        } else {
            self.mistakes += 1;
            false
        }
    }

    /// Alias langkah generik untuk UI (`MinigameStep` = indeks warna).
    pub fn do_step(&mut self, step: usize) -> bool {
        self.place(step)
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}
