//! Jam shift dipercepat dan timer SLA.
//!
//! 1 detik nyata = 1 menit game. Shift 8 jam = 480 detik nyata.
//! Shift siang mulai 08.00, shift malam mulai 22.00 (M3).

use bevy::prelude::*;

/// Durasi satu shift dalam detik nyata.
pub const SHIFT_SECONDS: f32 = 480.0;
/// Menit game saat shift siang dimulai (08.00).
pub const SHIFT_START_MINUTE: u32 = 8 * 60;
/// Menit game saat shift malam dimulai (22.00).
pub const NIGHT_START_MINUTE: u32 = 22 * 60;

/// Waktu berjalan di dalam shift aktif.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct ShiftClock {
    pub elapsed: f32,
    pub night: bool,
}

impl ShiftClock {
    pub fn reset(&mut self) {
        self.elapsed = 0.0;
        self.night = false;
    }

    pub fn reset_for(&mut self, night: bool) {
        self.elapsed = 0.0;
        self.night = night;
    }

    pub fn advance(&mut self, delta: f32) {
        self.elapsed = (self.elapsed + delta).min(SHIFT_SECONDS);
    }

    pub fn finished(&self) -> bool {
        self.elapsed >= SHIFT_SECONDS
    }

    /// Menit game sejak tengah malam (0..1440).
    pub fn game_minute(&self) -> u32 {
        let start = if self.night {
            NIGHT_START_MINUTE
        } else {
            SHIFT_START_MINUTE
        };
        (start + self.elapsed as u32) % (24 * 60)
    }

    /// Sisa waktu shift dalam detik nyata.
    pub fn remaining(&self) -> f32 {
        (SHIFT_SECONDS - self.elapsed).max(0.0)
    }
}

/// Format jam game `HH:MM`.
pub fn format_game_time(clock: &ShiftClock) -> String {
    let minute = clock.game_minute();
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Format sisa waktu shift `M:SS`.
pub fn format_remaining(seconds: f32) -> String {
    let total = seconds.max(0.0).ceil() as u32;
    format!("{}:{:02}", total / 60, total % 60)
}
