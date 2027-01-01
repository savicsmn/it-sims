//! HUD shift: jam, alert, XP, reputasi, uang, prompt interaksi, joystick.

use bevy::prelude::*;

use crate::career::xp::{next_kepala_tier_xp, next_promotion_xp};
use crate::i18n::Locale;
use crate::incidents::{ActiveIncident, DailyPlan, IncidentStatus};
use crate::live_network::LiveNetwork;
use crate::player::interact::InteractionState;
use crate::player::touch::TouchControls;
use crate::save::ActiveGame;
use crate::settings::Settings;
use crate::shift::clock::{ShiftClock, format_game_time, format_remaining};
use crate::states::{ActiveOverlay, GameState, ShiftPhase};
use crate::ui::actions::UiAction;
use crate::ui::theme::{self, HudUi};

/// Field teks HUD yang diperbarui tiap frame.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudField {
    Day,
    Time,
    Rank,
    Rep,
    Money,
    Live,
    Alert,
    Prompt,
    Toast,
}

/// Tombol sentuh Interaksi: hanya tampil saat perangkat dalam jangkauan.
#[derive(Component)]
pub struct InteractButton;

/// Label FPS kecil di pojok HUD shift (dekoratif, tidak menangkap klik).
#[derive(Component)]
pub struct FpsText;

/// Pengukur FPS ringan: frame dihitung selama satu detik, teks hanya
/// diperbarui sekali per detik, bukan tiap frame.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct FpsMeter {
    elapsed_micros: u64,
    frames: u32,
}

impl FpsMeter {
    /// Beri satu frame; kembalikan FPS rata-rata bila jendela satu
    /// detik sudah penuh, selain itu `None` (teks tidak diubah).
    pub fn observe(&mut self, delta_secs: f32) -> Option<u32> {
        if !delta_secs.is_finite() || delta_secs <= 0.0 {
            return None;
        }
        // Hitch loading/resume yang sangat panjang dijepit agar satu
        // frame macet tidak membuat angka FPS runtuh sesaat. Akumulasi
        // mikrodetik integer menghindari galat float di batas 1 detik.
        self.elapsed_micros += (delta_secs.min(1.0) * 1_000_000.0).round() as u64;
        self.frames += 1;
        if self.elapsed_micros < 1_000_000 {
            return None;
        }
        let fps =
            (f64::from(self.frames) * 1_000_000.0 / self.elapsed_micros as f64).round() as u32;
        self.elapsed_micros = 0;
        self.frames = 0;
        Some(fps)
    }

    pub fn reset(&mut self) {
        self.elapsed_micros = 0;
        self.frames = 0;
    }
}

#[derive(Component)]
pub struct JoystickBase;
#[derive(Component)]
pub struct JoystickKnob;

/// Pesan singkat sementara (mis. "Tersimpan").
#[derive(Resource, Debug, Default, Clone)]
pub struct Toast {
    pub message: String,
    pub remaining: f32,
}

impl Toast {
    pub fn show_text(&mut self, message: String) {
        self.message = message;
        self.remaining = 2.2;
    }
}

/// Format rupiah dengan titik ribuan, mis. 150000 -> "150.000".
pub fn format_rupiah(value: u32) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (digits.len() - idx) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

fn mix(base: Color, alpha: f32) -> Color {
    let s = base.to_srgba();
    Color::srgba(s.red, s.green, s.blue, alpha)
}

/// Bangun HUD saat memasuki state Shift.
pub fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                // HUD mulai tersembunyi; refresh_hud menampilkannya
                // hanya saat Working/Paused. Dulu HUD tampil full-screen
                // di atas briefing dan memblokir tombolnya.
                display: Display::None,
                ..default()
            },
            // Akar HUD full-screen tidak boleh menangkap klik; hanya
            // tombol anaknya (Jeda/Interaksi) yang pickable.
            Pickable::IGNORE,
            HudUi,
        ))
        .with_children(|root| {
            // Panel kiri atas: hari, jam, karier, uang, alert.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(18),
                    top: px(14),
                    width: px(320),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    padding: UiRect::all(px(10)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
                    ..default()
                },
                BackgroundColor(mix(theme::PANEL, 0.82)),
                BorderColor::all(theme::BUTTON_BORDER),
                Pickable::IGNORE,
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(theme::SPACE_SM),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|leds| {
                        leds.spawn(theme::led_dot(theme::OK));
                        leds.spawn(theme::led_dot(theme::ACCENT));
                        leds.spawn(theme::led_dot(theme::ACCENT_WARM));
                    });
                panel.spawn((
                    Text::new(""),
                    HudField::Day,
                    theme::font(16.0),
                    TextColor(theme::TEXT),
                ));
                panel.spawn((
                    Text::new(""),
                    HudField::Time,
                    theme::font(13.0),
                    TextColor(theme::ACCENT),
                ));
                panel.spawn((
                    Text::new(""),
                    HudField::Rank,
                    theme::font(12.0),
                    TextColor(theme::TEXT_DIM),
                ));
                panel.spawn((
                    Text::new(""),
                    HudField::Rep,
                    theme::font(12.0),
                    TextColor(theme::TEXT_DIM),
                ));
                panel.spawn((
                    Text::new(""),
                    HudField::Money,
                    theme::font(12.0),
                    TextColor(theme::ACCENT_WARM),
                ));
                panel.spawn((
                    Text::new(""),
                    HudField::Live,
                    theme::font(12.0),
                    TextColor(theme::ACCENT),
                ));
                panel.spawn((
                    Text::new(""),
                    HudField::Alert,
                    theme::font(12.0),
                    TextColor(theme::TEXT),
                ));
            });

            // Tombol kanan atas: Peta dan Jeda.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: px(18),
                    top: px(14),
                    flex_direction: FlexDirection::Row,
                    column_gap: px(8),
                    ..default()
                },
                // Wadah dekoratif tidak menangkap klik; tombol Jeda
                // di dalamnya tetap pickable.
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                // Aplikasi perangkat, dashboard/peta, dan terminal
                // dibuka dari monitor meja NOC/IT, bukan tombol HUD.
                row.spawn(theme::button_i18n(UiAction::ShiftPause, "hud.pause", 100.0));
            });

            // FPS kecil di pojok kanan atas, di bawah tombol Jeda.
            // Mulai tersembunyi; refresh_fps menampilkannya hanya
            // saat shift berjalan dan pengaturan FPS aktif.
            root.spawn((
                Text::new("FPS --"),
                FpsText,
                theme::font(12.0),
                TextColor(theme::TEXT_DIM),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(18),
                    top: px(64),
                    padding: UiRect::axes(px(8), px(3)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(mix(theme::PANEL, 0.82)),
                BorderColor::all(theme::BUTTON_BORDER),
                Pickable::IGNORE,
            ));

            // Crosshair.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    top: percent(50),
                    width: px(6),
                    height: px(6),
                    margin: UiRect::all(px(-3)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.95, 1.0, 1.0, 0.85)),
                Pickable::IGNORE,
            ));

            // Toast di tengah atas.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    top: px(14),
                    margin: UiRect::left(px(-120)),
                    width: px(240),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![(
                    Text::new(""),
                    HudField::Toast,
                    theme::font(14.0),
                    TextColor(theme::OK)
                )],
            ));

            // Prompt = tombol sentuh besar kanan bawah (mobile-first).
            // Labelnya nama perangkat, tampil hanya saat target dekat;
            // tidak ada teks keyboard di HUD. Desktop tetap bisa E.
            root.spawn((
                bevy::ui_widgets::Button,
                bevy::picking::hover::Hovered::default(),
                theme::UiButton {
                    action: UiAction::Interact,
                },
                theme::ButtonKind::Primary,
                InteractButton,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(theme::SAFE_INSET + 8.0),
                    bottom: px(theme::SAFE_INSET + 12.0),
                    width: px(280),
                    min_height: px(64),
                    padding: UiRect::axes(px(theme::SPACE_LG), px(theme::SPACE_SM)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(theme::PRIMARY_BG),
                BorderColor::all(theme::PRIMARY_BG),
                children![(
                    HudField::Prompt,
                    Text::new(""),
                    theme::font(19.0),
                    TextColor(theme::PRIMARY_TEXT),
                )],
            ));

            // Joystick kiri bawah.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(64),
                    bottom: px(52),
                    width: px(140),
                    height: px(140),
                    border_radius: BorderRadius::all(px(70)),
                    border: UiRect::all(px(2)),
                    ..default()
                },
                BackgroundColor(theme::OVERLAY),
                BorderColor::all(theme::BUTTON_BORDER),
                Pickable::IGNORE,
                JoystickBase,
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(106),
                    bottom: px(94),
                    width: px(56),
                    height: px(56),
                    border_radius: BorderRadius::all(px(28)),
                    ..default()
                },
                BackgroundColor(theme::PRIMARY_BG),
                Pickable::IGNORE,
                JoystickKnob,
            ));
        });
}

/// Perbarui semua teks HUD tiap frame.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn refresh_hud(
    locale: Res<Locale>,
    game: Res<ActiveGame>,
    clock: Res<ShiftClock>,
    incident: Res<ActiveIncident>,
    plan: Res<DailyPlan>,
    live: Res<LiveNetwork>,
    mut cache: Local<Option<(u64, String)>>,
    interaction: Res<InteractionState>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    overlay: Res<ActiveOverlay>,
    mut toast: ResMut<Toast>,
    time: Res<Time>,
    mut roots: Query<
        &mut Node,
        (
            With<HudUi>,
            Without<JoystickKnob>,
            Without<JoystickBase>,
            Without<InteractButton>,
        ),
    >,
    mut interact_buttons: Query<&mut Node, With<InteractButton>>,
    mut texts: Query<(&HudField, &mut Text)>,
) {
    if *state.get() != GameState::Shift {
        return;
    }
    toast.remaining = (toast.remaining - time.delta_secs()).max(0.0);

    let show = matches!(*phase.get(), ShiftPhase::Working | ShiftPhase::Paused);
    for mut node in &mut roots {
        let target = if show { Display::Flex } else { Display::None };
        if node.display != target {
            node.display = target;
        }
    }
    if !show {
        return;
    }
    // Tombol Interaksi hanya saat perangkat dalam jangkauan dan
    // tidak ada overlay; diperbarui sebelum cache teks.
    let interact_visible = *phase.get() == ShiftPhase::Working
        && interaction.target.is_some()
        && *overlay == ActiveOverlay::None;
    for mut node in &mut interact_buttons {
        let target = if interact_visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != target {
            node.display = target;
        }
    }

    // Event-driven HUD (skill game-ui-ux + syarat ringan): teks hanya
    // dibangun ulang saat nilai yang tampil berubah (jam/SLA per detik,
    // XP/reputasi/uang/task saat berubah), bukan tiap frame. Ini memangkas
    // alokasi String per frame di HP kentang.
    let signature = {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        };
        mix(u64::from(clock.game_minute()));
        mix(clock.remaining().ceil() as u64);
        mix(u64::from(clock.night));
        mix(u64::from(game.data.day));
        mix(u64::from(game.data.xp));
        mix(game.data.reputation as u64);
        mix(u64::from(game.data.money));
        mix(incident.sla_remaining.ceil() as u64);
        mix(incident.status as u64);
        mix(u64::from(plan.done));
        mix(u64::from(plan.total()));
        mix(live.revision);
        mix(interaction.target.map_or(0, |t| t as u64 + 1));
        mix(u64::from(*overlay == ActiveOverlay::None));
        mix(if toast.remaining > 0.0 { 1 } else { 0 });
        h
    };
    let cache_key = format!(
        "{}|{:?}|{}",
        locale.lang.code(),
        incident.definition_id,
        toast.message
    );
    if let Some((old_sig, old_key)) = &*cache
        && *old_sig == signature
        && *old_key == cache_key
    {
        return;
    }
    *cache = Some((signature, cache_key));

    let data = &game.data;
    let day_line = locale.t_params("hud.day", &[("day", data.day.to_string())]);
    let time_line = locale.t_params(
        "hud.time",
        &[
            ("time", format_game_time(&clock)),
            ("remain", format_remaining(clock.remaining())),
        ],
    );
    let rank_name = locale.t(&format!("rank.{}", data.rank));
    // Kepala tidak berhenti di "MAX": targetnya tingkat penguasaan
    // berikutnya tiap 15.000 XP (kegiatan akhir tetap punya tujuan).
    let next_xp = next_promotion_xp(&data.rank)
        .or_else(|| next_kepala_tier_xp(&data.rank, data.xp))
        .map(|v| v.to_string())
        .unwrap_or_else(|| "MAX".to_string());
    let rank_line = locale.t_params(
        "hud.rank",
        &[
            ("rank", rank_name),
            ("xp", data.xp.to_string()),
            ("next", next_xp),
        ],
    );
    let rep_line = locale.t_params("hud.reputation", &[("value", data.reputation.to_string())]);
    let money_line = locale.t_params("hud.money", &[("money", format_rupiah(data.money))]);
    let live_line = if live.customers.is_empty() {
        String::new()
    } else {
        live.hud_summary(&locale)
    };

    let progress = locale.t_params(
        "hud.task_progress",
        &[
            ("done", plan.done.to_string()),
            ("total", plan.total().to_string()),
        ],
    );
    let alert_line = match incident.status {
        IncidentStatus::Active => {
            let (title, summary) = match incident.definition() {
                Some(def) => (locale.t(&def.title_key()), locale.t(&def.summary_key())),
                None => (locale.t("hud.alert_label"), String::new()),
            };
            let hint = incident
                .action
                .map(|action| locale.t(action.hint_key()))
                .unwrap_or_default();
            // Jalur kantor: alert adalah tiket teks karyawan (tanpa NPC).
            let vars = incident
                .variables
                .as_ref()
                .map(|v| {
                    if data.path == crate::save::model::CareerPath::OfficeIt {
                        format!(
                            "{} - {} - VLAN {}",
                            locale.t_params(
                                "hud.ticket_from",
                                &[("sender", v.customer.clone()), ("room", v.tower.clone())],
                            ),
                            v.subnet,
                            v.vlan
                        )
                    } else {
                        format!("{} - {} - VLAN {}", v.customer, v.subnet, v.vlan)
                    }
                })
                .unwrap_or_default();
            format!(
                "{} | {} - {}\n{}\n{}\n{} - {}",
                progress,
                locale.t("hud.alert_label"),
                title,
                summary,
                vars,
                hint,
                locale.t_params(
                    "hud.alert_sla",
                    &[(
                        "time",
                        crate::incidents::format_mmss(incident.sla_remaining)
                    )]
                )
            )
        }
        IncidentStatus::Resolved | IncidentStatus::Failed | IncidentStatus::Inactive => {
            match plan.next_pending() {
                Some(next) => format!(
                    "{} | {}",
                    progress,
                    locale.t_params(
                        "hud.task_waiting",
                        &[(
                            "time",
                            crate::shift::clock::format_game_time(&ShiftClock {
                                elapsed: next.spawn_at_secs,
                                night: plan.night,
                            })
                        )]
                    )
                ),
                None => format!("{} | {}", progress, locale.t("hud.alert_none")),
            }
        }
    };

    // Label tombol sentuh: "Interaksi - Periksa Rack Server".
    // Mobile-first, tanpa instruksi keyboard di platform mana pun.
    let prompt_line = match interaction.target {
        Some(target) if *overlay == ActiveOverlay::None => format!(
            "{} - {}",
            locale.t("hud.interact"),
            locale.t(target.prompt_key())
        ),
        _ => String::new(),
    };

    let toast_line = if toast.remaining > 0.0 {
        toast.message.clone()
    } else {
        String::new()
    };

    for (field, mut text) in &mut texts {
        let value = match field {
            HudField::Day => &day_line,
            HudField::Time => &time_line,
            HudField::Rank => &rank_line,
            HudField::Rep => &rep_line,
            HudField::Money => &money_line,
            HudField::Live => &live_line,
            HudField::Alert => &alert_line,
            HudField::Prompt => &prompt_line,
            HudField::Toast => &toast_line,
        };
        if text.as_str() != value.as_str() {
            **text = value.clone();
        }
    }
}

/// Perbarui label FPS sekali per detik saat shift berjalan/jeda dan
/// pengaturan FPS aktif; selain itu label disembunyikan. Query-nya
/// satu node kecil dan teks hanya ditulis saat angka berubah.
pub fn refresh_fps(
    settings: Res<Settings>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    time: Res<Time>,
    mut meter: Local<FpsMeter>,
    mut was_visible: Local<bool>,
    mut labels: Query<(&mut Node, &mut Text), With<FpsText>>,
) {
    let visible = settings.show_fps
        && *state.get() == GameState::Shift
        && matches!(*phase.get(), ShiftPhase::Working | ShiftPhase::Paused);
    if !visible {
        meter.reset();
        *was_visible = false;
        for (mut node, _) in &mut labels {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
        return;
    }
    if !*was_visible {
        meter.reset();
        *was_visible = true;
        for (_, mut text) in &mut labels {
            if text.as_str() != "FPS --" {
                **text = "FPS --".to_string();
            }
        }
    }
    for (mut node, _) in &mut labels {
        if node.display != Display::Flex {
            node.display = Display::Flex;
        }
    }
    if let Some(fps) = meter.observe(time.delta_secs()) {
        let value = format!("FPS {fps}");
        for (_, mut text) in &mut labels {
            if text.as_str() != value {
                **text = value.clone();
            }
        }
    }
}

/// Perbarui tampilan joystick dari state sentuh.
pub fn refresh_joystick(
    touch: Res<TouchControls>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut base: Query<&mut Node, (With<JoystickBase>, Without<JoystickKnob>)>,
    mut knob: Query<&mut Node, (With<JoystickKnob>, Without<JoystickBase>)>,
) {
    let visible =
        *state.get() == GameState::Shift && *phase.get() == ShiftPhase::Working && touch.used_touch;
    for mut node in &mut base {
        let target = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != target {
            node.display = target;
        }
    }
    for mut node in &mut knob {
        let target = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != target {
            node.display = target;
        }
        let left = px(106.0 + touch.knob.x * 42.0);
        let bottom = px(94.0 - touch.knob.y * 42.0);
        if node.left != left {
            node.left = left;
        }
        if node.bottom != bottom {
            node.bottom = bottom;
        }
    }
}
