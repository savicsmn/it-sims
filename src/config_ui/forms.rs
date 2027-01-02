//! Form config bebas router tepi: IP LAN CIDR dan DNS server.
//!
//! Validasi sepenuhnya memakai logika `network/` (bukan cocok string). Pemain
//! bebas mengisi IP LAN dan DNS apa pun selama format dan rutenya logis.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::devices::led::NetworkStatus;
use crate::i18n::{I18nText, Locale};
use crate::incidents::{ActiveIncident, DailyPlan, TaskAction};
use crate::network::explain::explain_issue;
use crate::network::model::{RouterConfig, UPSTREAM_GATEWAY};
use crate::network::simulate::{DnsSimulation, test_router_form};
use crate::network::validate::{ValidationIssue, validate_router_form};
use crate::save::ActiveGame;
use crate::save::storage::DataDir;
use crate::shift::{ShiftTally, try_resolve_with_action};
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
    mut plan: ResMut<DailyPlan>,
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
                    // Config bebas yang valid menyelesaikan task config aktif
                    // (DNS/VLAN/IP/gateway/DHCP/QoS/channel), dinilai logika
                    // simulasi, bukan pencocokan jawaban template.
                    let resolved = simulation.success()
                        && try_resolve_with_action(
                            TaskAction::Config,
                            &mut game,
                            &mut incident,
                            &mut status,
                            &mut tally,
                            &mut plan,
                            &dir,
                        ) > 0;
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
            BackgroundColor(theme::OVERLAY),
            // Di atas HUD/dialog fase, setara monitor perangkat.
            GlobalZIndex(40),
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
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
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
                        theme::spawn_status_row(
                            left,
                            theme::ACCENT,
                            "config.title",
                            20.0,
                            theme::TEXT,
                        );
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
                                border_radius: BorderRadius::all(px(theme::RADIUS)),
                                ..default()
                            },
                            BackgroundColor(theme::PANEL_LIGHT),
                            BorderColor::all(theme::BUTTON_BORDER),
                        ))
                        .with_children(|field| {
                            field.spawn((
                                Text::new(""),
                                I18nText::new("config.lan_label"),
                                theme::font(12.0),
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
                                border_radius: BorderRadius::all(px(theme::RADIUS)),
                                ..default()
                            },
                            BackgroundColor(theme::PANEL_LIGHT),
                            BorderColor::all(theme::BUTTON_BORDER),
                        ))
                        .with_children(|field| {
                            field.spawn((
                                Text::new(""),
                                I18nText::new("config.dns_label"),
                                theme::font(12.0),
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
                            theme::font(12.0),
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

// ============================================================================
// Form config multi-perangkat (Milestone 2 — SPESIFIKASI-AI.md Bagian 11)
// ============================================================================

/// Form config bebas untuk seluruh perangkat pada `NetworkState`.
#[derive(Debug, Clone, Default)]
pub struct DeviceConfigForm {
    pub node_id: String,
    pub iface_name: String,
    pub ip_cidr: String,
    pub gateway: String,
    pub dns: String,
    pub vlan: String,
    pub mode_trunk: bool,
    pub allowed_vlans: String,
    pub dhcp_start: String,
    pub dhcp_end: String,
    pub nat: bool,
    pub route_dst: String,
    pub route_next_hop: String,
    pub qos_guaranteed_mbps: String,
    pub ap_ssid: String,
    pub ap_channel: String,
    pub ap_power_dbm: String,
    pub pon_max_attenuation_db: String,
}

impl DeviceConfigForm {
    /// Muat nilai saat ini dari node & interface tertentu di `NetworkState`.
    pub fn load_from(
        state: &crate::network::model::NetworkState,
        node_id: &str,
        iface_name: &str,
    ) -> Option<Self> {
        let node = state.node(node_id)?;
        let iface = node.interface(iface_name)?;
        Some(Self {
            node_id: node_id.to_string(),
            iface_name: iface_name.to_string(),
            ip_cidr: iface.ip.map_or_else(String::new, |c| c.to_string()),
            gateway: iface.gateway.map_or_else(String::new, |g| g.to_string()),
            dns: iface
                .dns
                .first()
                .map_or_else(String::new, |d| d.to_string()),
            vlan: iface.vlan.to_string(),
            mode_trunk: iface.mode == crate::network::model::PortMode::Trunk,
            allowed_vlans: iface
                .allowed_vlans
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(","),
            dhcp_start: iface
                .dhcp_pool
                .as_ref()
                .map_or_else(String::new, |p| p.start.to_string()),
            dhcp_end: iface
                .dhcp_pool
                .as_ref()
                .map_or_else(String::new, |p| p.end.to_string()),
            nat: iface.nat,
            route_dst: iface
                .routes
                .first()
                .map_or_else(String::new, |r| r.destination.to_string()),
            route_next_hop: iface
                .routes
                .first()
                .map_or_else(String::new, |r| r.next_hop.to_string()),
            qos_guaranteed_mbps: iface
                .qos
                .first()
                .map_or_else(String::new, |q| q.guaranteed_mbps.to_string()),
            ap_ssid: iface
                .ap
                .as_ref()
                .map_or_else(String::new, |a| a.ssid.clone()),
            ap_channel: iface
                .ap
                .as_ref()
                .map_or_else(String::new, |a| a.channel.to_string()),
            ap_power_dbm: iface
                .ap
                .as_ref()
                .map_or_else(String::new, |a| a.power_dbm.to_string()),
            pon_max_attenuation_db: iface
                .pon_profile
                .as_ref()
                .map_or_else(String::new, |p| format!("{:.1}", p.max_attenuation_db)),
        })
    }

    /// Terapkan isian form ke salinan `NetworkState` dan jalankan seluruh
    /// 15 aturan validasi. Perubahan hanya dikomit jika valid.
    pub fn apply_to(
        &self,
        state: &mut crate::network::model::NetworkState,
    ) -> Result<(), Vec<ValidationIssue>> {
        use std::net::Ipv4Addr;
        use std::str::FromStr;

        use crate::network::model::{DhcpPool, Ipv4Cidr, PortMode, StaticRoute};
        use crate::network::validate::{ValidationCode, validate_network};

        let mut candidate = state.clone();
        let mut parse_issues = Vec::new();

        let Some(node) = candidate.node_mut(&self.node_id) else {
            return Err(vec![
                ValidationIssue::new(ValidationCode::IpFormat, "node").for_node(&self.node_id),
            ]);
        };
        let Some(iface) = node.interface_mut(&self.iface_name) else {
            return Err(vec![
                ValidationIssue::new(ValidationCode::IpFormat, "iface").for_node(&self.node_id),
            ]);
        };

        if !self.ip_cidr.trim().is_empty() {
            match Ipv4Cidr::from_str(self.ip_cidr.trim()) {
                Ok(cidr) => iface.ip = Some(cidr),
                Err(_) => parse_issues.push(
                    ValidationIssue::new(ValidationCode::IpFormat, "ip")
                        .for_node(&self.node_id)
                        .with_param("value", self.ip_cidr.trim()),
                ),
            }
        }
        if !self.gateway.trim().is_empty() {
            match Ipv4Addr::from_str(self.gateway.trim()) {
                Ok(gw) => iface.gateway = Some(gw),
                Err(_) => parse_issues.push(
                    ValidationIssue::new(ValidationCode::IpFormat, "gateway")
                        .for_node(&self.node_id)
                        .with_param("value", self.gateway.trim()),
                ),
            }
        }
        if !self.dns.trim().is_empty() {
            match Ipv4Addr::from_str(self.dns.trim()) {
                Ok(dns) => iface.dns = vec![dns],
                Err(_) => parse_issues.push(
                    ValidationIssue::new(ValidationCode::IpFormat, "dns")
                        .for_node(&self.node_id)
                        .with_param("value", self.dns.trim()),
                ),
            }
        }
        if !self.vlan.trim().is_empty() {
            match self.vlan.trim().parse::<u16>() {
                Ok(vlan) if (1..=4094).contains(&vlan) => iface.vlan = vlan,
                _ => parse_issues.push(
                    ValidationIssue::new(ValidationCode::VlanMatch, "vlan")
                        .for_node(&self.node_id)
                        .with_param("value", self.vlan.trim()),
                ),
            }
        }
        iface.mode = if self.mode_trunk {
            PortMode::Trunk
        } else {
            PortMode::Access
        };
        if !self.allowed_vlans.trim().is_empty() {
            let mut allowed = Vec::new();
            for part in self.allowed_vlans.split(',') {
                match part.trim().parse::<u16>() {
                    Ok(vlan) if (1..=4094).contains(&vlan) => allowed.push(vlan),
                    _ => parse_issues.push(
                        ValidationIssue::new(ValidationCode::VlanMatch, "allowed_vlans")
                            .for_node(&self.node_id)
                            .with_param("value", part.trim()),
                    ),
                }
            }
            iface.allowed_vlans = allowed;
        }
        if !self.dhcp_start.trim().is_empty()
            && !self.dhcp_end.trim().is_empty()
            && let (Ok(start), Ok(end)) = (
                Ipv4Addr::from_str(self.dhcp_start.trim()),
                Ipv4Addr::from_str(self.dhcp_end.trim()),
            )
        {
            let static_ips = iface
                .dhcp_pool
                .as_ref()
                .map_or_else(Vec::new, |p| p.static_ips.clone());
            iface.dhcp_pool = Some(DhcpPool {
                start,
                end,
                static_ips,
            });
        }
        iface.nat = self.nat;
        if !self.route_dst.trim().is_empty()
            && !self.route_next_hop.trim().is_empty()
            && let (Ok(dst), Ok(nh)) = (
                Ipv4Cidr::from_str(self.route_dst.trim()),
                Ipv4Addr::from_str(self.route_next_hop.trim()),
            )
        {
            iface.routes = vec![StaticRoute {
                destination: dst,
                next_hop: nh,
            }];
        }
        if !self.qos_guaranteed_mbps.trim().is_empty() {
            match self.qos_guaranteed_mbps.trim().parse::<u32>() {
                Ok(mbps) => {
                    if let Some(first) = iface.qos.first_mut() {
                        first.guaranteed_mbps = mbps;
                    }
                }
                Err(_) => parse_issues.push(
                    ValidationIssue::new(ValidationCode::QosLimit, "qos")
                        .for_node(&self.node_id)
                        .with_param("value", self.qos_guaranteed_mbps.trim()),
                ),
            }
        }
        if let Some(ap) = iface.ap.as_mut() {
            if !self.ap_ssid.trim().is_empty() {
                ap.ssid = self.ap_ssid.trim().to_string();
            }
            if !self.ap_channel.trim().is_empty() {
                match self.ap_channel.trim().parse::<u8>() {
                    Ok(ch) if (1..=14).contains(&ch) => ap.channel = ch,
                    _ => parse_issues.push(
                        ValidationIssue::new(ValidationCode::ApChannel, "ap_channel")
                            .for_node(&self.node_id)
                            .with_param("value", self.ap_channel.trim()),
                    ),
                }
            }
            if !self.ap_power_dbm.trim().is_empty() {
                match self.ap_power_dbm.trim().parse::<u8>() {
                    Ok(pwr) if pwr <= 30 => ap.power_dbm = pwr,
                    _ => parse_issues.push(
                        ValidationIssue::new(ValidationCode::ApChannel, "ap_power")
                            .for_node(&self.node_id)
                            .with_param("value", self.ap_power_dbm.trim()),
                    ),
                }
            }
        }
        if !self.pon_max_attenuation_db.trim().is_empty() {
            match self.pon_max_attenuation_db.trim().parse::<f32>() {
                Ok(db) if (0.0..=60.0).contains(&db) => {
                    if let Some(pon) = iface.pon_profile.as_mut() {
                        pon.max_attenuation_db = db;
                    }
                }
                _ => parse_issues.push(
                    ValidationIssue::new(ValidationCode::FiberAttenuation, "pon")
                        .for_node(&self.node_id)
                        .with_param("value", self.pon_max_attenuation_db.trim()),
                ),
            }
        }

        if !parse_issues.is_empty() {
            return Err(parse_issues);
        }
        let issues = validate_network(&candidate);
        if issues.is_empty() {
            *state = candidate;
            Ok(())
        } else {
            Err(issues)
        }
    }
}
