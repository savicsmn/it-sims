//! Satu shift = satu hari: jam, rencana task harian, SLA, rekap, dan
//! aturan hadiah/hukuman (Milestone 3).
//!
//! Alur: briefing -> task muncul bertahap dari `DailyPlan` ter-seed ->
//! task aktif diselesaikan lewat dashboard/terminal/config/interaksi ->
//! XP (pengulangan mengecil, bonus pertama kali, bonus alat, bonus malam)
//! dan reputasi diterapkan -> reputasi 0 memicu state Fired -> jam habis
//! masuk rekap + gaji (lembur malam 1,5x).

use bevy::prelude::*;

pub mod clock;
pub mod recap;
pub mod schedule;

use clock::ShiftClock;
use recap::LastRecap;

use crate::career::company::{budget_upgrade_level, topology_for_company};
use crate::career::{reputation, salary, xp};
use crate::devices::led::NetworkStatus;
use crate::incidents::{
    ActiveIncident, DailyPlan, IncidentStatus, TaskAction, activate_task_event, generate_plan_full,
};
use crate::live_network::LiveNetwork;
use crate::network::model::{NetworkState, RouterConfig};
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

/// Siapkan rencana hari ini (dipakai briefing dan awal Working).
pub fn prepare_plan(slot: usize, data: &model::SaveData) -> DailyPlan {
    let competitor = if data.competitor_company.is_empty() {
        None
    } else {
        Some(data.competitor_company.as_str())
    };
    let mut plan = generate_plan_full(
        slot,
        data.day,
        &data.company,
        &data.rank,
        &data.task_history,
        competitor,
    );
    // Mitigasi anggaran Kepala NOC (M5): UPS besar meniadakan tekanan SLA
    // event listrik; stok SFP melonggarkan SLA task fisik 10%.
    if plan.event_key == "event.power" && budget_upgrade_level(data, "ups_capacity") > 0 {
        plan.event_sla_permille = 1000;
    }
    if budget_upgrade_level(data, "sfp_stock") > 0 {
        plan.physical_sla_permille = 1100;
    }
    plan
}

/// Mulai hari kerja: buat rencana ter-seed, reset jam, pasang config router
/// rusak (insiden DNS tetap bisa muncul), aktifkan task pertama.
#[allow(clippy::too_many_arguments)]
pub fn begin_working_day(
    slot: usize,
    data: &mut model::SaveData,
    clock: &mut ShiftClock,
    plan: &mut DailyPlan,
    incident: &mut ActiveIncident,
    router: &mut RouterConfig,
    status: &mut NetworkStatus,
    tally: &mut ShiftTally,
    network: &mut NetworkState,
) {
    *plan = prepare_plan(slot, data);
    // Topologi + merek dominan perusahaan saat ini (berubah saat pindah).
    *network = topology_for_company(&data.company, &data.company_upgrades);
    clock.reset_for(plan.night);
    tally.reset();
    data.resolved_today = false;
    *router = RouterConfig::faulty(data.day);
    *status = NetworkStatus::DnsFailure;
    incident.clear();
    activate_due_task(plan, incident, clock.elapsed);
}

/// Aktifkan task berikutnya bila waktunya sudah tiba dan tidak ada task aktif.
pub fn activate_due_task(
    plan: &mut DailyPlan,
    incident: &mut ActiveIncident,
    elapsed: f32,
) -> bool {
    if incident.is_active() {
        return false;
    }
    let Some(task) = plan.next_pending() else {
        return false;
    };
    if elapsed < task.spawn_at_secs {
        return false;
    }
    let task = task.clone();
    plan.next_index += 1;
    // SLA: task event mengikuti tekanan/mitigasi event; task fisik lain
    // mengikuti stok SFP anggaran.
    let permille = if plan.event_task_id.as_deref() == Some(task.definition_id.as_str()) {
        plan.event_sla_permille
    } else if task.definition().category == "physical" {
        plan.physical_sla_permille
    } else {
        1000
    };
    *incident = activate_task_event(&task, plan.night, permille);
    true
}

/// XP task yang baru selesai: dasar x pengulangan x bonus pertama kali
/// x bonus alat x bonus malam.
pub fn resolved_task_xp(data: &model::SaveData, incident: &ActiveIncident, night: bool) -> u32 {
    let Some(def) = incident.definition() else {
        return incident.base_xp;
    };
    let repeats = data.repeat_count(&def.id);
    let first_time = !data.has_done_task(&def.id);
    let mut value = xp::task_xp(def.base_xp, repeats, first_time) as f32;
    value *= salary::tool_xp_multiplier(&data.owned_tools, &def.category);
    if night {
        value *= salary::NIGHT_XP_MULTIPLIER;
    }
    value.round() as u32
}

/// Terapkan kemenangan task aktif: XP, reputasi, riwayat, autosave.
/// Mengembalikan XP yang diberikan (0 bila tidak ada task aktif).
pub fn apply_incident_resolved(
    game: &mut ActiveGame,
    incident: &mut ActiveIncident,
    status: &mut NetworkStatus,
    tally: &mut ShiftTally,
    plan: &mut DailyPlan,
    dir: &DataDir,
) -> u32 {
    if !incident.is_active() {
        return 0;
    }
    let gained = resolved_task_xp(&game.data, incident, plan.night);
    let rep_delta = incident.rep_resolve;
    let definition_id = incident.definition_id.clone().unwrap_or_default();
    let is_routine = incident.definition().is_some_and(|def| def.is_routine());
    if !incident.mark_resolved() {
        return 0;
    }
    game.data.xp = game.data.xp.saturating_add(gained);
    if !is_routine {
        game.data.incidents_resolved = game.data.incidents_resolved.saturating_add(1);
    }
    game.data.resolved_today = true;
    game.data.reputation = reputation::clamp(game.data.reputation + rep_delta);
    game.data.record_task(&definition_id, true);
    tally.xp_gained = tally.xp_gained.saturating_add(gained);
    tally.rep_delta += rep_delta;
    tally.resolved += 1;
    plan.done += 1;
    if matches!(definition_id.as_str(), "dns_misconfig" | "office_dns_wrong") {
        *status = NetworkStatus::Healthy;
    }
    if let Err(err) = game.save(dir) {
        warn!("autosave setelah task selesai gagal: {err}");
    }
    gained
}

/// Selesaikan task aktif bila cara penyelesaiannya cocok dengan `action`.
/// Dipakai dashboard (OpenMap), terminal, dan interaksi perangkat.
pub fn try_resolve_with_action(
    action: TaskAction,
    game: &mut ActiveGame,
    incident: &mut ActiveIncident,
    status: &mut NetworkStatus,
    tally: &mut ShiftTally,
    plan: &mut DailyPlan,
    dir: &DataDir,
) -> u32 {
    if incident.is_active() && incident.action == Some(action) {
        apply_incident_resolved(game, incident, status, tally, plan, dir)
    } else {
        0
    }
}

/// Terapkan kegagalan SLA: reputasi turun, tanpa XP, riwayat dicatat.
pub fn apply_incident_failed(
    game: &mut ActiveGame,
    incident: &ActiveIncident,
    tally: &mut ShiftTally,
    plan: &mut DailyPlan,
    dir: &DataDir,
) {
    let rep_delta = incident.rep_fail;
    game.data.reputation = reputation::clamp(game.data.reputation + rep_delta);
    if let Some(id) = &incident.definition_id {
        game.data.record_task(id, false);
    }
    tally.rep_delta += rep_delta;
    tally.failed += 1;
    plan.done += 1;
    if let Err(err) = game.save(dir) {
        warn!("autosave setelah SLA gagal: {err}");
    }
}

/// Sistem: majukan jam dan SLA saat fase Working (termasuk saat form config
/// terbuka). Task berikutnya muncul bertahap; reputasi 0 = dipecat; jam
/// habis menutup shift dan masuk Recap.
#[allow(clippy::too_many_arguments)]
pub fn tick_shift(
    time: Res<Time>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut next_phase: ResMut<NextState<ShiftPhase>>,
    mut overlay: ResMut<ActiveOverlay>,
    mut clock: ResMut<ShiftClock>,
    mut plan: ResMut<DailyPlan>,
    mut incident: ResMut<ActiveIncident>,
    mut game: ResMut<ActiveGame>,
    dir: Res<DataDir>,
    mut tally: ResMut<ShiftTally>,
    mut recap: ResMut<LastRecap>,
    live: Res<LiveNetwork>,
) {
    if *state.get() != GameState::Shift {
        return;
    }
    if !crate::states::shift_timer_running(phase.get()) {
        return;
    }
    let delta = time.delta_secs();
    clock.advance(delta);

    activate_due_task(&mut plan, &mut incident, clock.elapsed);
    if incident.tick(delta) {
        let failed = incident.clone();
        apply_incident_failed(&mut game, &failed, &mut tally, &mut plan, &dir);
        incident.clear();
        if reputation::is_fired(game.data.reputation) {
            game.data.fired_count = game.data.fired_count.saturating_add(1);
            if let Err(err) = game.save(&dir) {
                warn!("autosave saat dipecat gagal: {err}");
            }
            *overlay = ActiveOverlay::None;
            next_state.set(GameState::Fired);
            return;
        }
        activate_due_task(&mut plan, &mut incident, clock.elapsed);
    }

    if clock.finished() {
        // Task aktif yang belum selesai saat pulang dihitung gagal SLA.
        if incident.is_active() {
            incident.status = IncidentStatus::Failed;
            let failed = incident.clone();
            apply_incident_failed(&mut game, &failed, &mut tally, &mut plan, &dir);
            incident.clear();
            if reputation::is_fired(game.data.reputation) {
                game.data.fired_count = game.data.fired_count.saturating_add(1);
                if let Err(err) = game.save(&dir) {
                    warn!("autosave saat dipecat gagal: {err}");
                }
                *overlay = ActiveOverlay::None;
                next_state.set(GameState::Fired);
                return;
            }
        }
        let new_recap = recap::finish_shift_for(
            &mut game.data,
            tally.resolved,
            tally.failed,
            plan.total(),
            tally.xp_gained,
            tally.rep_delta,
            plan.night,
        );
        *recap = new_recap;
        recap.live_customers_repaired = live.stats.customers_repaired;
        recap.live_complaints = live.stats.complaints;
        recap.live_towers_restored = live.stats.towers_restored;
        recap.live_rep_delta = live.stats.rep_delta;
        recap.office_tickets_resolved = live.stats.office_tickets_resolved;
        recap.meetings_protected = live.stats.meetings_protected;
        recap.meeting_drops = live.stats.meeting_drops;
        recap.pages_printed = live.stats.pages_printed;
        recap.security_contained = live.stats.security_contained;
        if let Err(err) = game.save(&dir) {
            warn!("autosave akhir shift gagal: {err}");
        }
        *overlay = ActiveOverlay::None;
        next_phase.set(ShiftPhase::Recap);
    }
}

/// Sistem: saat Working dimulai, pastikan rencana & jam sudah jalan.
#[allow(clippy::too_many_arguments)]
pub fn ensure_working_started(
    phase: Res<State<ShiftPhase>>,
    state: Res<State<GameState>>,
    mut plan: ResMut<DailyPlan>,
    mut incident: ResMut<ActiveIncident>,
    mut game: ResMut<ActiveGame>,
    mut clock: ResMut<ShiftClock>,
    mut router: ResMut<RouterConfig>,
    mut status: ResMut<NetworkStatus>,
    mut tally: ResMut<ShiftTally>,
    mut network: ResMut<NetworkState>,
    mut live: ResMut<LiveNetwork>,
) {
    if *state.get() != GameState::Shift || *phase.get() != ShiftPhase::Working {
        return;
    }
    let slot = game.slot.unwrap_or(1);
    if plan.day != game.data.day || plan.tasks.is_empty() {
        begin_working_day(
            slot,
            &mut game.data,
            &mut clock,
            &mut plan,
            &mut incident,
            &mut router,
            &mut status,
            &mut tally,
            &mut network,
        );
        live.reset_for_plan(&plan, &game.data, &network);
        live.apply_incident(&incident);
    } else if live.day != game.data.day || live.company_id != game.data.company {
        live.reset_for_plan(&plan, &game.data, &network);
        live.apply_incident(&incident);
    } else if !incident.is_active() {
        activate_due_task(&mut plan, &mut incident, clock.elapsed);
    }
}

pub struct ShiftPlugin;

impl Plugin for ShiftPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShiftClock>()
            .init_resource::<ShiftTally>()
            .init_resource::<LastRecap>()
            .init_resource::<LiveNetwork>()
            .init_resource::<DailyPlan>()
            .init_resource::<ActiveIncident>()
            .init_resource::<RouterConfig>()
            .init_resource::<NetworkState>()
            .init_resource::<NetworkStatus>()
            .add_systems(Update, (ensure_working_started, tick_shift).chain());
    }
}
