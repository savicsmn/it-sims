//! Satu shift = satu hari: jam, jadwal, rekap, dan aturan hadiah/hukuman.

use bevy::prelude::*;

pub mod clock;
pub mod recap;
pub mod schedule;

use clock::{SHIFT_SECONDS, ShiftClock};
use recap::LastRecap;

use crate::career::reputation;
use crate::devices::led::NetworkStatus;
use crate::incidents::definitions::IncidentKind;
use crate::incidents::{ActiveIncident, IncidentStatus, incident_for_day};
use crate::network::model::RouterConfig;
use crate::save::storage::DataDir;
use crate::save::{ActiveGame, model};
use crate::states::{ActiveOverlay, GameState, ShiftPhase};

/// Akumulasi hadiah selama satu shift berjalan.
#[derive(Resource, Debug, Default, Clone)]
pub struct ShiftTally {
    pub xp_gained: u32,
    pub rep_delta: i32,
    pub resolved: u32,
    pub failed: u32,
}

impl ShiftTally {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Mulai hari kerja: reset jam, pasang config router rusak, dan insiden baru.
pub fn begin_working_day(
    data: &mut model::SaveData,
    clock: &mut ShiftClock,
    incident: &mut ActiveIncident,
    router: &mut RouterConfig,
    status: &mut NetworkStatus,
    tally: &mut ShiftTally,
) {
    clock.reset();
    tally.reset();
    data.resolved_today = false;
    *router = RouterConfig::faulty(data.day);
    *incident = incident_for_day(data.day);
    *status = NetworkStatus::DnsFailure;
}

/// Terapkan kemenangan insiden: XP, reputasi, status jaringan, autosave.
pub fn apply_incident_resolved(
    game: &mut ActiveGame,
    incident: &mut ActiveIncident,
    status: &mut NetworkStatus,
    tally: &mut ShiftTally,
    dir: &DataDir,
) -> bool {
    if !incident.mark_resolved() {
        return false;
    }
    let xp = incident
        .kind
        .map(IncidentKind::base_xp)
        .unwrap_or(model_xp_default());
    game.data.xp = game.data.xp.saturating_add(xp);
    game.data.incidents_resolved = game.data.incidents_resolved.saturating_add(1);
    game.data.resolved_today = true;
    game.data.reputation = reputation::clamp(game.data.reputation + reputation::RESOLVE_DELTA);
    tally.xp_gained = tally.xp_gained.saturating_add(xp);
    tally.rep_delta += reputation::RESOLVE_DELTA;
    tally.resolved += 1;
    *status = NetworkStatus::Healthy;
    if let Err(err) = game.save(dir) {
        warn!("autosave setelah insiden selesai gagal: {err}");
    }
    true
}

fn model_xp_default() -> u32 {
    crate::career::xp::DNS_INCIDENT_XP
}

/// Terapkan kegagalan SLA: reputasi turun, tanpa XP.
pub fn apply_incident_failed(game: &mut ActiveGame, tally: &mut ShiftTally, dir: &DataDir) {
    game.data.reputation = reputation::clamp(game.data.reputation + reputation::FAIL_DELTA);
    tally.rep_delta += reputation::FAIL_DELTA;
    tally.failed += 1;
    if let Err(err) = game.save(dir) {
        warn!("autosave setelah SLA gagal: {err}");
    }
}

/// Sistem: majukan jam dan SLA saat fase Working (termasuk saat form config
/// terbuka). Saat jam habis, tutup shift dan masuk Recap.
#[allow(clippy::too_many_arguments)]
pub fn tick_shift(
    time: Res<Time>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut next_phase: ResMut<NextState<ShiftPhase>>,
    mut overlay: ResMut<ActiveOverlay>,
    mut clock: ResMut<ShiftClock>,
    mut incident: ResMut<ActiveIncident>,
    mut game: ResMut<ActiveGame>,
    dir: Res<DataDir>,
    mut tally: ResMut<ShiftTally>,
    mut recap: ResMut<LastRecap>,
) {
    if *state.get() != GameState::Shift {
        return;
    }
    if !crate::states::shift_timer_running(phase.get()) {
        return;
    }
    let delta = time.delta_secs();
    clock.advance(delta);

    let sla_expired = incident.tick(delta);
    if sla_expired {
        apply_incident_failed(&mut game, &mut tally, &dir);
    }

    if clock.finished() {
        let new_recap = recap::finish_shift(
            &mut game.data,
            tally.resolved,
            tally.failed,
            tally.xp_gained,
            tally.rep_delta,
        );
        *recap = new_recap;
        if let Err(err) = game.save(&dir) {
            warn!("autosave akhir shift gagal: {err}");
        }
        *overlay = ActiveOverlay::None;
        next_phase.set(ShiftPhase::Recap);
    }
}

/// Sistem: saat Working dimulai, pastikan insiden & jam sudah jalan.
#[allow(clippy::too_many_arguments)]
pub fn ensure_working_started(
    phase: Res<State<ShiftPhase>>,
    state: Res<State<GameState>>,
    mut incident: ResMut<ActiveIncident>,
    mut game: ResMut<ActiveGame>,
    mut clock: ResMut<ShiftClock>,
    mut router: ResMut<RouterConfig>,
    mut status: ResMut<NetworkStatus>,
    mut tally: ResMut<ShiftTally>,
) {
    let _ = (SHIFT_SECONDS, IncidentStatus::Inactive);
    if *state.get() == GameState::Shift
        && *phase.get() == ShiftPhase::Working
        && incident.kind.is_none()
    {
        begin_working_day(
            &mut game.data,
            &mut clock,
            &mut incident,
            &mut router,
            &mut status,
            &mut tally,
        );
    }
}

pub struct ShiftPlugin;

impl Plugin for ShiftPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShiftClock>()
            .init_resource::<ShiftTally>()
            .init_resource::<LastRecap>()
            .add_systems(Update, (ensure_working_started, tick_shift).chain());
    }
}
