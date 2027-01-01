//! Tutorial final langkah demi langkah (7 halaman di atas ruangan hidup).

use bevy::prelude::*;

use crate::i18n::{I18nText, Locale};
use crate::save::ActiveGame;
use crate::save::storage::DataDir;
use crate::states::{GameState, ShiftPhase};
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::theme;

/// Jumlah halaman tutorial.
pub const TUTORIAL_PAGES: usize = 7;

/// State tutorial aktif.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct TutorialState {
    pub page: usize,
    pub from_pause: bool,
}

impl TutorialState {
    pub fn title_key(&self) -> &'static str {
        match self.page {
            0 => "tutorial.step1.title",
            1 => "tutorial.step2.title",
            2 => "tutorial.step3.title",
            3 => "tutorial.step4.title",
            4 => "tutorial.step5.title",
            5 => "tutorial.step6.title",
            _ => "tutorial.step7.title",
        }
    }

    pub fn is_last(&self) -> bool {
        self.page + 1 >= TUTORIAL_PAGES
    }

    /// Maju satu halaman; `true` bila tutorial selesai di langkah ini.
    pub fn advance(&mut self) -> bool {
        if self.is_last() {
            true
        } else {
            self.page += 1;
            false
        }
    }

    pub fn body_key(&self) -> &'static str {
        match self.page {
            0 => "tutorial.step1.body",
            1 => "tutorial.step2.body",
            2 => "tutorial.step3.body",
            3 => "tutorial.step4.body",
            4 => "tutorial.step5.body",
            5 => "tutorial.step6.body",
            _ => "tutorial.step7.body",
        }
    }
}

#[derive(Component)]
pub struct TutorialUi;
#[derive(Component)]
pub struct TutorialStepText;
#[derive(Component)]
pub struct TutorialTitleText;
#[derive(Component)]
pub struct TutorialBodyText;
#[derive(Component)]
pub struct TutorialNextText;
/// Titik indikator langkah tutorial (indeks halaman).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TutorialDot(pub usize);

fn spawn_tutorial_ui(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(14)),
                ..default()
            },
            BackgroundColor(theme::OVERLAY),
            // Di atas dialog fase (z30), di bawah monitor/edukasi.
            GlobalZIndex(35),
            TutorialUi,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: percent(88),
                    max_width: px(760),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
                    padding: UiRect::all(px(18)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::BUTTON_BORDER),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new(""),
                    I18nText::new("tutorial.title"),
                    theme::font(14.0),
                    TextColor(theme::ACCENT),
                ));
                panel.spawn((
                    Text::new(""),
                    TutorialStepText,
                    theme::font(13.0),
                    TextColor(theme::TEXT_DIM),
                ));
                panel.spawn((
                    Text::new(""),
                    TutorialTitleText,
                    theme::font(26.0),
                    TextColor(theme::TEXT),
                ));
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(theme::SPACE_SM),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|dots| {
                        for index in 0..TUTORIAL_PAGES {
                            dots.spawn((
                                Node {
                                    width: px(22),
                                    height: px(6),
                                    border_radius: BorderRadius::all(px(2)),
                                    ..default()
                                },
                                BackgroundColor(theme::BUTTON_BORDER),
                                TutorialDot(index),
                            ));
                        }
                    });
                panel.spawn((
                    Text::new(""),
                    TutorialBodyText,
                    theme::font(17.0),
                    TextColor(theme::TEXT),
                ));
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(10),
                        margin: UiRect::top(px(8)),
                        ..default()
                    })
                    .with_children(|row| {
                        // Tombol Lanjut dengan label dinamis.
                        row.spawn((
                            bevy::ui_widgets::Button,
                            bevy::picking::hover::Hovered::default(),
                            theme::UiButton {
                                action: UiAction::TutorialNext,
                            },
                            Node {
                                width: px(190),
                                min_height: px(50),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(theme::RADIUS)),
                                ..default()
                            },
                            BackgroundColor(theme::BUTTON_BG),
                            BorderColor::all(theme::BUTTON_BORDER),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(""),
                                TutorialNextText,
                                theme::font(19.0),
                                TextColor(theme::TEXT),
                            ));
                        });
                        row.spawn(theme::button_i18n(
                            UiAction::TutorialSkip,
                            "tutorial.skip",
                            150.0,
                        ));
                    });
            });
        });
}

#[allow(clippy::type_complexity)]
fn refresh_tutorial_ui(
    locale: Res<Locale>,
    tutorial: Res<TutorialState>,
    mut dots: Query<(&TutorialDot, &mut BackgroundColor)>,
    mut texts: Query<(
        &mut Text,
        Option<&TutorialStepText>,
        Option<&TutorialTitleText>,
        Option<&TutorialBodyText>,
        Option<&TutorialNextText>,
    )>,
) {
    if !tutorial.is_changed() && !locale.is_changed() {
        return;
    }
    for (dot, mut bg) in &mut dots {
        let target = if dot.0 <= tutorial.page {
            theme::ACCENT
        } else {
            theme::BUTTON_BORDER
        };
        if bg.0 != target {
            bg.0 = target;
        }
    }
    for (mut text, step, title, body, next) in &mut texts {
        let target = if step.is_some() {
            locale.t_params(
                "tutorial.step",
                &[
                    ("current", (tutorial.page + 1).to_string()),
                    ("total", TUTORIAL_PAGES.to_string()),
                ],
            )
        } else if title.is_some() {
            locale.t(tutorial.title_key())
        } else if body.is_some() {
            locale.t(tutorial.body_key())
        } else if next.is_some() {
            if tutorial.is_last() {
                locale.t("tutorial.finish")
            } else {
                locale.t("tutorial.next")
            }
        } else {
            continue;
        };
        if text.as_str() != target {
            **text = target;
        }
    }
}

/// Selesaikan tutorial: simpan, lalu masuk shift atau kembali ke jeda.
fn finish_tutorial(
    tutorial: &mut TutorialState,
    active: &mut ActiveGame,
    dir: &DataDir,
    next_state: &mut NextState<GameState>,
    next_phase: &mut NextState<ShiftPhase>,
) {
    active.data.tutorial_done = true;
    if let Err(err) = active.save(dir) {
        warn!("gagal menyimpan setelah tutorial: {err}");
    }
    tutorial.page = 0;
    if tutorial.from_pause {
        tutorial.from_pause = false;
        next_phase.set(ShiftPhase::Paused);
        next_state.set(GameState::Shift);
    } else {
        next_phase.set(ShiftPhase::Briefing);
        next_state.set(GameState::Shift);
    }
}

fn handle_tutorial_actions(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    mut tutorial: ResMut<TutorialState>,
    mut active: ResMut<ActiveGame>,
    dir: Res<DataDir>,
    mut next_state: ResMut<NextState<GameState>>,
    mut next_phase: ResMut<NextState<ShiftPhase>>,
) {
    let actions = pending
        .take_where(|action| matches!(action, UiAction::TutorialNext | UiAction::TutorialSkip));
    if actions.is_empty() || *state.get() != GameState::Tutorial {
        return;
    }
    for action in actions {
        if action == UiAction::TutorialNext && !tutorial.advance() {
            // Halaman berikutnya tampil; belum selesai.
        } else {
            finish_tutorial(
                &mut tutorial,
                &mut active,
                &dir,
                &mut next_state,
                &mut next_phase,
            );
        }
    }
}

pub struct TutorialPlugin;

impl Plugin for TutorialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TutorialState>()
            .add_systems(OnEnter(GameState::Tutorial), spawn_tutorial_ui)
            .add_systems(
                OnExit(GameState::Tutorial),
                theme::despawn_marked::<TutorialUi>,
            )
            .add_systems(Update, (handle_tutorial_actions, refresh_tutorial_ui));
    }
}
