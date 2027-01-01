//! Uji acuan kurva XP dari SPESIFIKASI-AI.md Bagian 9.

use it_sims::career::xp::{MIN_REPEAT_FRACTION, PROMOTION_XP, REPEAT_DECAY};

#[test]
fn promotion_thresholds_match_spec() {
    assert_eq!(PROMOTION_XP, [5_000, 16_000, 38_000]);
}

#[test]
fn promotion_thresholds_are_strictly_increasing() {
    assert!(PROMOTION_XP[0] < PROMOTION_XP[1]);
    assert!(PROMOTION_XP[1] < PROMOTION_XP[2]);
}

#[test]
fn repeat_decay_and_floor_match_spec() {
    assert!((REPEAT_DECAY - 0.7).abs() < f32::EPSILON);
    assert!((MIN_REPEAT_FRACTION - 0.2).abs() < f32::EPSILON);
}
