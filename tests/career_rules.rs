//! Uji aturan karier dan waktu shift Milestone 1.

use it_sims::career::reputation::{self, FAIL_DELTA, RESOLVE_DELTA};
use it_sims::career::salary::shift_pay;
use it_sims::career::xp::{DNS_INCIDENT_XP, task_xp};
use it_sims::incidents::{ActiveIncident, IncidentKind, IncidentStatus, format_mmss};
use it_sims::save::model::SaveData;
use it_sims::shift::clock::{ShiftClock, format_game_time, format_remaining};
use it_sims::shift::recap::{LastRecap, finish_shift};

#[test]
fn dns_incident_xp_and_reputation_rules() {
    assert_eq!(DNS_INCIDENT_XP, 40);
    assert_eq!(RESOLVE_DELTA, 1);
    assert_eq!(FAIL_DELTA, -3);
    assert_eq!(reputation::clamp(120), 100);
    assert_eq!(reputation::clamp(-5), 0);
}

#[test]
fn repeat_xp_decays_but_never_below_floor() {
    let first = task_xp(40, 0, false);
    let second = task_xp(40, 1, false);
    assert_eq!(first, 40);
    assert_eq!(second, 28);
    assert!(task_xp(40, 30, false) >= 8);
}

#[test]
fn junior_salary_is_150k_per_shift() {
    assert_eq!(shift_pay("junior_noc"), 150_000);
}

#[test]
fn incident_sla_fails_when_expired() {
    let mut incident = ActiveIncident::begin(IncidentKind::DnsMisconfig, 240.0);
    assert!(incident.is_active());
    assert!(!incident.tick(10.0));
    assert!(!incident.tick(200.0));
    assert!(incident.tick(40.0));
    assert_eq!(incident.status, IncidentStatus::Failed);
    assert_eq!(format_mmss(incident.sla_remaining), "00:00");
}

#[test]
fn shift_clock_runs_8_minutes_real_and_formats_game_hour() {
    let mut clock = ShiftClock::default();
    clock.advance(90.0);
    assert_eq!(format_game_time(&clock), "09:30");
    assert_eq!(format_remaining(clock.remaining()), "6:30");
    clock.advance(1_000.0);
    assert!(clock.finished());
}

#[test]
fn recap_adds_salary_and_increments_shift_count() {
    let mut data = SaveData {
        money: 10_000,
        ..Default::default()
    };
    let recap = finish_shift(&mut data, 1, 0, 40, 1);
    assert_eq!(recap.salary, 150_000);
    assert_eq!(data.money, 160_000);
    assert_eq!(data.shifts_worked, 1);
    assert_eq!(recap.mentor_key(), "recap.mentor_success");
    let failed = LastRecap {
        failed: 1,
        resolved: 0,
        ..recap
    };
    assert_eq!(failed.mentor_key(), "recap.mentor_fail");
}
