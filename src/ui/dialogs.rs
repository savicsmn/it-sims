//! Dialog fase shift: briefing, jeda, rekap, plus handler aksi shift.

use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::i18n::{I18nText, Locale};
use crate::incidents::ActiveIncident;
use crate::network::model::RouterConfig;
use crate::player::interact::InteractionState;
use crate::save::ActiveGame;
use crate::save::storage::DataDir;
use crate::settings::{Settings, persist_settings};
use crate::shift::clock::ShiftClock;
use crate::shift::recap::LastRecap;
use crate::states::{ActiveOverlay, GameState, ShiftPhase};
use crate::tutorial::TutorialState;
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::hud::Toast;
use crate::ui::menus::ValueLabel;
use crate::ui::theme::{self, PhaseUi};

fn label_button(action: UiAction, kind: ValueLabel, width: f32) -> impl Bundle {
    (
        Button,
        bevy::picking::hover::Hovered::default(),
        theme::UiButton { action },
        Node {
            width: px(width),
            min_height: px(50),
            padding: UiRect::axes(px(12), px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(theme::BUTTON_BG),
        BorderColor::all(theme::BUTTON_BORDER),
        children![(
            Text::new(""),
            theme::font(18.0),
            TextColor(theme::TEXT),
            kind,
        )],
    )
}

fn phase_root(opaque: bool) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: percent(100),
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(10),
            padding: UiRect::all(px(16)),
            ..default()
        },
        BackgroundColor(if opaque {
            theme::BG
        } else {
            Color::srgba(0.02, 0.03, 0.04, 0.86)
        }),
        PhaseUi,
    )
}

fn spawn_briefing(mut commands: Commands, locale: Res<Locale>, active: Res<ActiveGame>) {
    let data = active.data.clone();
    let day_line = locale.t_params(
        "briefing.day",
        &[
            ("day", data.day.to_string()),
            ("company", locale.t(&format!("company.{}", data.company))),
        ],
    );
    let rank_line = locale.t_params(
        "briefing.rank",
        &[("rank", locale.t(&format!("rank.{}", data.rank)))],
    );
    commands.spawn(phase_root(true)).with_children(|root| {
        root.spawn((
            Text::new(""),
            I18nText::new("briefing.title"),
            theme::font(30.0),
            TextColor(theme::TEXT),
        ));
        root.spawn((
            Text::new(day_line),
            theme::font(17.0),
            TextColor(theme::ACCENT),
        ));
        root.spawn((
            Text::new(rank_line),
            theme::font(14.0),
            TextColor(theme::TEXT_DIM),
        ));
        root.spawn((
            Node {
                width: percent(82),
                max_width: px(680),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                padding: UiRect::all(px(14)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                margin: UiRect::vertical(px(6)),
                ..default()
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::BUTTON_BORDER),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new(""),
                I18nText::new("briefing.target_title"),
                theme::font(15.0),
                TextColor(theme::ACCENT_WARM),
            ));
            panel.spawn((
                Text::new(""),
                I18nText::new("briefing.target_body"),
                theme::font(15.0),
                TextColor(theme::TEXT),
            ));
            panel.spawn((
                Text::new(""),
                I18nText::new("briefing.incident_pending"),
                theme::font(13.0),
                TextColor(theme::TEXT_DIM),
            ));
        });
        root.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(10),
            ..default()
        })
        .with_children(|row| {
            row.spawn(theme::button_i18n(
                UiAction::ShiftStart,
                "briefing.start",
                220.0,
            ));
            row.spawn(theme::button_i18n(
                UiAction::GoMainMenu,
                "briefing.menu",
                180.0,
            ));
        });
    });
}

fn spawn_pause(mut commands: Commands) {
    commands.spawn(phase_root(false)).with_children(|root| {
        root.spawn((
            Text::new(""),
            I18nText::new("pause.title"),
            theme::font(32.0),
            TextColor(theme::TEXT),
        ));
        root.spawn(theme::button_i18n(UiAction::Resume, "pause.resume", 300.0));
        root.spawn(theme::button_i18n(UiAction::PauseSave, "pause.save", 300.0));
        root.spawn(label_button(
            UiAction::PauseLang,
            ValueLabel::Language,
            300.0,
        ));
        root.spawn(label_button(
            UiAction::PauseGraphics,
            ValueLabel::Graphics,
            300.0,
        ));
        root.spawn(theme::button_i18n(
            UiAction::PauseTutorial,
            "tutorial.title",
            300.0,
        ));
        root.spawn(theme::button_i18n(
            UiAction::PauseMenu,
            "pause.save_menu",
            300.0,
        ));
    });
}

fn spawn_recap(mut commands: Commands, locale: Res<Locale>, recap: Res<LastRecap>) {
    let rep = if recap.rep_delta > 0 {
        format!("+{}", recap.rep_delta)
    } else {
        recap.rep_delta.to_string()
    };
    let lines = [
        locale.t_params("recap.day", &[("day", recap.day.to_string())]),
        locale.t_params("recap.resolved", &[("count", recap.resolved.to_string())]),
        locale.t_params("recap.failed", &[("count", recap.failed.to_string())]),
        locale.t_params("recap.xp", &[("xp", recap.xp.to_string())]),
        locale.t_params(
            "recap.salary",
            &[("salary", crate::ui::hud::format_rupiah(recap.salary))],
        ),
        locale.t_params("recap.reputation", &[("delta", rep.clone())]),
    ];
    let mentor = locale.t(recap.mentor_key());
    commands.spawn(phase_root(true)).with_children(|root| {
        root.spawn((
            Text::new(""),
            I18nText::new("recap.title"),
            theme::font(30.0),
            TextColor(theme::TEXT),
        ));
        root.spawn((
            Node {
                width: percent(80),
                max_width: px(640),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::all(px(16)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::BUTTON_BORDER),
        ))
        .with_children(|panel| {
            for line in lines {
                panel.spawn((Text::new(line), theme::font(17.0), TextColor(theme::TEXT)));
            }
            panel.spawn(Node {
                height: px(4),
                ..default()
            });
            panel.spawn((
                Text::new(""),
                I18nText::new("recap.mentor_title"),
                theme::font(14.0),
                TextColor(theme::ACCENT_WARM),
            ));
            panel.spawn((
                Text::new(mentor),
                theme::font(14.0),
                TextColor(theme::TEXT_DIM),
            ));
        });
        root.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(10),
            ..default()
        })
        .with_children(|row| {
            row.spawn(theme::button_i18n(
                UiAction::NextDay,
                "recap.next_day",
                220.0,
            ));
            row.spawn(theme::button_i18n(UiAction::RecapMenu, "recap.menu", 180.0));
        });
    });
}

/// Sistem: proses aksi fase shift (briefing, jeda, rekap, overlay, interaksi).
#[allow(clippy::too_many_arguments)]
pub fn handle_phase_actions(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut next_phase: ResMut<NextState<ShiftPhase>>,
    mut overlay: ResMut<ActiveOverlay>,
    dir: Res<DataDir>,
    mut active: ResMut<ActiveGame>,
    mut incident: ResMut<ActiveIncident>,
    mut clock: ResMut<ShiftClock>,
    mut status: ResMut<crate::devices::led::NetworkStatus>,
    mut tutorial: ResMut<TutorialState>,
    mut toast: ResMut<Toast>,
    locale: Res<Locale>,
) {
    let actions = pending.take_where(|action| {
        matches!(
            action,
            UiAction::GoMainMenu
                | UiAction::ShiftStart
                | UiAction::ShiftPause
                | UiAction::Resume
                | UiAction::PauseSave
                | UiAction::PauseTutorial
                | UiAction::PauseMenu
                | UiAction::NextDay
                | UiAction::RecapMenu
                | UiAction::OpenMap
                | UiAction::CloseOverlay
        )
    });
    if actions.is_empty() || *state.get() != GameState::Shift {
        return;
    }
    let current_phase = *phase.get();
    for action in actions {
        match action {
            UiAction::GoMainMenu => {
                if active.is_ready() {
                    let _ = active.save(&dir);
                }
                *overlay = ActiveOverlay::None;
                incident.clear();
                clock.reset();
                *status = crate::devices::led::NetworkStatus::Healthy;
                next_phase.set(ShiftPhase::Briefing);
                next_state.set(GameState::MainMenu);
            }
            UiAction::ShiftStart => {
                if current_phase == ShiftPhase::Briefing {
                    next_phase.set(ShiftPhase::Working);
                }
            }
            UiAction::ShiftPause => {
                if current_phase == ShiftPhase::Working && *overlay == ActiveOverlay::None {
                    if let Err(err) = active.save(&dir) {
                        warn!("autosave saat jeda gagal: {err}");
                    }
                    next_phase.set(ShiftPhase::Paused);
                }
            }
            UiAction::Resume => {
                if current_phase == ShiftPhase::Paused {
                    next_phase.set(ShiftPhase::Working);
                }
            }
            UiAction::PauseSave => {
                if current_phase == ShiftPhase::Paused {
                    if let Err(err) = active.save(&dir) {
                        warn!("simpan manual gagal: {err}");
                        toast.show_text(err);
                    } else {
                        toast.show_text(locale.t("pause.saved"));
                    }
                }
            }
            UiAction::PauseTutorial => {
                if current_phase == ShiftPhase::Paused {
                    tutorial.page = 0;
                    tutorial.from_pause = true;
                    next_state.set(GameState::Tutorial);
                }
            }
            UiAction::PauseMenu => {
                if current_phase == ShiftPhase::Paused {
                    let _ = active.save(&dir);
                    *overlay = ActiveOverlay::None;
                    incident.clear();
                    clock.reset();
                    *status = crate::devices::led::NetworkStatus::Healthy;
                    next_phase.set(ShiftPhase::Briefing);
                    next_state.set(GameState::MainMenu);
                }
            }
            UiAction::NextDay => {
                if current_phase == ShiftPhase::Recap {
                    active.data.day = active.data.day.saturating_add(1);
                    active.data.resolved_today = false;
                    incident.clear();
                    if let Err(err) = active.save(&dir) {
                        warn!("gagal menyimpan hari baru: {err}");
                    }
                    next_phase.set(ShiftPhase::Briefing);
                }
            }
            UiAction::RecapMenu => {
                if current_phase == ShiftPhase::Recap {
                    let _ = active.save(&dir);
                    *overlay = ActiveOverlay::None;
                    incident.clear();
                    clock.reset();
                    *status = crate::devices::led::NetworkStatus::Healthy;
                    next_phase.set(ShiftPhase::Briefing);
                    next_state.set(GameState::MainMenu);
                }
            }
            UiAction::OpenMap => {
                if current_phase == ShiftPhase::Working && *overlay == ActiveOverlay::None {
                    *overlay = ActiveOverlay::Map;
                }
            }
            UiAction::CloseOverlay => match *overlay {
                ActiveOverlay::None => {}
                _ => *overlay = ActiveOverlay::None,
            },
            _ => {}
        }
    }
}

/// Sistem: aksi ganti bahasa/preset di layar jeda (langsung diterapkan).
pub fn handle_pause_settings_actions(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut settings: ResMut<Settings>,
    mut locale: ResMut<Locale>,
    dir: Res<DataDir>,
) {
    let actions = pending
        .take_where(|action| matches!(action, UiAction::PauseLang | UiAction::PauseGraphics));
    if actions.is_empty() || *state.get() != GameState::Shift || *phase.get() != ShiftPhase::Paused
    {
        return;
    }
    for action in actions {
        match action {
            UiAction::PauseLang => {
                let next = settings.lang.toggled();
                settings.lang = next;
                locale.set_lang(next);
                persist_settings(&settings, &dir);
            }
            UiAction::PauseGraphics => {
                settings.cycle_graphics();
                persist_settings(&settings, &dir);
            }
            _ => {}
        }
    }
}

/// Saat kembali ke menu utama: bersihkan sisa shift.
pub fn reset_when_menu(
    mut overlay: ResMut<ActiveOverlay>,
    mut incident: ResMut<ActiveIncident>,
    mut clock: ResMut<ShiftClock>,
    mut status: ResMut<crate::devices::led::NetworkStatus>,
) {
    *overlay = ActiveOverlay::None;
    incident.clear();
    clock.reset();
    *status = crate::devices::led::NetworkStatus::Healthy;
}

/// Sistem: tombol Interaksi (E / tombol HUD) membuka form router bila dekat.
pub fn handle_interact_action(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut overlay: ResMut<ActiveOverlay>,
    interaction: Res<InteractionState>,
    router: Res<RouterConfig>,
    mut form: ResMut<crate::config_ui::forms::RouterForm>,
) {
    let actions = pending.take_where(|action| matches!(action, UiAction::Interact));
    if actions.is_empty() {
        return;
    }
    if *state.get() != GameState::Shift
        || *phase.get() != ShiftPhase::Working
        || *overlay != ActiveOverlay::None
        || !interaction.router_in_range
    {
        return;
    }
    form.open(&router);
    *overlay = ActiveOverlay::RouterConfig;
}

pub struct DialogsPlugin;

impl Plugin for DialogsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(ShiftPhase::Briefing), spawn_briefing)
            .add_systems(OnEnter(ShiftPhase::Paused), spawn_pause)
            .add_systems(OnEnter(ShiftPhase::Recap), spawn_recap)
            .add_systems(
                OnExit(ShiftPhase::Briefing),
                theme::despawn_marked::<PhaseUi>,
            )
            .add_systems(OnExit(ShiftPhase::Paused), theme::despawn_marked::<PhaseUi>)
            .add_systems(OnExit(ShiftPhase::Recap), theme::despawn_marked::<PhaseUi>)
            .add_systems(OnEnter(GameState::MainMenu), reset_when_menu)
            .add_systems(
                Update,
                (
                    handle_phase_actions,
                    handle_pause_settings_actions,
                    handle_interact_action,
                ),
            );
    }
}
