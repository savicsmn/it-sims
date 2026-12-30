//! UI config perangkat, terminal, peta jaringan, dashboard.

pub mod dashboard;
pub mod forms;
pub mod map;
pub mod terminal;

use bevy::prelude::*;

use crate::devices::led::NetworkStatus;
use crate::i18n::Locale;
use crate::incidents::ActiveIncident;
use crate::network::model::RouterConfig;
use crate::states::ActiveOverlay;
use crate::ui::theme::{self, ModalUi};
use dashboard::spawn_dashboard_ui;
use forms::{RouterForm, handle_form_actions, refresh_form_ui, spawn_form_ui};

/// Sistem: saat overlay berpindah, bersihkan modal lama dan bangun yang baru.
#[allow(clippy::too_many_arguments)]
pub fn sync_overlay_ui(
    mut commands: Commands,
    overlay: Res<ActiveOverlay>,
    mut previous: Local<ActiveOverlay>,
    modals: Query<Entity, With<ModalUi>>,
    locale: Res<Locale>,
    router: Res<RouterConfig>,
    incident: Res<ActiveIncident>,
    status: Res<NetworkStatus>,
) {
    if *overlay == *previous {
        return;
    }
    *previous = *overlay;
    for entity in &modals {
        commands.entity(entity).despawn();
    }
    match *overlay {
        ActiveOverlay::None => {}
        ActiveOverlay::Map => {
            spawn_dashboard_ui(&mut commands, &locale, &router, &incident, &status);
        }
        ActiveOverlay::RouterConfig => {
            spawn_form_ui(&mut commands);
        }
    }
}

pub struct ConfigUiPlugin;

impl Plugin for ConfigUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RouterForm>().add_systems(
            Update,
            (handle_form_actions, sync_overlay_ui, refresh_form_ui),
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
