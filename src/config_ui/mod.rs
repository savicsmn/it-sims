//! UI config perangkat, terminal, peta jaringan, dashboard.

pub mod dashboard;
pub mod forms;
pub mod map;
pub mod terminal;

use bevy::prelude::*;

use crate::devices::led::NetworkStatus;
use crate::i18n::Locale;
use crate::incidents::ActiveIncident;
use crate::live_network::LiveNetwork;
use crate::network::model::{NetworkState, RouterConfig};
use crate::states::{ActiveOverlay, GameState, ShiftPhase};
use crate::ui::theme::{self, ModalUi};
use dashboard::{refresh_live_dashboard, spawn_dashboard_ui};
use forms::{RouterForm, handle_form_actions, refresh_form_ui, spawn_form_ui};
use terminal::{TerminalState, handle_terminal_actions, refresh_terminal_ui, spawn_terminal_ui};

/// Sistem: saat overlay berpindah, bersihkan modal lama dan bangun yang baru.
#[allow(clippy::too_many_arguments)]
pub fn sync_overlay_ui(
    mut commands: Commands,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut overlay: ResMut<ActiveOverlay>,
    mut previous: Local<ActiveOverlay>,
    modals: Query<Entity, With<ModalUi>>,
    locale: Res<Locale>,
    router: Res<RouterConfig>,
    incident: Res<ActiveIncident>,
    status: Res<NetworkStatus>,
    network: Res<NetworkState>,
    live: Res<LiveNetwork>,
    term: Res<TerminalState>,
) {
    // Modal config/dashboard/terminal hanya hidup saat shift
    // berjalan; overlay basi dari fase/state lain tidak boleh
    // menutupi dialog jeda/rekap/menu.
    if *state.get() != GameState::Shift || *phase.get() != ShiftPhase::Working {
        if matches!(
            *overlay,
            ActiveOverlay::Map | ActiveOverlay::RouterConfig | ActiveOverlay::Terminal
        ) {
            *overlay = ActiveOverlay::None;
        }
        if *previous != ActiveOverlay::None {
            for entity in &modals {
                commands.entity(entity).despawn();
            }
            *previous = ActiveOverlay::None;
        }
        return;
    }
    if *overlay == *previous {
        return;
    }
    *previous = *overlay;
    for entity in &modals {
        commands.entity(entity).despawn();
    }
    match *overlay {
        ActiveOverlay::None
        | ActiveOverlay::DeviceManager
        | ActiveOverlay::Monitor
        | ActiveOverlay::Store
        | ActiveOverlay::Arrange => {}
        ActiveOverlay::Map => {
            spawn_dashboard_ui(
                &mut commands,
                &locale,
                &router,
                &incident,
                &status,
                &network,
                &live,
            );
        }
        ActiveOverlay::RouterConfig => {
            spawn_form_ui(&mut commands);
        }
        ActiveOverlay::Terminal => {
            spawn_terminal_ui(&mut commands, &locale, &term);
        }
    }
}

pub struct ConfigUiPlugin;

impl Plugin for ConfigUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RouterForm>()
            .init_resource::<TerminalState>()
            .init_resource::<LiveNetwork>()
            .add_systems(
                Update,
                (
                    handle_form_actions,
                    handle_terminal_actions,
                    sync_overlay_ui,
                    refresh_form_ui,
                    refresh_terminal_ui,
                    refresh_live_dashboard,
                ),
            );
    }
}

/// Helper tes: bangun form dari config dan kembalikan nilai field.
pub fn open_form_with(router: &RouterConfig, form: &mut RouterForm) {
    form.open(router);
}

pub fn _keep_theme_used() {
    let _ = theme::TEXT;
}
