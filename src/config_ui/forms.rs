//! Form config bebas router tepi: IP LAN CIDR dan DNS server.
//!
//! Validasi sepenuhnya memakai logika `network/` (bukan cocok string). Pemain
//! bebas mengisi IP LAN dan DNS apa pun selama format dan rutenya logis.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::devices::led::NetworkStatus;
use crate::i18n::{I18nText, Locale};
use crate::incidents::ActiveIncident;
use crate::network::explain::explain_issue;
use crate::network::model::{RouterConfig, UPSTREAM_GATEWAY};
use crate::network::simulate::{DnsSimulation, test_router_form};
use crate::network::validate::{ValidationIssue, validate_router_form};
use crate::save::ActiveGame;
use crate::save::storage::DataDir;
use crate::shift::{ShiftTally, apply_incident_resolved};
use crate::states::ActiveOverlay;
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::theme::{self, ModalUi};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FormField {
    #[default]
    Lan,
    Dns,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackEntry {
    pub text: String,
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormFeedback {
    pub header_key: &'static str,
    pub entries: Vec<FeedbackEntry>,
}

/// State isian form router yang sedang terbuka.
#[derive(Resource, Debug, Default, Clone)]
pub struct RouterForm {
    pub lan: String,
    pub dns: String,
    pub focus: FormField,
    pub applied: bool,
    pub feedback: Option<FormFeedback>,
}

impl RouterForm {
    /// Isi form dari config router saat ini.
    pub fn open(&mut self, router: &RouterConfig) {
        self.lan = router.lan.to_string();
        self.dns = router.dns.to_string();
        self.focus = FormField::Lan;
        self.applied = false;
        self.feedback = None;
    }

    fn focused_mut(&mut self) -> &mut String {
        match self.focus {
            FormField::Lan => &mut self.lan,
            FormField::Dns => &mut self.dns,
        }
    }

    fn push_char(&mut self, ch: char) {
        let allowed = match self.focus {
            FormField::Lan => ch.is_ascii_digit() || ch == '.' || ch == '/',
            FormField::Dns => ch.is_ascii_digit() || ch == '.',
        };
        if allowed {
            let field = self.focused_mut();
            if field.len() < 20 {
                field.push(ch);
            }
        }
    }
}

#[derive(Component)]
pub struct FormLanText;
#[derive(Component)]
pub struct FormDnsText;
#[derive(Component)]
pub struct FormFieldBox(pub FormField);
#[derive(Component)]
pub struct FormFeedbackTitle;
#[derive(Component)]
pub struct FormFeedbackBody;

fn issue_entries(locale: &Locale, issues: &[ValidationIssue]) -> Vec<FeedbackEntry> {
    let mut entries = Vec::new();
    for issue in issues {
        let ex = explain_issue(issue);
        let title = locale.t(ex.title_key);
        let body = locale.t_params(ex.body_key, &ex.params);
        let fix = locale.t_params(ex.fix_key, &ex.params);
        entries.push(FeedbackEntry {
            text: format!("{title}\n{body}\n{fix}"),
            ok: false,
        });
    }
    entries
}

fn simulation_entries(locale: &Locale, sim: &DnsSimulation, dns: &str) -> Vec<FeedbackEntry> {
    let gw = UPSTREAM_GATEWAY.to_string();
    let mut entries = Vec::new();
    let mut line = |key: &'static str, param: (&str, String), ok: bool| {
        entries.push(FeedbackEntry {
            text: locale.t_params(key, &[param]),
            ok,
        });
    };
    line(
        if sim.ping_gateway_ok {
            "sim.ping_gateway.ok"
        } else {
            "sim.ping_gateway.fail"
        },
        ("ip", gw),
        sim.ping_gateway_ok,
    );
    line(
        if sim.ping_dns_ok {
            "sim.ping_dns.ok"
        } else {
            "sim.ping_dns.fail"
        },
        ("ip", dns.to_string()),
        sim.ping_dns_ok,
    );
    if let Some(ip) = sim.resolved_ip {
        line("sim.resolve.ok", ("ip", ip.to_string()), true);
    } else {
        entries.push(FeedbackEntry {
            text: locale.t("sim.resolve.fail"),
            ok: false,
        });
    }
    entries.push(FeedbackEntry {
        text: locale.t(if sim.web_ok {
            "sim.web.ok"
        } else {
            "sim.web.fail"
        }),
        ok: sim.web_ok,
    });
    entries
}

/// Proses aksi tombol form router (keypad, uji, terapkan).
#[allow(clippy::too_many_arguments)]
pub fn handle_form_actions(
    mut pending: ResMut<PendingAction>,
    overlay: Res<ActiveOverlay>,
    mut form: ResMut<RouterForm>,
    mut router: ResMut<RouterConfig>,
    mut incident: ResMut<ActiveIncident>,
    mut status: ResMut<NetworkStatus>,
    mut game: ResMut<ActiveGame>,
    dir: Res<DataDir>,
    mut tally: ResMut<ShiftTally>,
    locale: Res<Locale>,
) {
    let actions = pending.take_where(|action| {
        matches!(
            action,
            UiAction::FormFocusLan
                | UiAction::FormFocusDns
                | UiAction::FormKey(_)
                | UiAction::FormClear
                | UiAction::FormBackspace
                | UiAction::FormTest
                | UiAction::FormApply
        )
    });
    if actions.is_empty() {
        return;
    }
    if *overlay != ActiveOverlay::RouterConfig {
        return;
    }
    for action in actions {
        match action {
            UiAction::FormFocusLan => form.focus = FormField::Lan,
            UiAction::FormFocusDns => form.focus = FormField::Dns,
            UiAction::FormKey(ch) => form.push_char(ch),
            UiAction::FormClear => form.focused_mut().clear(),
            UiAction::FormBackspace => {
                form.focused_mut().pop();
            }
            UiAction::FormTest => {
                form.applied = false;
                let feedback = match test_router_form(&form.lan, &form.dns) {
                    Ok(sim) => FormFeedback {
                        header_key: "config.test_header",
                        entries: simulation_entries(&locale, &sim, form.dns.trim()),
                    },
                    Err(issues) => FormFeedback {
                        header_key: "config.feedback_header",
                        entries: issue_entries(&locale, &issues),
                    },
                };
                form.feedback = Some(feedback);
            }
            UiAction::FormApply => match validate_router_form(&form.lan, &form.dns) {
                Ok(new_config) => {
                    let simulation = crate::network::simulate::simulate_client(&new_config);
                    *router = new_config;
                    let mut entries = simulation_entries(&locale, &simulation, form.dns.trim());
                    let resolved = if simulation.success() {
                        apply_incident_resolved(
                            &mut game,
                            &mut incident,
                            &mut status,
                            &mut tally,
                            &dir,
                        )
                    } else {
                        false
                    };
                    if resolved || incident.is_resolved() {
                        form.applied = true;
                        entries.insert(
                            0,
                            FeedbackEntry {
                                text: locale.t("config.applied_ok"),
                                ok: true,
                            },
                        );
                    }
                    form.feedback = Some(FormFeedback {
                        header_key: "config.feedback_header",
                        entries,
                    });
                }
                Err(issues) => {
                    form.applied = false;
                    form.feedback = Some(FormFeedback {
                        header_key: "config.feedback_header",
                        entries: issue_entries(&locale, &issues),
                    });
                }
            },
            _ => {}
        }
    }
}

/// Bangun UI overlay form router. Dipanggil saat overlay berpindah ke form.
pub fn spawn_form_ui(commands: &mut Commands) -> Entity {
    let root = commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(10)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.01, 0.02, 0.78)),
            ModalUi,
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                Node {
                    width: percent(96),
                    height: percent(96),
                    max_width: px(1100),
                    flex_direction: FlexDirection::Row,
                    column_gap: px(12),
                    padding: UiRect::all(px(14)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(10)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::BUTTON_BORDER),
            ))
            .with_children(|panel| {
                // Kolom kiri: judul, field, keypad, tombol aksi.
                panel
                    .spawn((Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        ..default()
                    },))
                    .with_children(|left| {
                        left.spawn((
                            Text::new(""),
                            I18nText::new("config.title"),
                            theme::font(20.0),
                            TextColor(theme::TEXT),
                        ));
                        left.spawn((
                            Text::new(""),
                            I18nText::new("config.device"),
                            theme::font(12.0),
                            TextColor(theme::TEXT_DIM),
                        ));

                        // Field LAN.
                        left.spawn((
                            Button,
                            Hovered::default(),
                            crate::ui::theme::UiButton {
                                action: UiAction::FormFocusLan,
                            },
                            FormFieldBox(FormField::Lan),
                            Node {
                                width: percent(100),
                                min_height: px(44),
                                padding: UiRect::axes(px(10), px(6)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(px(2)),
                                border_radius: BorderRadius::all(px(6)),
                                ..default()
                            },
                            BackgroundColor(theme::PANEL_LIGHT),
                            BorderColor::all(theme::BUTTON_BORDER),
                        ))
                        .with_children(|field| {
                            field.spawn((
                                Text::new(""),
                                I18nText::new("config.lan_label"),
                                theme::font(11.0),
                                TextColor(theme::TEXT_DIM),
                            ));
                            field.spawn((
                                Text::new(""),
                                FormLanText,
                                theme::font(19.0),
                                TextColor(theme::TEXT),
                            ));
                        });

                        // Field DNS.
                        left.spawn((
                            Button,
                            Hovered::default(),
                            crate::ui::theme::UiButton {
                                action: UiAction::FormFocusDns,
                            },
                            FormFieldBox(FormField::Dns),
                            Node {
                                width: percent(100),
                                min_height: px(44),
                                padding: UiRect::axes(px(10), px(6)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(px(2)),
                                border_radius: BorderRadius::all(px(6)),
                                ..default()
                            },
                            BackgroundColor(theme::PANEL_LIGHT),
                            BorderColor::all(theme::BUTTON_BORDER),
                        ))
                        .with_children(|field| {
                            field.spawn((
                                Text::new(""),
                                I18nText::new("config.dns_label"),
                                theme::font(11.0),
                                TextColor(theme::TEXT_DIM),
                            ));
                            field.spawn((
                                Text::new(""),
                                FormDnsText,
                                theme::font(19.0),
                                TextColor(theme::TEXT),
                            ));
                        });

                        // Keypad 3 kolom.
                        let rows: [[(&str, UiAction); 3]; 4] = [
                            [
                                ("1", UiAction::FormKey('1')),
                                ("2", UiAction::FormKey('2')),
                                ("3", UiAction::FormKey('3')),
                            ],
                            [
                                ("4", UiAction::FormKey('4')),
                                ("5", UiAction::FormKey('5')),
                                ("6", UiAction::FormKey('6')),
                            ],
                            [
                                ("7", UiAction::FormKey('7')),
                                ("8", UiAction::FormKey('8')),
                                ("9", UiAction::FormKey('9')),
                            ],
                            [
                                (".", UiAction::FormKey('.')),
                                ("0", UiAction::FormKey('0')),
                                ("/", UiAction::FormKey('/')),
                            ],
                        ];
                        for row in rows {
                            left.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: px(5),
                                ..default()
                            })
                            .with_children(|r| {
                                for (label, action) in row {
                                    r.spawn(crate::ui::theme::button_keypad(action, label));
                                }
                            });
                        }

                        // Baris aksi: Hapus, Kosongkan, Uji, Terapkan, Tutup.
                        left.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(5),
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: px(5),
                            margin: UiRect::top(px(2)),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(crate::ui::theme::button_i18n(
                                UiAction::FormBackspace,
                                "config.backspace",
                                86.0,
                            ));
                            row.spawn(crate::ui::theme::button_i18n(
                                UiAction::FormClear,
                                "config.clear",
                                90.0,
                            ));
                            row.spawn(crate::ui::theme::button_i18n(
                                UiAction::FormTest,
                                "config.test",
                                70.0,
                            ));
                            row.spawn(crate::ui::theme::button_i18n(
                                UiAction::FormApply,
                                "config.apply",
                                90.0,
                            ));
                            row.spawn(crate::ui::theme::button_i18n(
                                UiAction::CloseOverlay,
                                "config.close",
                                70.0,
                            ));
                        });
                    });

                // Kolom kanan: info jaringan + hasil uji/catatan mentor.
                panel
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(6),
                            padding: UiRect::left(px(10)),
                            border: UiRect::left(px(1)),
                            ..default()
                        },
                        BorderColor::all(theme::BUTTON_BORDER),
                    ))
                    .with_children(|right| {
                        right.spawn((
                            Text::new(""),
                            I18nText::new("config.info_title"),
                            theme::font(14.0),
                            TextColor(theme::ACCENT),
                        ));
                        for key in [
                            "config.info_local_dns",
                            "config.info_public_dns",
                            "config.info_uplink",
                            "config.info_free",
                        ] {
                            right.spawn((
                                Text::new(""),
                                I18nText::new(key),
                                theme::font(12.0),
                                TextColor(theme::TEXT_DIM),
                            ));
                        }
                        right.spawn((
                            Text::new(""),
                            I18nText::new("config.field_hint"),
                            theme::font(11.0),
                            TextColor(theme::TEXT_DIM),
                        ));
                        right.spawn((
                            Text::new(""),
                            FormFeedbackTitle,
                            theme::font(14.0),
                            TextColor(theme::ACCENT_WARM),
                        ));
                        right.spawn((
                            Text::new(""),
                            FormFeedbackBody,
                            theme::font(13.0),
                            TextColor(theme::TEXT),
                            Node {
                                flex_grow: 1.0,
                                ..default()
                            },
                        ));
                    });
            });
    });
    root
}

/// Sistem: perbarui teks field, fokus, dan panel feedback form.
#[allow(clippy::type_complexity)]
pub fn refresh_form_ui(
    form: Res<RouterForm>,
    locale: Res<Locale>,
    mut lan_text: Query<&mut Text, (With<FormLanText>, Without<FormDnsText>)>,
    mut dns_text: Query<&mut Text, (With<FormDnsText>, Without<FormLanText>)>,
    mut boxes: Query<(&FormFieldBox, &mut BorderColor)>,
    mut fb_title: Query<
        &mut Text,
        (
            With<FormFeedbackTitle>,
            Without<FormFeedbackBody>,
            Without<FormLanText>,
            Without<FormDnsText>,
        ),
    >,
    mut fb_body: Query<
        &mut Text,
        (
            With<FormFeedbackBody>,
            Without<FormFeedbackTitle>,
            Without<FormLanText>,
            Without<FormDnsText>,
        ),
    >,
) {
    if !form.is_changed() && !locale.is_changed() {
        return;
    }
    for mut text in &mut lan_text {
        let value = if form.focus == FormField::Lan {
            format!("{}|", form.lan)
        } else {
            form.lan.clone()
        };
        if text.as_str() != value {
            **text = value;
        }
    }
    for mut text in &mut dns_text {
        let value = if form.focus == FormField::Dns {
            format!("{}|", form.dns)
        } else {
            form.dns.clone()
        };
        if text.as_str() != value {
            **text = value;
        }
    }
    for (field, mut border) in &mut boxes {
        let color = if field.0 == form.focus {
            theme::ACCENT
        } else {
            theme::BUTTON_BORDER
        };
        border.set_all(color);
    }
    let (title, body) = match &form.feedback {
        Some(feedback) => {
            let title = locale.t(feedback.header_key);
            let body = feedback
                .entries
                .iter()
                .map(|entry| entry.text.as_str())
                .collect::<Vec<_>>()
                .join("\n\n");
            (title, body)
        }
        None => (
            locale.t("config.feedback_header"),
            locale.t("config.waiting"),
        ),
    };
    for mut text in &mut fb_title {
        if text.as_str() != title {
            **text = title.clone();
        }
    }
    for mut text in &mut fb_body {
        if text.as_str() != body {
            **text = body.clone();
        }
    }
}

/// Untuk tes/UI: mengambil nilai field form yang sedang fokus.
pub fn form_values(form: &RouterForm) -> (&str, &str) {
    (form.lan.as_str(), form.dns.as_str())
}
