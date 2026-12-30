//! Syarat promosi: XP cukup plus lulus ujian.
//!
//! Milestone 1 hanya menyediakan pengecekan XP; ujian promosi dikerjakan M4.

use super::xp::next_promotion_xp;

/// True bila XP sudah mencapai ambang ujian promosi berikutnya.
pub fn xp_ready_for_exam(rank: &str, xp: u32) -> bool {
    next_promotion_xp(rank).is_some_and(|threshold| xp >= threshold)
}
