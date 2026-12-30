//! Konstanta kurva XP sesuai SPESIFIKASI-AI.md Bagian 9.
//!
//! XP lama dan sulit di semua tingkat. Angka ini acuan; boleh dituning
//! sekitar ±20%, tidak boleh dipercepat drastis.

/// Total XP kumulatif yang dibutuhkan untuk siap ujian promosi:
/// Junior→Engineer, Engineer→Senior, Senior→Kepala NOC.
pub const PROMOTION_XP: [u32; 3] = [3_000, 9_000, 20_000];

/// Batas bawah pengali XP saat task jenis sama diulang (20% XP dasar).
pub const MIN_REPEAT_FRACTION: f32 = 0.2;

/// Pengali XP tiap pengulangan task sama dalam 7 hari terakhir (`0.7^n`).
pub const REPEAT_DECAY: f32 = 0.7;
