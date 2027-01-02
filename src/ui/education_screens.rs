//! Layar edukasi M4: hub kurikulum, detail modul + kuis, glosarium,
//! sandbox bebas, ujian promosi, dan 4 mini-game tangan.
//!
//! Mengikuti skill game-ui-ux: layar dimodelkan sebagai stack
//! (`EduScreen.stack`, push untuk overlay, pop untuk kembali, hanya layar
//! teratas yang dirender/menerima aksi), layout memakai container
//! ber-anchor (flex row/column + `flex_grow`/`flex_basis`, panel
//! `max_width`) bukan koordinat tetap, inset aman 18px di semua sisi,
//! tombol sentuh min_height 52 (>= 48dp), dan render event-driven:
//! overlay hanya dibangun ulang saat signature state yang tampil berubah
//! (pola cache HUD M3), bukan tiap frame. Membuka edukasi dari jeda tidak
//! mengubah fase shift, jadi timer tetap berhenti; tutup kembali ke jeda.

use std::net::Ipv4Addr;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::education::curriculum::{
    CompleteError, MODULES, TASKS, complete_task, module_career_unlocked, module_completed,
    module_progress, module_tasks, pass_quiz, quiz_questions,
};
use crate::education::exam::{
    ExamError, ExamOutcome, ExamSession, exam_eligible, finish_exam, start_exam,
};
use crate::education::glossary::TERMS;
use crate::education::sandbox::SandboxSession;
use crate::i18n::Locale;
use crate::incidents::TaskAction;
use crate::minigames::cable::{CableGame, T568B_KEYS};
use crate::minigames::drag::{CableDrag, DragRelease};
use crate::minigames::fiber::FiberGame;
use crate::minigames::psu::PsuGame;
use crate::minigames::record_minigame;
use crate::minigames::sfp::SfpGame;
use crate::save::ActiveGame;
use crate::save::storage::DataDir;
use crate::states::{GameState, ShiftPhase};
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::theme::{self, UiButton};

/// Inset aman (safe area) semua sisi overlay edukasi.
const SAFE_INSET: f32 = 18.0;
/// Istilah glosarium per halaman.
const GLOSSARY_PER_PAGE: usize = 6;

/// Satu halaman di stack layar edukasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EduPage {
    Hub,
    Module(u8),
    Glossary(usize),
    Sandbox,
    Exam,
    Minigame(u8),
}

/// Node konektor kabel yang diseret jari di papan mini-game.
#[derive(Component)]
pub struct DragConnectorNode;
/// Titik spline kabel seret (indeks 0..12).
#[derive(Component)]
pub struct DragDotNode(pub usize);

/// Akar overlay edukasi (dibangun ulang hanya saat signature berubah).
#[derive(Component)]
pub struct EduUi;

/// State layar edukasi: stack halaman + sesi sandbox/ujian/mini-game/kuis.
#[derive(Resource, Default)]
pub struct EduScreen {
    stack: Vec<EduPage>,
    /// Pesan status terakhir (sudah terlokalisasi), mis. hasil task/kuis.
    message: String,
    quiz_module: u8,
    quiz_answers: Vec<usize>,
    /// (modul, jumlah benar, lulus) hasil kuis terakhir.
    quiz_result: Option<(u8, usize, bool)>,
    sandbox: Option<SandboxSession>,
    sandbox_vlan_alt: bool,
    exam: Option<ExamSession>,
    exam_outcome: Option<ExamOutcome>,
    fiber: Option<FiberGame>,
    sfp: Option<SfpGame>,
    cable: Option<CableGame>,
    psu: Option<PsuGame>,
}

impl EduScreen {
    /// Apakah overlay edukasi sedang terbuka (gerak pemain dikunci).
    pub fn is_open(&self) -> bool {
        !self.stack.is_empty()
    }

    fn top(&self) -> Option<EduPage> {
        self.stack.last().copied()
    }
}

fn save(active: &mut ActiveGame, dir: &DataDir) {
    if let Err(err) = active.save(dir) {
        warn!("simpan setelah edukasi gagal: {err}");
    }
}

fn exam_reason(locale: &Locale, err: ExamError, cooldown_xp: u32) -> String {
    match err {
        ExamError::NotEnoughXp => locale.t("edu.exam_locked_xp"),
        ExamError::CurriculumIncomplete => locale.t("edu.exam_locked_curriculum"),
        ExamError::Cooldown => locale.t_params(
            "edu.exam_locked_cooldown",
            &[("xp", cooldown_xp.to_string())],
        ),
        ExamError::TopRank => locale.t("edu.exam_locked_top"),
    }
}

/// Sistem: proses semua aksi Edu*/Sandbox*/Exam*/Minigame*.
/// Simpan SaveData setelah task/kuis/ujian/mini-game selesai (pola dialogs:
/// `ActiveGame` + `DataDir`).
#[allow(clippy::too_many_arguments)]
pub fn handle_edu_actions(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut screen: ResMut<EduScreen>,
    mut active: ResMut<ActiveGame>,
    dir: Res<DataDir>,
    locale: Res<Locale>,
    mut drag: ResMut<CableDrag>,
) {
    let actions = pending.take_where(|action| {
        matches!(
            action,
            UiAction::EduOpen
                | UiAction::EduClose
                | UiAction::EduBack
                | UiAction::EduModule(_)
                | UiAction::EduTaskDone(_)
                | UiAction::EduQuizAnswer(_)
                | UiAction::EduGlossary
                | UiAction::EduGlossaryNext
                | UiAction::EduSandbox
                | UiAction::SandboxBreakDns
                | UiAction::SandboxFixDns
                | UiAction::SandboxToggleVlan
                | UiAction::SandboxToggleLink
                | UiAction::SandboxCheck
                | UiAction::SandboxReset
                | UiAction::EduExamStart
                | UiAction::ExamChoose(_)
                | UiAction::MinigameOpen(_)
                | UiAction::MinigameStep(_)
                | UiAction::MinigameReset
        )
    });
    if actions.is_empty() || *state.get() != GameState::Shift {
        return;
    }
    for action in actions {
        match action {
            UiAction::EduOpen => {
                // Edukasi dibuka dari jeda/rekap/mini-game Working,
                // bukan menutupi briefing.
                if *phase.get() == ShiftPhase::Briefing {
                    continue;
                }
                screen.stack = vec![EduPage::Hub];
                screen.message.clear();
            }
            UiAction::EduClose => {
                screen.stack.clear();
                screen.message.clear();
            }
            UiAction::EduBack => {
                if let Some(page) = screen.stack.pop()
                    && page == EduPage::Exam
                {
                    // Keluar ujian: sesi/hasil dibersihkan agar masuk lagi segar.
                    screen.exam = None;
                    screen.exam_outcome = None;
                }
                screen.message.clear();
            }
            UiAction::EduModule(module) => {
                screen.stack.push(EduPage::Module(module));
                screen.quiz_module = module;
                screen.quiz_answers.clear();
                screen.quiz_result = None;
                screen.message.clear();
            }
            UiAction::EduTaskDone(index) => {
                if let Some(task) = TASKS.get(index) {
                    match complete_task(&mut active.data, task.id) {
                        Ok(done) => {
                            screen.message = locale.t_params(
                                if done.first_time {
                                    "edu.task_completed"
                                } else {
                                    "edu.task_repeat_done"
                                },
                                &[("xp", done.xp.to_string())],
                            );
                            if done.module_completed {
                                screen.message = format!(
                                    "{} {}",
                                    screen.message,
                                    locale.t("edu.module_completed_toast")
                                );
                            }
                            save(&mut active, &dir);
                        }
                        Err(CompleteError::Locked) => {
                            screen.message = locale.t_params(
                                "edu.task_locked",
                                &[("rank", locale.t(&format!("rank.{}", task.min_rank)))],
                            );
                        }
                        Err(CompleteError::UnknownTask) => {}
                    }
                }
            }
            UiAction::EduQuizAnswer(display_index) => {
                let module = screen.quiz_module;
                let question_index = screen.quiz_answers.len();
                if screen.quiz_result.is_none() && question_index < 3 {
                    // Urutan tampil opsi diacak deterministik (rotasi), aksi
                    // membawa indeks tampil; petakan ke indeks opsi asli.
                    let order = quiz_option_order(module, question_index);
                    if let Some(original) = order.get(display_index) {
                        screen.quiz_answers.push(*original);
                    }
                    if screen.quiz_answers.len() == 3 {
                        let answers = screen.quiz_answers.clone();
                        let correct = quiz_questions(module)
                            .iter()
                            .zip(answers.iter())
                            .filter(|(q, a)| q.correct == **a)
                            .count();
                        let passed = pass_quiz(&mut active.data, module, &answers);
                        screen.quiz_result = Some((module, correct, passed));
                        screen.message = locale.t_params(
                            if passed {
                                "edu.quiz_passed"
                            } else {
                                "edu.quiz_failed"
                            },
                            &[("correct", correct.to_string())],
                        );
                        save(&mut active, &dir);
                    }
                }
            }
            UiAction::EduGlossary => {
                screen.stack.push(EduPage::Glossary(0));
                screen.message.clear();
            }
            UiAction::EduGlossaryNext => {
                let pages = TERMS.len().div_ceil(GLOSSARY_PER_PAGE).max(1);
                if let Some(EduPage::Glossary(page)) = screen.stack.last_mut() {
                    *page = (*page + 1) % pages;
                }
            }
            UiAction::EduSandbox => {
                if screen.sandbox.is_none() {
                    screen.sandbox = Some(SandboxSession::new());
                }
                screen.stack.push(EduPage::Sandbox);
                screen.message.clear();
            }
            UiAction::SandboxBreakDns => {
                if let Some(sandbox) = &mut screen.sandbox {
                    sandbox.break_dns();
                }
            }
            UiAction::SandboxFixDns => {
                if let Some(sandbox) = &mut screen.sandbox {
                    // DNS bebas: nilai apa pun yang terjangkau dinilai logika.
                    sandbox.fix_dns(Ipv4Addr::new(1, 1, 1, 1));
                }
            }
            UiAction::SandboxToggleVlan => {
                screen.sandbox_vlan_alt = !screen.sandbox_vlan_alt;
                let vlan = if screen.sandbox_vlan_alt { 20 } else { 10 };
                if let Some(sandbox) = &mut screen.sandbox {
                    sandbox.set_customer_vlan(vlan);
                }
            }
            UiAction::SandboxToggleLink => {
                if let Some(sandbox) = &mut screen.sandbox {
                    sandbox.toggle_first_link();
                }
            }
            UiAction::SandboxCheck => {
                if let Some(sandbox) = &mut screen.sandbox {
                    sandbox.run_checks();
                    // XP edukasi harian dibatasi logika sandbox; tanpa hukuman.
                    let xp = sandbox.claim_daily_xp(&mut active.data);
                    if xp > 0 {
                        screen.message =
                            locale.t_params("edu.sandbox_xp", &[("xp", xp.to_string())]);
                        save(&mut active, &dir);
                    }
                }
            }
            UiAction::SandboxReset => {
                if let Some(sandbox) = &mut screen.sandbox {
                    sandbox.reset();
                }
                screen.message.clear();
            }
            UiAction::EduExamStart => {
                if screen.stack.is_empty() {
                    screen.stack.push(EduPage::Hub);
                }
                if screen.top() != Some(EduPage::Exam) {
                    screen.stack.push(EduPage::Exam);
                }
                screen.message.clear();
                if screen.exam.is_none() && screen.exam_outcome.is_none() {
                    let seed = (u64::from(active.data.day) << 32)
                        ^ u64::from(active.data.exam_attempts).wrapping_mul(0x9e37_79b9)
                        ^ u64::from(active.data.xp);
                    match start_exam(&active.data, seed) {
                        Ok(session) => screen.exam = Some(session),
                        Err(err) => {
                            screen.message =
                                exam_reason(&locale, err, active.data.exam_cooldown_until_xp);
                        }
                    }
                }
            }
            UiAction::ExamChoose(choice) => {
                let finished = match &mut screen.exam {
                    Some(session) => {
                        session.answer(choice);
                        session.is_done()
                    }
                    None => false,
                };
                if finished && let Some(session) = screen.exam.take() {
                    let outcome = finish_exam(&mut active.data, &session);
                    screen.message = if outcome.passed {
                        locale.t_params(
                            "edu.exam_passed",
                            &[
                                ("score", outcome.score.to_string()),
                                ("rank", locale.t(&format!("rank.{}", outcome.new_rank))),
                            ],
                        )
                    } else {
                        locale.t_params("edu.exam_failed", &[("score", outcome.score.to_string())])
                    };
                    screen.exam_outcome = Some(outcome);
                    save(&mut active, &dir);
                }
            }
            UiAction::MinigameOpen(kind) => {
                // Sesi baru tiap dibuka agar bisa diulang tanpa hukuman.
                match kind {
                    0 => screen.fiber = Some(FiberGame::new()),
                    1 => screen.sfp = Some(SfpGame::new()),
                    2 => screen.cable = Some(CableGame::new()),
                    _ => screen.psu = Some(PsuGame::new()),
                }
                screen.stack.push(EduPage::Minigame(kind));
                screen.message.clear();
                drag.reset();
            }
            UiAction::MinigameStep(step) => {
                let kind = match screen.top() {
                    Some(EduPage::Minigame(kind)) => kind,
                    _ => continue,
                };
                let (ok, done) = match kind {
                    0 => match &mut screen.fiber {
                        Some(game) => (game.do_step(step), game.done),
                        None => (false, false),
                    },
                    1 => match &mut screen.sfp {
                        Some(game) => (game.do_step(step), game.done),
                        None => (false, false),
                    },
                    2 => match &mut screen.cable {
                        Some(game) => (game.place(step), game.done),
                        None => (false, false),
                    },
                    _ => match &mut screen.psu {
                        Some(game) => (game.do_step(step), game.done),
                        None => (false, false),
                    },
                };
                if done {
                    let id = ["fiber", "sfp", "cable", "psu"][usize::from(kind.min(3))];
                    record_minigame(&mut active.data, id);
                    screen.message = locale.t("minigame.done");
                    save(&mut active, &dir);
                } else if !ok {
                    screen.message = locale.t("minigame.wrong");
                } else {
                    screen.message.clear();
                }
            }
            UiAction::MinigameReset => {
                match screen.top() {
                    Some(EduPage::Minigame(0)) => {
                        if let Some(game) = &mut screen.fiber {
                            game.reset();
                        }
                    }
                    Some(EduPage::Minigame(1)) => {
                        if let Some(game) = &mut screen.sfp {
                            game.reset();
                        }
                    }
                    Some(EduPage::Minigame(2)) => {
                        if let Some(game) = &mut screen.cable {
                            game.reset();
                        }
                    }
                    Some(EduPage::Minigame(_)) => {
                        if let Some(game) = &mut screen.psu {
                            game.reset();
                        }
                    }
                    _ => {}
                }
                screen.message.clear();
                drag.reset();
            }
            _ => {}
        }
    }
}

/// Urutan tampil opsi kuis: rotasi deterministik per modul+soal agar posisi
/// jawaban benar tidak berpola tetap di layar.
fn quiz_option_order(module: u8, question_index: usize) -> [usize; 3] {
    let shift = (usize::from(module) + question_index) % 3;
    [shift, (shift + 1) % 3, (shift + 2) % 3]
}

/// Urutan tampil tombol langkah mini-game: deterministik, bukan urutan benar.
fn step_display_order(count: usize, kind: u8) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    if count > 1 {
        order.rotate_left(1 + usize::from(kind) % (count - 1));
        order.reverse();
    }
    order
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

/// Tombol fleksibel dalam container: mengisi ruang baris (anchor/container,
/// bukan lebar tetap), min_height 52 untuk sentuh.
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

fn page_title(locale: &Locale, page: EduPage) -> String {
    match page {
        EduPage::Hub => locale.t("edu.title"),
        EduPage::Module(module) => locale.t_params(
            "edu.module_label",
            &[
                ("n", module.to_string()),
                ("title", locale.t(&format!("edu.module.{module}.title"))),
            ],
        ),
        EduPage::Glossary(_) => locale.t("edu.glossary_title"),
        EduPage::Sandbox => locale.t("edu.sandbox_title"),
        EduPage::Exam => locale.t("edu.exam_title"),
        EduPage::Minigame(kind) => locale.t(match kind {
            0 => "minigame.fiber.title",
            1 => "minigame.sfp.title",
            2 => "minigame.cable.title",
            _ => "minigame.psu.title",
        }),
    }
}

fn spawn_hub(panel: &mut ChildSpawnerCommands, locale: &Locale, active: &ActiveGame) {
    text(panel, locale.t("edu.subtitle"), 13.0, theme::TEXT_DIM);
    text(
        panel,
        locale.t_params(
            "edu.progress",
            &[
                (
                    "done",
                    active.data.completed_curriculum_tasks.len().to_string(),
                ),
                ("total", TASKS.len().to_string()),
                ("quizzes", active.data.completed_quizzes.len().to_string()),
            ],
        ),
        14.0,
        theme::ACCENT,
    );
    // Grid modul 2 kolom x 5 baris agar muat landscape tanpa scroll.
    for pair in MODULES.chunks(2) {
        row(panel, |cells| {
            for module in pair {
                let (done, total) = module_progress(&active.data, module.id);
                let unlocked = module_career_unlocked(&active.data.rank, module.id);
                let mut status = locale.t_params(
                    "edu.module_progress",
                    &[("done", done.to_string()), ("total", total.to_string())],
                );
                if module_completed(&active.data, module.id) {
                    status = format!("{status} - {}", locale.t("edu.module_done"));
                } else if active.data.completed_quizzes.contains(&module.id) {
                    status = format!("{status} - {}", locale.t("edu.module_quiz_done"));
                } else if !unlocked {
                    status = format!("{status} - {}", locale.t("edu.module_locked"));
                }
                flex_button(
                    cells,
                    UiAction::EduModule(module.id),
                    vec![
                        (
                            locale.t_params(
                                "edu.module_label",
                                &[
                                    ("n", module.id.to_string()),
                                    ("title", locale.t(module.title_key)),
                                ],
                            ),
                            15.0,
                            theme::TEXT,
                        ),
                        (
                            status,
                            12.0,
                            if unlocked {
                                theme::TEXT_DIM
                            } else {
                                theme::ACCENT_WARM
                            },
                        ),
                    ],
                );
            }
        });
    }
    row(panel, |cells| {
        label_button(cells, UiAction::EduGlossary, locale.t("edu.glossary"));
        label_button(cells, UiAction::EduSandbox, locale.t("edu.sandbox"));
        label_button(cells, UiAction::EduExamStart, locale.t("edu.exam"));
    });
    text(panel, locale.t("edu.minigames"), 14.0, theme::ACCENT_WARM);
    row(panel, |cells| {
        for (kind, key) in [
            (0u8, "minigame.fiber.short"),
            (1, "minigame.sfp.short"),
            (2, "minigame.cable.short"),
            (3, "minigame.psu.short"),
        ] {
            label_button(cells, UiAction::MinigameOpen(kind), locale.t(key));
        }
    });
}

fn spawn_module(
    panel: &mut ChildSpawnerCommands,
    locale: &Locale,
    active: &ActiveGame,
    screen: &EduScreen,
    module: u8,
) {
    // Teori selalu terbuka walau task terkunci jabatan.
    text(panel, locale.t("edu.theory"), 14.0, theme::ACCENT_WARM);
    text(
        panel,
        locale.t(&format!("edu.module.{module}.theory")),
        14.0,
        theme::TEXT,
    );
    text(panel, locale.t("edu.tasks"), 14.0, theme::ACCENT_WARM);
    for task in module_tasks(module) {
        let index = TASKS.iter().position(|t| t.id == task.id).unwrap_or(0);
        let unlocked = module_career_unlocked(&active.data.rank, module);
        let done = active
            .data
            .completed_curriculum_tasks
            .iter()
            .any(|id| id == task.id);
        row(panel, |cells| {
            cells.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..default()
                },
                children![(
                    Text::new(locale.t(task.title_key)),
                    theme::font(14.0),
                    TextColor(theme::TEXT),
                )],
            ));
            if unlocked {
                let xp = if done { 0 } else { task.xp };
                cells.spawn(theme::button_text(
                    UiAction::EduTaskDone(index),
                    locale.t_params(
                        if done {
                            "edu.task_repeat_btn"
                        } else {
                            "edu.task_done_btn"
                        },
                        &[("xp", xp.to_string())],
                    ),
                    190.0,
                ));
            } else {
                text(
                    cells,
                    locale.t_params(
                        "edu.task_locked",
                        &[("rank", locale.t(&format!("rank.{}", task.min_rank)))],
                    ),
                    13.0,
                    theme::ACCENT_WARM,
                );
            }
        });
    }
    // Kuis 3 soal: satu soal aktif, opsi diacak urutan tampilnya.
    text(panel, locale.t("edu.quiz"), 14.0, theme::ACCENT_WARM);
    if active.data.completed_quizzes.contains(&module) && screen.quiz_result.is_none() {
        text(panel, locale.t("edu.quiz_already"), 12.0, theme::OK);
    }
    let questions = quiz_questions(module);
    let question_index = screen.quiz_answers.len();
    if screen.quiz_result.is_none()
        && let Some(question) = questions.get(question_index)
    {
        text(
            panel,
            locale.t_params(
                "edu.quiz_question",
                &[
                    ("n", (question_index + 1).to_string()),
                    ("q", locale.t(question.question_key)),
                ],
            ),
            15.0,
            theme::TEXT,
        );
        let order = quiz_option_order(module, question_index);
        row(panel, |cells| {
            for (display_index, original) in order.iter().enumerate() {
                label_button(
                    cells,
                    UiAction::EduQuizAnswer(display_index),
                    locale.t(question.options.get(*original).copied().unwrap_or("")),
                );
            }
        });
    }
}

fn spawn_glossary(panel: &mut ChildSpawnerCommands, locale: &Locale, page: usize) {
    let pages = TERMS.len().div_ceil(GLOSSARY_PER_PAGE).max(1);
    let page = page % pages;
    let terms: Vec<_> = TERMS
        .iter()
        .skip(page * GLOSSARY_PER_PAGE)
        .take(GLOSSARY_PER_PAGE)
        .collect();
    // 2 kolom x 3 baris kartu istilah.
    for pair in terms.chunks(2) {
        row(panel, |cells| {
            for term in pair {
                cells
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            min_height: px(64),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(2),
                            padding: UiRect::all(px(10)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(theme::RADIUS)),
                            ..default()
                        },
                        BackgroundColor(theme::PANEL_LIGHT),
                        BorderColor::all(theme::BUTTON_BORDER),
                    ))
                    .with_children(|card| {
                        text(card, locale.t(term.term_key), 15.0, theme::ACCENT);
                        text(card, locale.t(term.def_key), 13.0, theme::TEXT);
                    });
            }
        });
    }
    row(panel, |cells| {
        text(
            cells,
            locale.t_params(
                "edu.glossary_page",
                &[
                    ("page", (page + 1).to_string()),
                    ("total", pages.to_string()),
                ],
            ),
            13.0,
            theme::TEXT_DIM,
        );
        label_button(
            cells,
            UiAction::EduGlossaryNext,
            locale.t("edu.glossary_next"),
        );
    });
}

fn spawn_sandbox(panel: &mut ChildSpawnerCommands, locale: &Locale, screen: &EduScreen) {
    text(panel, locale.t("edu.sandbox_desc"), 13.0, theme::TEXT_DIM);
    let Some(sandbox) = &screen.sandbox else {
        return;
    };
    text(
        panel,
        locale.t_params(
            "edu.sandbox_status",
            &[
                ("edits", sandbox.edits.to_string()),
                ("checks", sandbox.checks.to_string()),
            ],
        ),
        13.0,
        theme::TEXT_DIM,
    );
    match &sandbox.last_report {
        None => text(panel, locale.t("edu.sandbox_no_report"), 14.0, theme::TEXT),
        Some(report) => {
            text(
                panel,
                locale.t(if report.customer_online {
                    "edu.sandbox_online"
                } else {
                    "edu.sandbox_offline"
                }),
                16.0,
                if report.customer_online {
                    theme::OK
                } else {
                    theme::DANGER
                },
            );
            let ok_fail = |value: bool| {
                locale.t(if value {
                    "edu.sandbox_ok"
                } else {
                    "edu.sandbox_fail"
                })
            };
            text(
                panel,
                format!(
                    "{}  {}",
                    locale.t_params("edu.sandbox_ping", &[("result", ok_fail(report.ping_ok))]),
                    locale.t_params("edu.sandbox_dns", &[("result", ok_fail(report.dns_ok))])
                ),
                14.0,
                theme::TEXT,
            );
            if report.issue_codes.is_empty() {
                text(panel, locale.t("edu.sandbox_clean"), 14.0, theme::OK);
            } else {
                text(
                    panel,
                    locale.t_params(
                        "edu.sandbox_issues",
                        &[("issues", report.issue_codes.join(", "))],
                    ),
                    14.0,
                    theme::ACCENT_WARM,
                );
            }
        }
    }
    row(panel, |cells| {
        label_button(
            cells,
            UiAction::SandboxBreakDns,
            locale.t("edu.sandbox_break_dns"),
        );
        label_button(
            cells,
            UiAction::SandboxFixDns,
            locale.t("edu.sandbox_fix_dns"),
        );
        label_button(
            cells,
            UiAction::SandboxToggleVlan,
            locale.t("edu.sandbox_toggle_vlan"),
        );
    });
    row(panel, |cells| {
        label_button(
            cells,
            UiAction::SandboxToggleLink,
            locale.t("edu.sandbox_toggle_link"),
        );
        label_button(cells, UiAction::SandboxCheck, locale.t("edu.sandbox_check"));
        label_button(cells, UiAction::SandboxReset, locale.t("edu.sandbox_reset"));
    });
}

fn action_label(locale: &Locale, action: TaskAction) -> String {
    locale.t(match action {
        TaskAction::Dashboard => "edu.action.dashboard",
        TaskAction::Terminal => "edu.action.terminal",
        TaskAction::Config => "edu.action.config",
        TaskAction::Interact => "edu.action.interact",
    })
}

fn incident_text(locale: &Locale, definition_id: &str, suffix: &str) -> String {
    // Sama seperti IncidentDefinition::title_key/summary_key (dns khusus).
    if definition_id == "dns_misconfig" {
        locale.t(&format!("incident.dns.{suffix}"))
    } else {
        locale.t(&format!("incident.{definition_id}.{suffix}"))
    }
}

fn spawn_exam(
    panel: &mut ChildSpawnerCommands,
    locale: &Locale,
    active: &ActiveGame,
    screen: &EduScreen,
) {
    // Tanpa panduan/mentor: hanya tantangan + pilihan aksi.
    text(panel, locale.t("edu.exam_desc"), 13.0, theme::TEXT_DIM);
    text(
        panel,
        locale.t_params(
            "edu.exam_attempts",
            &[("count", active.data.exam_attempts.to_string())],
        ),
        13.0,
        theme::TEXT_DIM,
    );
    if let Some(session) = &screen.exam {
        if let Some(challenge) = session.challenges.get(session.index) {
            text(
                panel,
                locale.t_params(
                    "edu.exam_challenge",
                    &[("n", (session.index + 1).to_string())],
                ),
                14.0,
                theme::ACCENT_WARM,
            );
            text(
                panel,
                incident_text(locale, &challenge.definition_id, "title"),
                18.0,
                theme::TEXT,
            );
            text(
                panel,
                incident_text(locale, &challenge.definition_id, "summary"),
                14.0,
                theme::TEXT_DIM,
            );
            text(panel, locale.t("edu.exam_choose"), 14.0, theme::ACCENT);
            for (index, choice) in challenge.choices.iter().enumerate() {
                row(panel, |cells| {
                    label_button(
                        cells,
                        UiAction::ExamChoose(index),
                        action_label(locale, *choice),
                    );
                });
            }
        }
    } else if screen.exam_outcome.is_none() {
        match exam_eligible(&active.data) {
            Ok(()) => row(panel, |cells| {
                label_button(cells, UiAction::EduExamStart, locale.t("edu.exam_start"));
            }),
            Err(err) => text(
                panel,
                exam_reason(locale, err, active.data.exam_cooldown_until_xp),
                14.0,
                theme::ACCENT_WARM,
            ),
        }
    }
}

fn spawn_minigame(panel: &mut ChildSpawnerCommands, locale: &Locale, screen: &EduScreen, kind: u8) {
    let (step, total, mistakes, done) = match kind {
        0 => screen
            .fiber
            .as_ref()
            .map(|g| (g.step, 4, g.mistakes, g.done))
            .unwrap_or((0, 4, 0, false)),
        1 => screen
            .sfp
            .as_ref()
            .map(|g| (g.step, 6, g.mistakes, g.done))
            .unwrap_or((0, 6, 0, false)),
        2 => screen
            .cable
            .as_ref()
            .map(|g| (g.placed.len(), 8, g.mistakes, g.done))
            .unwrap_or((0, 8, 0, false)),
        _ => screen
            .psu
            .as_ref()
            .map(|g| (g.step, 4, g.mistakes, g.done))
            .unwrap_or((0, 4, 0, false)),
    };
    text(
        panel,
        locale.t_params(
            "minigame.status",
            &[
                ("step", step.min(total).to_string()),
                ("total", total.to_string()),
                ("mistakes", mistakes.to_string()),
            ],
        ),
        14.0,
        theme::ACCENT,
    );
    if kind == 0
        && let Some(game) = &screen.fiber
    {
        text(
            panel,
            locale.t_params(
                "minigame.fiber.attenuation",
                &[("db", format!("{:.1}", game.attenuation_db))],
            ),
            14.0,
            if game.attenuation_db <= 28.0 {
                theme::OK
            } else {
                theme::DANGER
            },
        );
    }
    if kind == 2 {
        text(
            panel,
            locale.t("minigame.cable.hint"),
            13.0,
            theme::TEXT_DIM,
        );
        if let Some(game) = &screen.cable
            && !game.placed.is_empty()
        {
            let placed: Vec<String> = game
                .placed
                .iter()
                .map(|color| locale.t(T568B_KEYS.get(*color).copied().unwrap_or("")))
                .collect();
            text(
                panel,
                locale.t_params("minigame.cable.placed", &[("placed", placed.join(" - "))]),
                13.0,
                theme::TEXT,
            );
        }
    }
    // Papan seret kabel: fiber langkah colok dan kabel LAN bisa
    // diseret pakai jari ke port; tombol langkah tetap alternatif.
    let drag_active = !done && ((kind == 0 && step == 2) || kind == 2);
    if drag_active {
        text(panel, locale.t("minigame.drag.hint"), 13.0, theme::ACCENT);
        spawn_drag_board(panel, locale);
    }
    if !done {
        let order = step_display_order(total, kind);
        let per_row = if kind == 2 { 4 } else { 2 };
        for chunk in order.chunks(per_row) {
            row(panel, |cells| {
                for step_index in chunk {
                    let label = match kind {
                        0 => locale.t(&format!("minigame.fiber.step.{step_index}")),
                        1 => locale.t(&format!("minigame.sfp.step.{step_index}")),
                        2 => locale.t(T568B_KEYS.get(*step_index).copied().unwrap_or("")),
                        _ => locale.t(&format!("minigame.psu.step.{step_index}")),
                    };
                    label_button(cells, UiAction::MinigameStep(*step_index), label);
                }
            });
        }
    }
    row(panel, |cells| {
        label_button(cells, UiAction::MinigameReset, locale.t("minigame.reset"));
    });
}

/// Papan seret kabel: jangkar kiri, spline titik, konektor, port kanan.
fn spawn_drag_board(panel: &mut ChildSpawnerCommands, locale: &Locale) {
    panel
        .spawn((
            Node {
                width: percent(100),
                height: px(150),
                position_type: PositionType::Relative,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(theme::RADIUS)),
                ..default()
            },
            BackgroundColor(theme::PANEL_LIGHT),
            BorderColor::all(theme::BUTTON_BORDER),
        ))
        .with_children(|board| {
            for i in 0..12 {
                board.spawn((
                    DragDotNode(i),
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(10.0 + i as f32 * 1.2),
                        top: percent(62),
                        width: px(10),
                        height: px(10),
                        border_radius: BorderRadius::all(px(5)),
                        ..default()
                    },
                    BackgroundColor(theme::ACCENT_WARM),
                    Pickable::IGNORE,
                ));
            }
            // Port tujuan kanan.
            board
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: percent(6),
                        top: percent(38),
                        width: px(76),
                        height: px(64),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(theme::PANEL),
                    BorderColor::all(theme::OK),
                    Pickable::IGNORE,
                ))
                .with_children(|port| {
                    port.spawn((
                        Text::new(locale.t("minigame.drag.port")),
                        theme::font(14.0),
                        TextColor(theme::OK),
                    ));
                });
            // Konektor yang diseret (target sentuh besar).
            board.spawn((
                DragConnectorNode,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(16),
                    top: percent(42),
                    width: px(64),
                    height: px(52),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
                    ..default()
                },
                BackgroundColor(theme::PRIMARY_BG),
                BorderColor::all(theme::TEXT),
                // Seret dibaca dari sentuhan mentah, bukan picking.
                Pickable::IGNORE,
            ));
        });
}

/// Baca sentuhan/mouse untuk seret kabel saat mini-game fiber
/// langkah colok atau kabel LAN aktif. Lepas di port = langkah benar.
#[allow(clippy::too_many_arguments)]
fn read_cable_drag(
    windows: Query<&Window>,
    mut touches: MessageReader<bevy::input::touch::TouchInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    screen: Res<EduScreen>,
    mut drag: ResMut<CableDrag>,
    mut pending: ResMut<PendingAction>,
    mut mouse_was_down: Local<bool>,
) {
    use bevy::input::touch::TouchPhase;
    let (active, correct_step) = match screen.top() {
        Some(EduPage::Minigame(0)) => (
            screen
                .fiber
                .as_ref()
                .is_some_and(|g| g.step == 2 && !g.done),
            2,
        ),
        Some(EduPage::Minigame(2)) => (
            screen.cable.as_ref().is_some_and(|g| !g.done),
            screen.cable.as_ref().map_or(0, |g| g.placed.len()),
        ),
        _ => (false, 0),
    };
    if !active {
        touches.clear();
        return;
    }
    let Ok(window) = windows.single() else {
        touches.clear();
        return;
    };
    let size = Vec2::new(window.width().max(1.0), window.height().max(1.0));
    let mut release = false;
    for touch in touches.read() {
        let pos = touch.position / size;
        match touch.phase {
            TouchPhase::Started => {
                drag.grab(pos);
            }
            TouchPhase::Moved => drag.drag_to(pos),
            TouchPhase::Ended | TouchPhase::Canceled => release = true,
        }
    }
    // Mouse untuk desktop/tes: tahan-seret-lepas sama seperti jari.
    let down = mouse.pressed(MouseButton::Left);
    if let Some(cursor) = window.cursor_position() {
        let pos = cursor / size;
        if down && !*mouse_was_down {
            drag.grab(pos);
        } else if down {
            drag.drag_to(pos);
        }
    }
    if !down && *mouse_was_down {
        release = true;
    }
    *mouse_was_down = down;
    if release && drag.release() == DragRelease::Locked {
        pending.push(UiAction::MinigameStep(correct_step));
    }
}

/// Perbarui posisi konektor + spline hanya saat state seret berubah.
fn refresh_drag_board(
    drag: Res<CableDrag>,
    mut connector: Query<&mut Node, (With<DragConnectorNode>, Without<DragDotNode>)>,
    mut dots: Query<(&DragDotNode, &mut Node), Without<DragConnectorNode>>,
) {
    if !drag.is_changed() {
        return;
    }
    // Fraksi layar -> persen papan (panel ~86% lebar, papan di tengah).
    let to_board = |p: Vec2| {
        Vec2::new(
            ((p.x - 0.07) / 0.86 * 100.0).clamp(0.0, 96.0),
            ((p.y - 0.52) / 0.28 * 100.0).clamp(0.0, 92.0),
        )
    };
    let c = to_board(drag.pos);
    for mut node in &mut connector {
        node.left = percent(c.x - 4.0);
        node.top = percent(c.y - 8.0);
    }
    let points = drag.spline_points(12);
    for (dot, mut node) in &mut dots {
        if let Some(point) = points.get(dot.0) {
            let b = to_board(*point);
            node.left = percent(b.x);
            node.top = percent(b.y);
        }
    }
}

/// Signature semua yang tampil; render ulang hanya bila berubah.
/// Hash signature tanpa alokasi String tiap frame.
fn signature(locale: &Locale, active: &ActiveGame, screen: &EduScreen) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = super::theme::FnvHasher::default();
    locale.lang.code().hash(&mut h);
    for page in &screen.stack {
        std::mem::discriminant(page).hash(&mut h);
        match page {
            EduPage::Module(m) | EduPage::Minigame(m) => m.hash(&mut h),
            EduPage::Glossary(g) => g.hash(&mut h),
            _ => {}
        }
    }
    screen.message.hash(&mut h);
    active.data.rank.hash(&mut h);
    active.data.xp.hash(&mut h);
    active.data.completed_curriculum_tasks.hash(&mut h);
    active.data.completed_quizzes.hash(&mut h);
    active.data.minigames_done.hash(&mut h);
    screen.quiz_answers.hash(&mut h);
    screen.quiz_result.hash(&mut h);
    if let Some(sandbox) = &screen.sandbox {
        sandbox.edits.hash(&mut h);
        sandbox.checks.hash(&mut h);
        if let Some(report) = &sandbox.last_report {
            report.issue_codes.hash(&mut h);
            report.ping_ok.hash(&mut h);
            report.dns_ok.hash(&mut h);
            report.customer_online.hash(&mut h);
        }
    }
    if let Some(exam) = &screen.exam {
        exam.index.hash(&mut h);
        exam.correct_count.hash(&mut h);
        exam.mistakes.hash(&mut h);
        for challenge in &exam.challenges {
            challenge.definition_id.hash(&mut h);
        }
    }
    if let Some(outcome) = &screen.exam_outcome {
        outcome.score.hash(&mut h);
        outcome.passed.hash(&mut h);
        outcome.new_rank.hash(&mut h);
    }
    if let Some(g) = &screen.fiber {
        g.step.hash(&mut h);
        g.mistakes.hash(&mut h);
        g.done.hash(&mut h);
    }
    if let Some(g) = &screen.sfp {
        g.step.hash(&mut h);
        g.mistakes.hash(&mut h);
        g.done.hash(&mut h);
    }
    if let Some(g) = &screen.psu {
        g.step.hash(&mut h);
        g.mistakes.hash(&mut h);
        g.done.hash(&mut h);
    }
    if let Some(cable) = &screen.cable {
        cable.placed.hash(&mut h);
        cable.mistakes.hash(&mut h);
        cable.done.hash(&mut h);
    }
    h.finish()
}

/// Sistem render overlay edukasi (event-driven via signature cache).
pub fn render_edu_screen(
    mut commands: Commands,
    state: Res<State<GameState>>,
    locale: Res<Locale>,
    active: Res<ActiveGame>,
    mut screen: ResMut<EduScreen>,
    roots: Query<Entity, With<EduUi>>,
    mut cache: Local<Option<u64>>,
) {
    if *state.get() != GameState::Shift {
        if !screen.stack.is_empty() {
            screen.stack.clear();
        }
        if *cache != Some(0) {
            for entity in &roots {
                commands.entity(entity).despawn();
            }
            *cache = Some(0);
        }
        return;
    }
    let sig = if screen.stack.is_empty() {
        0
    } else {
        signature(&locale, &active, &screen)
    };
    if *cache == Some(sig) {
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
            GlobalZIndex(50),
            EduUi,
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
                            UiAction::EduBack,
                            locale.t("edu.back"),
                            130.0,
                        ));
                    }
                    cells.spawn(theme::button_text(
                        UiAction::EduClose,
                        locale.t("edu.close"),
                        130.0,
                    ));
                });
                if !message.is_empty() {
                    text(panel, message, 14.0, theme::OK);
                }
                match page {
                    EduPage::Hub => spawn_hub(panel, &locale, &active),
                    EduPage::Module(module) => {
                        spawn_module(panel, &locale, &active, &screen, module)
                    }
                    EduPage::Glossary(page) => spawn_glossary(panel, &locale, page),
                    EduPage::Sandbox => spawn_sandbox(panel, &locale, &screen),
                    EduPage::Exam => spawn_exam(panel, &locale, &active, &screen),
                    EduPage::Minigame(kind) => spawn_minigame(panel, &locale, &screen, kind),
                }
            });
        });
}

pub struct EducationScreensPlugin;

impl Plugin for EducationScreensPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EduScreen>()
            .init_resource::<CableDrag>()
            .add_systems(
                Update,
                (
                    read_cable_drag,
                    handle_edu_actions,
                    render_edu_screen,
                    refresh_drag_board,
                )
                    .chain(),
            );
    }
}
