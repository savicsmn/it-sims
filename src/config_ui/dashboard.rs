//! Peta & dashboard jaringan hidup (Milestone 2).

use bevy::prelude::*;

use crate::config_ui::map::{build_map_snapshot, link_color, spawn_map_nodes_row};
use crate::devices::led::NetworkStatus;
use crate::i18n::Locale;
use crate::incidents::{ActiveIncident, IncidentStatus};
use crate::live_network::LiveNetwork;
use crate::network::model::{NetworkState, RouterConfig};
use crate::network::simulate::simulate_client;
use crate::network::validate::validate_network;
use crate::ui::actions::UiAction;
use crate::ui::theme::{self, ModalUi};

/// Teks panel pelanggan/tower/cuaca/listrik hidup. Isinya diperbarui
/// di tempat sekali per detik oleh `refresh_live_dashboard`, dashboard
/// tidak dibangun ulang tiap frame/detik agar klik tidak tertelan.
#[derive(Component)]
pub struct LiveDashboardText;

/// Bangun overlay peta & dashboard hidup. Dipanggil saat overlay berpindah ke Map.
pub fn spawn_dashboard_ui(
    commands: &mut Commands,
    locale: &Locale,
    router: &RouterConfig,
    incident: &ActiveIncident,
    status: &NetworkStatus,
    network: &NetworkState,
    live: &LiveNetwork,
) -> Entity {
    let sim = simulate_client(router);
    let healthy = *status == NetworkStatus::Healthy && sim.web_ok;
    let dns_ok = sim.ping_dns_ok;
    let snapshot = build_map_snapshot(network);
    let issues = validate_network(network);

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
                    height: percent(94),
                    max_width: px(1120),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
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
                // Header dengan tombol Terminal dan Tutup.
                panel
                    .spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|header| {
                        header.spawn(theme::led_dot(if healthy {
                            theme::OK
                        } else {
                            theme::DANGER
                        }));
                        header.spawn((
                            Text::new(locale.t("dashboard.title")),
                            theme::font(20.0),
                            TextColor(theme::TEXT),
                        ));
                        header
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: px(6),
                                ..default()
                            })
                            .with_children(|btns| {
                                btns.spawn(theme::button_i18n(
                                    UiAction::OpenTerminal,
                                    "terminal.open",
                                    110.0,
                                ));
                                btns.spawn(theme::button_i18n(
                                    UiAction::CloseOverlay,
                                    "dashboard.close",
                                    100.0,
                                ));
                            });
                    });

                // Peta node jaringan berstatus.
                spawn_map_nodes_row(panel, &snapshot);

                // Pelanggan/tower/cuaca/listrik hidup + perbaikan jarak
                // jauh. Teks diperbarui in-place saat revisi live berubah.
                panel
                    .spawn((
                        Node {
                            width: percent(100),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(6),
                            padding: UiRect::all(px(8)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(theme::RADIUS)),
                            ..default()
                        },
                        BackgroundColor(theme::PANEL_LIGHT),
                        BorderColor::all(theme::BUTTON_BORDER),
                    ))
                    .with_children(|live_panel| {
                        live_panel.spawn((
                            Text::new(locale.t(if live.office {
                                "live.dashboard_title_office"
                            } else {
                                "live.dashboard_title"
                            })),
                            theme::font(14.0),
                            TextColor(theme::ACCENT),
                        ));
                        live_panel.spawn((
                            Text::new(live.dashboard_text(locale)),
                            LiveDashboardText,
                            theme::font(12.0),
                            TextColor(theme::TEXT),
                        ));
                        live_panel
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: px(6),
                                row_gap: px(6),
                                ..default()
                            })
                            .with_children(|buttons| {
                                buttons.spawn(theme::button_i18n(
                                    UiAction::LiveRepairCustomer,
                                    if live.office {
                                        "live.repair_customer_office"
                                    } else {
                                        "live.repair_customer"
                                    },
                                    300.0,
                                ));
                                buttons.spawn(theme::button_i18n(
                                    UiAction::LiveRepairTower,
                                    if live.office {
                                        "live.repair_tower_office"
                                    } else {
                                        "live.repair_tower"
                                    },
                                    300.0,
                                ));
                                buttons.spawn(theme::button_i18n(
                                    UiAction::LivePowerAction,
                                    "live.power_action",
                                    300.0,
                                ));
                                if live.office {
                                    buttons.spawn(theme::button_i18n(
                                        UiAction::LiveOfficeAction,
                                        "live.office_action",
                                        300.0,
                                    ));
                                    buttons.spawn(theme::button_i18n(
                                        UiAction::LiveSecurityAction,
                                        "live.security_action",
                                        300.0,
                                    ));
                                    buttons.spawn(theme::button_i18n(
                                        UiAction::LiveOfficeFloor,
                                        "live.office_floor",
                                        300.0,
                                    ));
                                }
                            });
                    });

                // Baris bawah: kolom trafik + kolom info/alert/log.
                panel
                    .spawn(Node {
                        width: percent(100),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Row,
                        column_gap: px(12),
                        ..default()
                    })
                    .with_children(|cols| {
                        // Kolom kiri: trafik per link.
                        cols.spawn((
                            Node {
                                flex_grow: 1.1,
                                flex_basis: px(0),
                                flex_direction: FlexDirection::Column,
                                row_gap: px(4),
                                padding: UiRect::all(px(8)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(theme::RADIUS)),
                                ..default()
                            },
                            BackgroundColor(theme::PANEL_LIGHT),
                            BorderColor::all(theme::BUTTON_BORDER),
                        ))
                        .with_children(|left| {
                            left.spawn((
                                Text::new(locale.t("dashboard.traffic_title")),
                                theme::font(14.0),
                                TextColor(theme::ACCENT),
                            ));
                            for link in &snapshot.links {
                                let color = link_color(link.state);
                                let line = format!(
                                    "{} -> {} [{}]  {:.0}%  {:.1}ms  loss {:.0}%",
                                    link.from,
                                    link.to,
                                    link.media.as_str(),
                                    link.utilization_pct,
                                    link.latency_ms,
                                    link.packet_loss_pct
                                );
                                left.spawn((Text::new(line), theme::font(12.0), TextColor(color)));
                            }
                        });

                        // Kolom kanan: config router, validasi, alert, log.
                        cols.spawn((
                            Node {
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                flex_direction: FlexDirection::Column,
                                row_gap: px(4),
                                padding: UiRect::all(px(8)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(theme::RADIUS)),
                                ..default()
                            },
                            BackgroundColor(theme::PANEL_LIGHT),
                            BorderColor::all(theme::BUTTON_BORDER),
                        ))
                        .with_children(|right| {
                            right.spawn((
                                Text::new(locale.t("dashboard.config_title")),
                                theme::font(14.0),
                                TextColor(theme::ACCENT),
                            ));
                            let info = format!(
                                "{}\n{}\n{}\n{}",
                                locale
                                    .t_params("dashboard.lan", &[("lan", router.lan.to_string())]),
                                locale
                                    .t_params("dashboard.dns", &[("dns", router.dns.to_string())]),
                                locale.t_params(
                                    "dashboard.gateway",
                                    &[("gateway", router.gateway.to_string())]
                                ),
                                locale.t(if healthy && dns_ok {
                                    "dashboard.dns_status_ok"
                                } else {
                                    "dashboard.dns_status_warn"
                                }),
                            );
                            right.spawn((
                                Text::new(info),
                                theme::font(12.0),
                                TextColor(theme::TEXT),
                            ));

                            let validation_summary = if issues.is_empty() {
                                locale.t("dashboard.validation_ok")
                            } else {
                                locale.t_params(
                                    "dashboard.validation_issues",
                                    &[("count", issues.len().to_string())],
                                )
                            };
                            right.spawn((
                                Text::new(validation_summary),
                                theme::font(12.0),
                                TextColor(if issues.is_empty() {
                                    theme::OK
                                } else {
                                    theme::ACCENT_WARM
                                }),
                            ));

                            right.spawn((
                                Text::new(locale.t("dashboard.alert_title")),
                                theme::font(13.0),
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
                            right.spawn((
                                Text::new(alert_text),
                                theme::font(12.0),
                                TextColor(theme::TEXT_DIM),
                            ));
                        });
                    });
            });
    });
    root
}

/// Perbarui teks panel live dashboard hanya saat revisi simulasi atau
/// bahasa berubah (simulasi sendiri tick sekali per detik).
pub fn refresh_live_dashboard(
    locale: Res<Locale>,
    live: Res<LiveNetwork>,
    mut cache: Local<Option<(u64, &'static str)>>,
    mut texts: Query<&mut Text, With<LiveDashboardText>>,
) {
    let key = (live.revision, locale.lang.code());
    if *cache == Some(key) {
        return;
    }
    *cache = Some(key);
    if texts.is_empty() {
        return;
    }
    let value = live.dashboard_text(&locale);
    for mut text in &mut texts {
        if text.as_str() != value {
            **text = value.clone();
        }
    }
}
