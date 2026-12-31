//! Kabel ditarik bebas pakai jari (mini-game fiber/kabel, patch panel).
//!
//! Koordinat ternormalisasi layar 0..1. Sentuh konektor untuk memegang,
//! seret bebas, lepas di port tujuan yang valid maka terkunci; lepas di
//! tempat salah kabel kembali ke posisi awal. Spline visual hanya
//! diperbarui saat diseret, sesudah terkunci/ kembali diam.

use bevy::prelude::*;

/// Posisi awal konektor kabel (fraksi layar).
pub const DRAG_START: Vec2 = Vec2::new(0.24, 0.66);
/// Posisi port tujuan (fraksi layar).
pub const DRAG_PORT: Vec2 = Vec2::new(0.76, 0.66);
/// Radius sentuh untuk memegang konektor.
pub const DRAG_GRAB_RADIUS: f32 = 0.11;
/// Radius lepas yang masih dianggap masuk port.
pub const DRAG_LOCK_RADIUS: f32 = 0.10;

/// Hasil melepas kabel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragRelease {
    /// Masuk port valid, terkunci.
    Locked,
    /// Salah tempat, kembali ke awal.
    Returned,
    /// Tidak sedang memegang kabel.
    Idle,
}

/// State seret kabel. Murni, teruji tanpa UI.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct CableDrag {
    pub pos: Vec2,
    pub dragging: bool,
    pub locked: bool,
}

impl Default for CableDrag {
    fn default() -> Self {
        Self {
            pos: DRAG_START,
            dragging: false,
            locked: false,
        }
    }
}

impl CableDrag {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Mulai memegang bila sentuhan dekat konektor dan belum terkunci.
    pub fn grab(&mut self, touch: Vec2) -> bool {
        if self.locked || touch.distance(self.pos) > DRAG_GRAB_RADIUS {
            return false;
        }
        self.dragging = true;
        self.pos = touch;
        true
    }

    /// Seret konektor mengikuti jari (dijepit di layar).
    pub fn drag_to(&mut self, touch: Vec2) {
        if self.dragging && !self.locked {
            self.pos = touch.clamp(Vec2::splat(0.03), Vec2::splat(0.97));
        }
    }

    /// Lepas: dekat port terkunci di port, selain itu kembali awal.
    pub fn release(&mut self) -> DragRelease {
        if !self.dragging {
            return DragRelease::Idle;
        }
        self.dragging = false;
        if self.pos.distance(DRAG_PORT) <= DRAG_LOCK_RADIUS {
            self.pos = DRAG_PORT;
            self.locked = true;
            DragRelease::Locked
        } else {
            self.pos = DRAG_START;
            DragRelease::Returned
        }
    }

    /// Titik spline visual dari jangkar kiri ke konektor, melorot di
    /// tengah. `n` titik, ujung persis di jangkar dan konektor.
    pub fn spline_points(&self, n: usize) -> Vec<Vec2> {
        let anchor = Vec2::new(0.10, DRAG_START.y);
        let mid = (anchor + self.pos) * 0.5 + Vec2::new(0.0, 0.07);
        (0..n)
            .map(|i| {
                let t = if n <= 1 {
                    0.0
                } else {
                    i as f32 / (n - 1) as f32
                };
                // Kurva kuadratik Bezier anchor -> mid -> konektor.
                anchor * (1.0 - t) * (1.0 - t) + mid * 2.0 * (1.0 - t) * t + self.pos * t * t
            })
            .collect()
    }
}
