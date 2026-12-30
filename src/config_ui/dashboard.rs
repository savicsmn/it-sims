//! Peta & dashboard jaringan ringkas untuk Milestone 1.

use bevy::prelude::*;

use crate::devices::led::NetworkStatus;
use crate::i18n::Locale;
use crate::incidents::{ActiveIncident, IncidentStatus};
use crate::network::model::RouterConfig;
use crate::network::simulate::simulate_client;
use crate::ui::actions::UiAction;
use crate::ui::theme::{self, ModalUi};

fn node_box(
    locale: &Locale,
    name_key: &'static str,
    status_key: &'static str,
    ok: bool,
) -> impl Bundle {
    let color = if ok { theme::OK } else { theme::DANGER };
    (
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(4),
            padding: UiRect::axes(px(4), px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(theme::PANEL_LIGHT),
        BorderColor::all(color),
        children![
            (
                Text::new(locale.t(name_key)),
                theme::font(13.0),
                TextColor(theme::TEXT),
            ),
            (
                Text::new(locale.t(status_key)),
                theme::font(12.0),
                TextColor(color)
            ),
        ],
    )
}

/// Bangun overlay peta/dashboard. Dipanggil saat overlay berpindah ke Map.
pub fn spawn_dashboard_ui(
    commands: &mut Commands,
    locale: &Locale,
    router: &RouterConfig,
    incident: &ActiveIncident,
    status: &NetworkStatus,
) -> Entity {
    let sim = simulate_client(router);
    let healthy = *status == NetworkStatus::Healthy && sim.web_ok;
    let dns_ok = sim.ping_dns_ok;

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
            BackgroundColor(Color::srgba(0.0, 0.01, 0.02, 0.8)),
            ModalUi,
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                Node {
                    width: percent(96),
                    height: percent(94),
                    max_width: px(1100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    padding: UiRect::all(px(16)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::BUTTON_BORDER),
            ))
            .with_children(|panel| {
                // Header.
                panel
                    .spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|header| {
                        header.spawn((
                            Text::new(locale.t("dashboard.title")),
                            theme::font(22.0),
                            TextColor(theme::TEXT),
                        ));
                        header.spawn(theme::button_i18n(
                            UiAction::CloseOverlay,
                            "dashboard.close",
                            110.0,
                        ));
                    });

                // Baris node jaringan.
                panel
                    .spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        column_gap: px(6),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(node_box(
                            locale,
                            "dashboard.node_internet",
                            "dashboard.status_up",
                            true,
                        ));
                        row.spawn(node_box(
                            locale,
                            "dashboard.node_router",
                            "dashboard.status_up",
                            true,
                        ));
                        row.spawn(node_box(
                            locale,
                            "dashboard.node_switch",
                            "dashboard.status_up",
                            true,
                        ));
                        row.spawn(node_box(
                            locale,
                            "dashboard.node_olt",
                            "dashboard.status_up",
                            true,
                        ));
                        row.spawn(node_box(
                            locale,
                            "dashboard.node_ap",
                            "dashboard.status_up",
                            true,
                        ));
                        row.spawn(node_box(
                            locale,
                            "dashboard.node_dns",
                            if dns_ok {
                                "dashboard.status_up"
                            } else {
                                "dashboard.status_warn"
                            },
                            dns_ok,
                        ));
                        row.spawn(node_box(
                            locale,
                            "dashboard.node_client",
                            if healthy {
                                "dashboard.status_up"
                            } else {
                                "dashboard.status_warn"
                            },
                            healthy,
                        ));
                    });

                // Info config router.
                panel.spawn((
                    Text::new(locale.t("dashboard.config_title")),
                    theme::font(15.0),
                    TextColor(theme::ACCENT),
                ));
                let info = format!(
                    "{}\n{}\n{}\n{}",
                    locale.t_params("dashboard.lan", &[("lan", router.lan.to_string())]),
                    locale.t_params("dashboard.dns", &[("dns", router.dns.to_string())]),
                    locale.t_params(
                        "dashboard.gateway",
                        &[("gateway", router.gateway.to_string())]
                    ),
                    locale.t(if dns_ok {
                        "dashboard.dns_status_ok"
                    } else {
                        "dashboard.dns_status_warn"
                    }),
                );
                panel.spawn((Text::new(info), theme::font(14.0), TextColor(theme::TEXT)));

                // Alert aktif.
                panel.spawn((
                    Text::new(locale.t("dashboard.alert_title")),
                    theme::font(15.0),
                    TextColor(theme::ACCENT_WARM),
                ));
                let alert_text = match incident.status {
                    IncidentStatus::Active => format!(
                        "{} - {}\n{}",
                        locale.t("incident.dns.title"),
                        locale.t("incident.dns.summary"),
                        locale.t_params(
                            "hud.alert_sla",
                            &[(
                                "time",
                                crate::incidents::format_mmss(incident.sla_remaining)
                            )]
                        )
                    ),
                    IncidentStatus::Resolved => locale.t("hud.alert_resolved"),
                    IncidentStatus::Failed => locale.t("hud.alert_failed"),
                    IncidentStatus::Inactive => locale.t("dashboard.no_alert"),
                };
                panel.spawn((
                    Text::new(alert_text),
                    theme::font(14.0),
                    TextColor(theme::TEXT_DIM),
                ));
            });
    });
    root
}
