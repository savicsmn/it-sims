//! Dialog fase shift: briefing, jeda, rekap, plus handler aksi shift.

use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::career::salary::{self, BuyToolResult};
use crate::i18n::{I18nText, Locale};
use crate::incidents::{ActiveIncident, DailyPlan, TaskAction};
use crate::network::model::RouterConfig;
use crate::player::interact::InteractionState;
use crate::save::ActiveGame;
use crate::save::storage::DataDir;
use crate::settings::{Settings, persist_settings};
use crate::shift::clock::ShiftClock;
use crate::shift::recap::LastRecap;
use crate::shift::{ShiftTally, prepare_plan, try_resolve_with_action};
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
            border_radius: BorderRadius::all(px(theme::RADIUS)),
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
        BackgroundColor(if opaque { theme::BG } else { theme::OVERLAY }),
        PhaseUi,
    )
}

fn spawn_briefing(mut commands: Commands, locale: Res<Locale>, active: Res<ActiveGame>) {
    let data = active.data.clone();
    let plan = prepare_plan(active.slot.unwrap_or(1), &data);
    let plan_line = locale.t_params(
        "briefing.plan",
        &[
            (
                "shift",
                locale.t(if plan.night {
                    "briefing.shift_night"
                } else {
                    "briefing.shift_day"
                }),
            ),
            ("count", plan.total().to_string()),
            ("weather", locale.t(plan.weather_key)),
            ("event", locale.t(plan.event_key)),
        ],
    );
    let plan_line = if let Some(competitor) = &plan.competitor_id {
        format!(
            "{} - {}",
            plan_line,
            locale.t_params(
                "briefing.competitor",
                &[("company", locale.t(&format!("company.{competitor}")))],
            )
        )
    } else {
        plan_line
    };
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
        theme::spawn_grid_backdrop(root);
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
                border_radius: BorderRadius::all(px(theme::RADIUS)),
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
                I18nText::new(if data.path == crate::save::model::CareerPath::OfficeIt {
                    "briefing.target_body_office"
                } else {
                    "briefing.target_body"
                }),
                theme::font(15.0),
                TextColor(theme::TEXT),
            ));
            panel.spawn((
                Text::new(plan_line),
                theme::font(14.0),
                TextColor(theme::ACCENT),
            ));
            panel.spawn((
                Text::new(""),
                I18nText::new(if data.path == crate::save::model::CareerPath::OfficeIt {
                    "briefing.incident_pending_office"
                } else {
                    "briefing.incident_pending"
                }),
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
        root.spawn(theme::button_primary(
            UiAction::Resume,
            "pause.resume",
            300.0,
        ));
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
        // Masuk edukasi M4 dari jeda: fase tetap Paused (timer berhenti).
        root.spawn(theme::button_i18n(UiAction::EduOpen, "pause.learn", 300.0));
        root.spawn(theme::button_i18n(
            UiAction::CompanyOpen,
            "company.title",
            300.0,
        ));
        root.spawn(theme::button_i18n(
            UiAction::PauseMenu,
            "pause.save_menu",
            300.0,
        ));
    });
}

fn spawn_recap(
    mut commands: Commands,
    locale: Res<Locale>,
    recap: Res<LastRecap>,
    active: Res<ActiveGame>,
) {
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
            if recap.night {
                "recap.night_salary"
            } else {
                "recap.salary"
            },
            &[("salary", crate::ui::hud::format_rupiah(recap.salary))],
        ),
        locale.t_params(
            "recap.tasks",
            &[
                ("resolved", recap.resolved.to_string()),
                ("total", recap.total_tasks.to_string()),
            ],
        ),
        locale.t_params("recap.reputation", &[("delta", rep.clone())]),
    ];
    let lines = if recap.budget_granted > 0 {
        let mut lines = lines.to_vec();
        lines.push(locale.t_params(
            "recap.budget",
            &[(
                "budget",
                crate::ui::hud::format_rupiah(recap.budget_granted),
            )],
        ));
        lines
    } else {
        lines.to_vec()
    };
    let mentor = locale.t(recap.mentor_key());
    commands.spawn(phase_root(true)).with_children(|root| {
        theme::spawn_grid_backdrop(root);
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
                border_radius: BorderRadius::all(px(theme::RADIUS)),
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
            if recap.promotion_ready {
                panel.spawn((
                    Text::new(""),
                    I18nText::new("recap.promotion_ready"),
                    theme::font(14.0),
                    TextColor(theme::OK),
                ));
            }
        });
        // Upgrade alat pribadi dari gaji (M3). Tombol kecil dua kolom agar
        // tetap muat landscape HP; alat yang sudah punya ditandai.
        root.spawn((
            Text::new(locale.t_params(
                "recap.shop_title",
                &[("money", crate::ui::hud::format_rupiah(active.data.money))],
            )),
            theme::font(15.0),
            TextColor(theme::ACCENT_WARM),
        ));
        root.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(8),
            row_gap: px(8),
            max_width: px(760),
            ..default()
        })
        .with_children(|row| {
            for (index, tool) in salary::TOOL_UPGRADES.iter().enumerate() {
                let owned = active.data.owned_tools.iter().any(|id| id == tool.id);
                let label = if owned {
                    format!(
                        "{} ({})",
                        locale.t(&format!("tool.{}", tool.id)),
                        locale.t("tool.owned")
                    )
                } else {
                    locale.t(&format!("tool.{}", tool.id))
                };
                row.spawn((
                    Button,
                    bevy::picking::hover::Hovered::default(),
                    theme::UiButton {
                        action: UiAction::BuyTool(index),
                    },
                    Node {
                        width: px(360),
                        min_height: px(48),
                        padding: UiRect::axes(px(10), px(6)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(theme::BUTTON_BG),
                    BorderColor::all(theme::BUTTON_BORDER),
                    children![(Text::new(label), theme::font(14.0), TextColor(theme::TEXT))],
                ));
            }
        });
        // Store kategori Rack/Perangkat: rack terbeli bertahap.
        root.spawn((
            Text::new(locale.t("store.title")),
            theme::font(15.0),
            TextColor(theme::ACCENT_WARM),
        ));
        root.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(8),
            row_gap: px(8),
            max_width: px(760),
            ..default()
        })
        .with_children(|row| {
            for (index, product) in crate::career::racks::RACK_PRODUCTS.iter().enumerate() {
                let owned = active.data.owned_racks.iter().any(|r| r == product.id);
                let label = if owned {
                    format!("{} ({})", product.label, locale.t("store.owned"))
                } else {
                    format!(
                        "{} Rp{}",
                        product.label,
                        crate::ui::hud::format_rupiah(product.price)
                    )
                };
                row.spawn((
                    Button,
                    bevy::picking::hover::Hovered::default(),
                    theme::UiButton {
                        action: UiAction::BuyRack(index),
                    },
                    Node {
                        width: px(360),
                        min_height: px(48),
                        padding: UiRect::axes(px(10), px(6)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(theme::BUTTON_BG),
                    BorderColor::all(theme::BUTTON_BORDER),
                    children![(Text::new(label), theme::font(14.0), TextColor(theme::TEXT))],
                ));
            }
        });
        // Edukasi M4 dari rekap: belajar/sandbox selalu, ujian promosi
        // hanya bila eligible; bila tidak, tampilkan syaratnya.
        root.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(10),
            ..default()
        })
        .with_children(|row| {
            row.spawn(theme::button_i18n(UiAction::EduOpen, "recap.learn", 220.0));
            match crate::education::exam::exam_eligible(&active.data) {
                Ok(()) => {
                    row.spawn(theme::button_i18n(
                        UiAction::EduExamStart,
                        "recap.exam",
                        220.0,
                    ));
                }
                Err(err) => {
                    let reason = match err {
                        crate::education::exam::ExamError::NotEnoughXp => {
                            locale.t("edu.exam_locked_xp")
                        }
                        crate::education::exam::ExamError::Cooldown => locale.t_params(
                            "edu.exam_locked_cooldown",
                            &[("xp", active.data.exam_cooldown_until_xp.to_string())],
                        ),
                        crate::education::exam::ExamError::TopRank => {
                            locale.t("edu.exam_locked_top")
                        }
                    };
                    row.spawn((
                        Text::new(locale.t_params("recap.exam_locked", &[("reason", reason)])),
                        theme::font(13.0),
                        TextColor(theme::TEXT_DIM),
                    ));
                }
            }
        });
        root.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(10),
            ..default()
        })
        .with_children(|row| {
            row.spawn(theme::button_primary(
                UiAction::NextDay,
                "recap.next_day",
                220.0,
            ));
            row.spawn(theme::button_i18n(
                UiAction::CompanyOpen,
                "company.title",
                220.0,
            ));
            row.spawn(theme::button_i18n(UiAction::RecapMenu, "recap.menu", 180.0));
        });
    });
}

fn spawn_fired(mut commands: Commands) {
    commands.spawn(phase_root(true)).with_children(|root| {
        theme::spawn_grid_backdrop(root);
        root.spawn((
            Text::new(""),
            I18nText::new("fired.title"),
            theme::font(32.0),
            TextColor(theme::DANGER),
        ));
        root.spawn((
            Text::new(""),
            I18nText::new("fired.body"),
            theme::font(16.0),
            TextColor(theme::TEXT),
        ));
        root.spawn(theme::button_i18n(
            UiAction::FiredRetry,
            "fired.retry",
            340.0,
        ));
        root.spawn(theme::button_i18n(
            UiAction::CompanyOpen,
            "company.fired_apply",
            340.0,
        ));
        root.spawn(theme::button_i18n(UiAction::FiredMenu, "fired.menu", 340.0));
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
    mut plan: ResMut<DailyPlan>,
    mut tally: ResMut<ShiftTally>,
) {
    let in_shift = *state.get() == GameState::Shift;
    let actions = pending.take_where(|action| {
        (in_shift && matches!(action, UiAction::GoMainMenu))
            || matches!(action, |UiAction::ShiftStart| UiAction::ShiftPause
                | UiAction::Resume
                | UiAction::PauseSave
                | UiAction::PauseTutorial
                | UiAction::PauseMenu
                | UiAction::NextDay
                | UiAction::RecapMenu
                | UiAction::OpenMap
                | UiAction::CloseOverlay
                | UiAction::BuyTool(_)
                | UiAction::FiredRetry
                | UiAction::FiredMenu)
    });
    if actions.is_empty() {
        return;
    }
    // Layar dipecat berada di luar state Shift.
    if *state.get() == GameState::Fired {
        for action in actions {
            match action {
                UiAction::FiredRetry => {
                    active.data.reputation = crate::career::reputation::REHIRE_REPUTATION;
                    active.data.day = active.data.day.saturating_add(1);
                    active.data.resolved_today = false;
                    incident.clear();
                    clock.reset();
                    *overlay = ActiveOverlay::None;
                    if let Err(err) = active.save(&dir) {
                        warn!("simpan setelah melamar lagi gagal: {err}");
                    }
                    next_phase.set(ShiftPhase::Briefing);
                    next_state.set(GameState::Shift);
                }
                UiAction::FiredMenu => {
                    incident.clear();
                    clock.reset();
                    *overlay = ActiveOverlay::None;
                    next_phase.set(ShiftPhase::Briefing);
                    next_state.set(GameState::MainMenu);
                }
                _ => {}
            }
        }
        return;
    }
    if *state.get() != GameState::Shift {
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
                if current_phase == ShiftPhase::Working
                    && matches!(*overlay, ActiveOverlay::None | ActiveOverlay::Monitor)
                {
                    *overlay = ActiveOverlay::Map;
                    // Membuka dashboard menyelesaikan task rutin dashboard.
                    let gained = try_resolve_with_action(
                        TaskAction::Dashboard,
                        &mut active,
                        &mut incident,
                        &mut status,
                        &mut tally,
                        &mut plan,
                        &dir,
                    );
                    if gained > 0 {
                        toast.show_text(
                            locale.t_params("task.resolved_toast", &[("xp", gained.to_string())]),
                        );
                    }
                }
            }
            UiAction::BuyTool(index) => {
                if current_phase == ShiftPhase::Recap
                    && let Some(tool) = salary::TOOL_UPGRADES.get(index)
                {
                    let crate::save::model::SaveData {
                        money, owned_tools, ..
                    } = &mut active.data;
                    match salary::buy_tool(money, owned_tools, tool.id) {
                        BuyToolResult::Bought => {
                            toast.show_text(locale.t("tool.bought"));
                            if let Err(err) = active.save(&dir) {
                                warn!("simpan setelah beli alat gagal: {err}");
                            }
                        }
                        BuyToolResult::NotEnoughMoney => {
                            toast.show_text(locale.t("tool.not_enough"));
                        }
                        _ => {}
                    }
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
#[allow(clippy::too_many_arguments)]
pub fn handle_interact_action(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut overlay: ResMut<ActiveOverlay>,
    interaction: Res<InteractionState>,
    router: Res<RouterConfig>,
    mut form: ResMut<crate::config_ui::forms::RouterForm>,
    mut active: ResMut<ActiveGame>,
    mut incident: ResMut<ActiveIncident>,
    mut status: ResMut<crate::devices::led::NetworkStatus>,
    mut tally: ResMut<ShiftTally>,
    mut plan: ResMut<DailyPlan>,
    dir: Res<DataDir>,
    mut toast: ResMut<Toast>,
    locale: Res<Locale>,
) {
    let actions = pending.take_where(|action| matches!(action, UiAction::Interact));
    if actions.is_empty() {
        return;
    }
    let Some(target) = interaction.target else {
        return;
    };
    if *state.get() != GameState::Shift
        || *phase.get() != ShiftPhase::Working
        || *overlay != ActiveOverlay::None
    {
        return;
    }
    // Task fisik selesai lewat interaksi perangkat yang relevan.
    let gained = try_resolve_with_action(
        TaskAction::Interact,
        &mut active,
        &mut incident,
        &mut status,
        &mut tally,
        &mut plan,
        &dir,
    );
    if gained > 0 {
        toast.show_text(locale.t_params("task.resolved_toast", &[("xp", gained.to_string())]));
        return;
    }
    if target == crate::player::interact::DeviceTarget::Monitor {
        // Aplikasi perangkat hanya dari monitor meja NOC/IT.
        *overlay = ActiveOverlay::Monitor;
        return;
    }
    match target.minigame() {
        // Router fisik: periksa perangkat (form config ringkas).
        // MakroBox dkk. dibuka dari monitor, bukan dari rack/router.
        // Perangkat lain: mini-game tangan yang relevan.
        None => {
            form.open(&router);
            *overlay = ActiveOverlay::RouterConfig;
        }
        Some(kind) => {
            pending.push(UiAction::EduOpen);
            pending.push(UiAction::MinigameOpen(kind));
        }
    }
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
            .add_systems(OnEnter(GameState::Fired), spawn_fired)
            .add_systems(OnExit(GameState::Fired), theme::despawn_marked::<PhaseUi>)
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
