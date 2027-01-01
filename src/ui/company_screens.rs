//! Layar perusahaan M5: resign, lowongan 3 perusahaan, wawancara 3
//! skenario, tawaran gaji, dan anggaran upgrade Kepala NOC.
//!
//! Mengikuti skill game-ui-ux seperti layar edukasi M4: layar dimodelkan
//! sebagai stack (`CompanyScreen.stack`, push overlay, pop kembali, hanya
//! layar teratas dirender/menerima aksi), layout container flex
//! ber-anchor dengan panel `max_width` (bukan koordinat tetap), inset aman
//! 18px semua sisi, tombol sentuh min_height 52, label dari tabel i18n
//! (container menyesuaikan panjang teks id/en), dan render event-driven:
//! overlay hanya dibangun ulang saat signature state tampil berubah,
//! bukan tiap frame. Membuka layar ini dari jeda/rekap/dipecat tidak
//! mengubah fase shift; menerima tawaran berlaku mulai shift berikutnya
//! (dari layar dipecat: langsung briefing hari berikutnya).

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::career::company::{
    BUDGET_UPGRADES, BudgetError, CompanyDef, InterviewSession, JobOffer, TransferError,
    accept_offer, budget_upgrade_level, budget_upgrade_price, companies_for_path, company_of,
    compute_offer, reject_offer, spend_budget, start_interview, transfer_eligible,
};
use crate::i18n::Locale;
use crate::incidents::TaskAction;
use crate::save::ActiveGame;
use crate::save::storage::DataDir;
use crate::states::{ActiveOverlay, GameState, ShiftPhase};
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::hud::format_rupiah;
use crate::ui::theme::{self, UiButton};

/// Inset aman (safe area) semua sisi overlay perusahaan.
const SAFE_INSET: f32 = 18.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CompanyPage {
    Overview,
    Vacancies,
    Interview,
    Offer,
    Budget,
}

/// Akar overlay perusahaan (dibangun ulang hanya saat signature berubah).
#[derive(Component)]
pub struct CompanyUi;

/// State layar perusahaan: stack halaman + sesi wawancara/tawaran.
#[derive(Resource, Default)]
pub struct CompanyScreen {
    stack: Vec<CompanyPage>,
    message: String,
    interview: Option<InterviewSession>,
    offer: Option<JobOffer>,
}

impl CompanyScreen {
    fn top(&self) -> Option<CompanyPage> {
        self.stack.last().copied()
    }
}

fn save(active: &mut ActiveGame, dir: &DataDir) {
    if let Err(err) = active.save(dir) {
        warn!("simpan setelah layar perusahaan gagal: {err}");
    }
}

/// Sistem: proses semua aksi Company*/BudgetBuy.
#[allow(clippy::too_many_arguments)]
pub fn handle_company_actions(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut next_phase: ResMut<NextState<ShiftPhase>>,
    mut overlay: ResMut<ActiveOverlay>,
    mut screen: ResMut<CompanyScreen>,
    mut active: ResMut<ActiveGame>,
    dir: Res<DataDir>,
    locale: Res<Locale>,
) {
    let actions = pending.take_where(|action| {
        matches!(
            action,
            UiAction::CompanyOpen
                | UiAction::CompanyClose
                | UiAction::CompanyBack
                | UiAction::CompanyResign
                | UiAction::CompanyApply(_)
                | UiAction::CompanyAnswer(_)
                | UiAction::CompanyAccept
                | UiAction::CompanyReject
                | UiAction::CompanyBudget
                | UiAction::BudgetBuy(_)
        )
    });
    if actions.is_empty() {
        return;
    }
    // Layar perusahaan hanya dari dalam shift (jeda/rekap) atau dipecat.
    if !matches!(*state.get(), GameState::Shift | GameState::Fired) {
        return;
    }
    for action in actions {
        match action {
            UiAction::CompanyOpen => {
                // Perusahaan dibuka dari jeda/rekap/dipecat, bukan
                // menutupi briefing/gameplay.
                if *state.get() == GameState::Shift
                    && !matches!(*phase.get(), ShiftPhase::Paused | ShiftPhase::Recap)
                {
                    continue;
                }
                if screen.stack.is_empty() {
                    screen.stack.push(CompanyPage::Overview);
                    screen.message.clear();
                }
            }
            UiAction::CompanyClose => {
                screen.stack.clear();
                screen.interview = None;
                screen.offer = None;
                screen.message.clear();
            }
            UiAction::CompanyBack => {
                screen.stack.pop();
                if screen.top() != Some(CompanyPage::Interview) {
                    screen.interview = None;
                }
                if screen.top() != Some(CompanyPage::Offer) {
                    screen.offer = None;
                }
            }
            UiAction::CompanyResign => match transfer_eligible(&active.data) {
                Ok(()) => screen.stack.push(CompanyPage::Vacancies),
                Err(_) => screen.message = locale.t("company.locked_rank"),
            },
            UiAction::CompanyApply(index) => {
                if let Some(target) = companies_for_path(active.data.path).get(index) {
                    match start_interview(&active.data, target.id) {
                        Ok(session) => {
                            screen.interview = Some(session);
                            screen.offer = None;
                            screen.stack.push(CompanyPage::Interview);
                            screen.message.clear();
                        }
                        Err(TransferError::LockedRank) => {
                            screen.message = locale.t("company.locked_rank");
                        }
                        Err(TransferError::SameCompany) => {
                            screen.message = locale.t("company.same_company");
                        }
                        Err(TransferError::UnknownCompany) => {
                            screen.message = locale.t("company.unknown_company");
                        }
                        Err(TransferError::WrongPath) => {
                            screen.message = locale.t("company.wrong_path");
                        }
                    }
                }
            }
            UiAction::CompanyAnswer(choice) => {
                if let Some(session) = &mut screen.interview {
                    session.answer(choice);
                    if session.is_done() {
                        let offer = compute_offer(&active.data, session);
                        screen.offer = Some(offer);
                        screen.stack.push(CompanyPage::Offer);
                    }
                }
            }
            UiAction::CompanyAccept => {
                if let Some(offer) = screen.offer.clone() {
                    let was_fired = *state.get() == GameState::Fired;
                    match accept_offer(&mut active.data, &offer) {
                        Ok(outcome) => {
                            screen.message = locale.t_params(
                                "company.accepted",
                                &[
                                    (
                                        "company",
                                        locale.t(&format!("company.{}", outcome.to_company)),
                                    ),
                                    (
                                        "competitor",
                                        locale
                                            .t(&format!("company.{}", outcome.competitor_company)),
                                    ),
                                ],
                            );
                            screen.interview = None;
                            screen.offer = None;
                            screen.stack = vec![CompanyPage::Overview];
                            if was_fired {
                                // Dipecat lalu diterima perusahaan baru:
                                // mulai briefing hari berikutnya di sana.
                                active.data.day = active.data.day.saturating_add(1);
                                active.data.resolved_today = false;
                                save(&mut active, &dir);
                                screen.stack.clear();
                                *overlay = ActiveOverlay::None;
                                next_phase.set(ShiftPhase::Briefing);
                                next_state.set(GameState::Shift);
                            } else {
                                save(&mut active, &dir);
                            }
                        }
                        Err(_) => screen.message = locale.t("company.locked_rank"),
                    }
                }
            }
            UiAction::CompanyReject => {
                if let Some(offer) = screen.offer.clone() {
                    reject_offer(&active.data, &offer);
                }
                screen.offer = None;
                screen.interview = None;
                screen.message = locale.t("company.rejected");
                screen.stack = vec![CompanyPage::Overview];
            }
            UiAction::CompanyBudget => screen.stack.push(CompanyPage::Budget),
            UiAction::BudgetBuy(index) => {
                if let Some(upgrade) = BUDGET_UPGRADES.get(index) {
                    match spend_budget(&mut active.data, upgrade.id) {
                        Ok(_) => {
                            screen.message = locale.t_params(
                                "company.budget_bought",
                                &[("name", locale.t(&format!("company.budget.{}", upgrade.id)))],
                            );
                            save(&mut active, &dir);
                        }
                        Err(BudgetError::NotKepala) => {
                            screen.message = locale.t("company.budget_locked");
                        }
                        Err(BudgetError::NotEnoughBudget) => {
                            screen.message = locale.t("company.budget_not_enough");
                        }
                        Err(BudgetError::MaxLevel) => {
                            screen.message = locale.t("company.budget_max");
                        }
                        Err(BudgetError::UnknownUpgrade) => {
                            screen.message = locale.t("company.unknown_company");
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn text(parent: &mut ChildSpawnerCommands, value: String, size: f32, color: Color) {
    parent.spawn((Text::new(value), theme::font(size), TextColor(color)));
}

fn row(parent: &mut ChildSpawnerCommands, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    parent
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        })
        .with_children(build);
}

/// Tombol fleksibel dalam container (anchor/container, bukan lebar tetap),
/// min_height 52 untuk sentuh.
fn flex_button(
    parent: &mut ChildSpawnerCommands,
    action: UiAction,
    lines: Vec<(String, f32, Color)>,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            UiButton { action },
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(52),
                padding: UiRect::axes(px(10), px(6)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(theme::RADIUS)),
                ..default()
            },
            BackgroundColor(theme::BUTTON_BG),
            BorderColor::all(theme::BUTTON_BORDER),
        ))
        .with_children(|button| {
            for (line, size, color) in lines {
                text(button, line, size, color);
            }
        });
}

fn label_button(parent: &mut ChildSpawnerCommands, action: UiAction, label: String) {
    flex_button(parent, action, vec![(label, 16.0, theme::TEXT)]);
}

fn company_line(locale: &Locale, company: &CompanyDef) -> String {
    locale.t_params(
        if crate::career::office::is_office_company(company.id) {
            "company.detail_office"
        } else {
            "company.detail"
        },
        &[
            (
                "scale",
                locale.t(&format!("company.scale.{}", company.scale)),
            ),
            ("towers", company.towers.to_string()),
            ("olt", company.olt_count.to_string()),
            ("splitter", company.splitter_ratio.to_string()),
            ("brand", company.dominant_brand.to_string()),
        ],
    )
}

fn action_label(locale: &Locale, action: TaskAction) -> String {
    locale.t(match action {
        TaskAction::Dashboard => "edu.action.dashboard",
        TaskAction::Terminal => "edu.action.terminal",
        TaskAction::Config => "edu.action.config",
        TaskAction::Interact => "edu.action.interact",
    })
}

fn spawn_overview(panel: &mut ChildSpawnerCommands, locale: &Locale, active: &ActiveGame) {
    let data = &active.data;
    let current = company_of(data);
    text(
        panel,
        locale.t_params(
            "company.current",
            &[("company", locale.t(&format!("company.{}", current.id)))],
        ),
        18.0,
        theme::ACCENT,
    );
    text(panel, company_line(locale, current), 14.0, theme::TEXT);
    text(
        panel,
        locale.t_params(
            "company.career_line",
            &[
                ("rank", locale.t(&format!("rank.{}", data.rank))),
                ("xp", data.xp.to_string()),
                ("reputation", data.reputation.to_string()),
                ("transfers", data.company_transfers.to_string()),
            ],
        ),
        14.0,
        theme::TEXT_DIM,
    );
    if !data.competitor_company.is_empty() {
        text(
            panel,
            locale.t_params(
                "company.competitor_line",
                &[(
                    "company",
                    locale.t(&format!("company.{}", data.competitor_company)),
                )],
            ),
            14.0,
            theme::ACCENT_WARM,
        );
    }
    text(
        panel,
        locale.t("company.transfer_desc"),
        13.0,
        theme::TEXT_DIM,
    );
    row(panel, |cells| {
        label_button(cells, UiAction::CompanyResign, locale.t("company.resign"));
        label_button(
            cells,
            UiAction::CompanyBudget,
            locale.t("company.budget_title"),
        );
    });
    if transfer_eligible(data).is_err() {
        text(
            panel,
            locale.t("company.locked_rank"),
            13.0,
            theme::ACCENT_WARM,
        );
    }
}

fn spawn_vacancies(panel: &mut ChildSpawnerCommands, locale: &Locale, active: &ActiveGame) {
    text(
        panel,
        locale.t("company.vacancies_desc"),
        13.0,
        theme::TEXT_DIM,
    );
    for (index, company) in companies_for_path(active.data.path).iter().enumerate() {
        let is_current = company.id == active.data.company;
        let name = locale.t(&format!("company.{}", company.id));
        let salary_line = locale.t_params(
            "company.salary_line",
            &[
                ("permille", company.salary_permille.to_string()),
                ("budget", format_rupiah(company.budget_per_shift)),
            ],
        );
        if is_current {
            text(
                panel,
                format!("{} ({})", name, locale.t("company.current_mark")),
                16.0,
                theme::ACCENT,
            );
            text(panel, company_line(locale, company), 13.0, theme::TEXT_DIM);
            text(panel, salary_line, 13.0, theme::TEXT_DIM);
        } else {
            row(panel, |cells| {
                flex_button(
                    cells,
                    UiAction::CompanyApply(index),
                    vec![
                        (
                            format!("{} - {}", locale.t("company.apply"), name),
                            16.0,
                            theme::TEXT,
                        ),
                        (company_line(locale, company), 12.0, theme::TEXT_DIM),
                        (salary_line.clone(), 12.0, theme::TEXT_DIM),
                    ],
                );
            });
        }
    }
}

fn spawn_interview(panel: &mut ChildSpawnerCommands, locale: &Locale, screen: &CompanyScreen) {
    text(
        panel,
        locale.t("company.interview_desc"),
        13.0,
        theme::TEXT_DIM,
    );
    if let Some(session) = &screen.interview {
        text(
            panel,
            locale.t_params(
                "company.interview_progress",
                &[
                    (
                        "company",
                        locale.t(&format!("company.{}", session.company_id)),
                    ),
                    ("n", (session.index + 1).min(3).to_string()),
                ],
            ),
            14.0,
            theme::ACCENT_WARM,
        );
        if let Some(challenge) = session.current() {
            let title_key = if challenge.definition_id == "dns_misconfig" {
                "incident.dns.title".to_string()
            } else {
                format!("incident.{}.title", challenge.definition_id)
            };
            let summary_key = if challenge.definition_id == "dns_misconfig" {
                "incident.dns.summary".to_string()
            } else {
                format!("incident.{}.summary", challenge.definition_id)
            };
            text(panel, locale.t(&title_key), 18.0, theme::TEXT);
            text(panel, locale.t(&summary_key), 14.0, theme::TEXT_DIM);
            text(panel, locale.t("edu.exam_choose"), 14.0, theme::ACCENT);
            for (index, choice) in challenge.choices.iter().enumerate() {
                row(panel, |cells| {
                    label_button(
                        cells,
                        UiAction::CompanyAnswer(index),
                        action_label(locale, *choice),
                    );
                });
            }
        }
    }
}

fn spawn_offer(panel: &mut ChildSpawnerCommands, locale: &Locale, screen: &CompanyScreen) {
    if let Some(offer) = &screen.offer {
        text(
            panel,
            locale.t_params(
                "company.offer_line",
                &[
                    (
                        "company",
                        locale.t(&format!("company.{}", offer.company_id)),
                    ),
                    ("score", offer.interview_score.to_string()),
                    ("salary", format_rupiah(offer.shift_pay)),
                ],
            ),
            16.0,
            theme::TEXT,
        );
        text(panel, locale.t("company.offer_desc"), 13.0, theme::TEXT_DIM);
        row(panel, |cells| {
            label_button(cells, UiAction::CompanyAccept, locale.t("company.accept"));
            label_button(cells, UiAction::CompanyReject, locale.t("company.reject"));
        });
    }
}

fn spawn_budget(panel: &mut ChildSpawnerCommands, locale: &Locale, active: &ActiveGame) {
    let data = &active.data;
    if data.rank != "kepala_noc" {
        text(
            panel,
            locale.t("company.budget_locked"),
            14.0,
            theme::ACCENT_WARM,
        );
        return;
    }
    text(
        panel,
        locale.t_params(
            "company.budget_balance",
            &[
                ("balance", format_rupiah(data.budget_balance)),
                (
                    "per_shift",
                    format_rupiah(company_of(data).budget_per_shift),
                ),
            ],
        ),
        15.0,
        theme::ACCENT,
    );
    for (index, upgrade) in BUDGET_UPGRADES.iter().enumerate() {
        let level = budget_upgrade_level(data, upgrade.id);
        row(panel, |cells| {
            flex_button(
                cells,
                UiAction::BudgetBuy(index),
                vec![
                    (
                        format!(
                            "{} (Lv {}/5) - Rp{}",
                            locale.t(&format!("company.budget.{}", upgrade.id)),
                            level,
                            format_rupiah(
                                budget_upgrade_price(data, upgrade.id).unwrap_or(upgrade.price)
                            )
                        ),
                        15.0,
                        theme::TEXT,
                    ),
                    (
                        locale.t(&format!("company.budget.{}.desc", upgrade.id)),
                        12.0,
                        theme::TEXT_DIM,
                    ),
                ],
            );
        });
    }
}

fn page_title(locale: &Locale, page: CompanyPage) -> String {
    locale.t(match page {
        CompanyPage::Overview => "company.title",
        CompanyPage::Vacancies => "company.vacancies_title",
        CompanyPage::Interview => "company.interview_title",
        CompanyPage::Offer => "company.offer_title",
        CompanyPage::Budget => "company.budget_title",
    })
}

fn signature(locale: &Locale, active: &ActiveGame, screen: &CompanyScreen) -> String {
    format!(
        "{}|{:?}|{}|{}:{}:{}:{}:{}:{}:{:?}:{}:{}|{:?}|{:?}",
        locale.lang.code(),
        screen.stack,
        screen.message,
        active.data.company,
        active.data.rank,
        active.data.xp,
        active.data.reputation,
        active.data.company_transfers,
        active.data.competitor_company,
        active.data.company_upgrades,
        active.data.budget_balance,
        active.data.salary_permille,
        screen
            .interview
            .as_ref()
            .map(|s| (s.company_id.clone(), s.index, s.correct_count)),
        screen
            .offer
            .as_ref()
            .map(|o| (o.company_id.clone(), o.interview_score, o.shift_pay)),
    )
}

/// Sistem render overlay perusahaan (event-driven via signature cache).
pub fn render_company_screen(
    mut commands: Commands,
    state: Res<State<GameState>>,
    locale: Res<Locale>,
    active: Res<ActiveGame>,
    mut screen: ResMut<CompanyScreen>,
    roots: Query<Entity, With<CompanyUi>>,
    mut cache: Local<Option<String>>,
) {
    if !matches!(*state.get(), GameState::Shift | GameState::Fired) {
        if !screen.stack.is_empty() {
            screen.stack.clear();
            screen.interview = None;
            screen.offer = None;
        }
        if *cache != Some(String::new()) {
            for entity in &roots {
                commands.entity(entity).despawn();
            }
            *cache = Some(String::new());
        }
        return;
    }
    let sig = if screen.stack.is_empty() {
        String::new()
    } else {
        signature(&locale, &active, &screen)
    };
    if cache.as_deref() == Some(sig.as_str()) {
        return;
    }
    *cache = Some(sig);
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    let Some(page) = screen.top() else {
        return;
    };
    let stack_len = screen.stack.len();
    let message = screen.message.clone();
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                // Inset aman 18px semua sisi (safe area).
                padding: UiRect::all(px(SAFE_INSET)),
                ..default()
            },
            BackgroundColor(theme::OVERLAY),
            GlobalZIndex(51),
            CompanyUi,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: percent(100),
                    max_width: px(1020),
                    max_height: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(7),
                    padding: UiRect::all(px(14)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::BUTTON_BORDER),
            ))
            .with_children(|panel| {
                // Header: judul mengisi ruang, Kembali (stack>1) + Tutup.
                // Fokus awal sentuh: tombol pertama halaman adalah aksi
                // utama; tidak ada kontrol di bawah overlay yang menerima
                // aksi karena handler fase mengabaikan aksi Company*.
                row(panel, |cells| {
                    cells.spawn(theme::led_dot(theme::ACCENT));
                    cells.spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            ..default()
                        },
                        children![(
                            Text::new(page_title(&locale, page)),
                            theme::font(24.0),
                            TextColor(theme::TEXT),
                        )],
                    ));
                    if stack_len > 1 {
                        cells.spawn(theme::button_text(
                            UiAction::CompanyBack,
                            locale.t("edu.back"),
                            130.0,
                        ));
                    }
                    cells.spawn(theme::button_text(
                        UiAction::CompanyClose,
                        locale.t("edu.close"),
                        130.0,
                    ));
                });
                if !message.is_empty() {
                    text(panel, message, 14.0, theme::OK);
                }
                match page {
                    CompanyPage::Overview => spawn_overview(panel, &locale, &active),
                    CompanyPage::Vacancies => spawn_vacancies(panel, &locale, &active),
                    CompanyPage::Interview => spawn_interview(panel, &locale, &screen),
                    CompanyPage::Offer => spawn_offer(panel, &locale, &screen),
                    CompanyPage::Budget => spawn_budget(panel, &locale, &active),
                }
            });
        });
}

pub struct CompanyScreensPlugin;

impl Plugin for CompanyScreensPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CompanyScreen>().add_systems(
            Update,
            (handle_company_actions, render_company_screen).chain(),
        );
    }
}
