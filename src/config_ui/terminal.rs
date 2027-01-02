//! Terminal ping/traceroute/DNS/trafik/log/validasi (Milestone 2).
//!
//! Fungsi `run_terminal_command` murni logika dan bisa diuji tanpa Bevy UI.

use std::net::Ipv4Addr;
use std::str::FromStr;

use bevy::prelude::*;

use crate::devices::led::NetworkStatus;
use crate::i18n::Locale;
use crate::incidents::{ActiveIncident, DailyPlan, TaskAction};
use crate::network::model::{INTRANET_HOST, NetworkState, PUBLIC_DNS};
use crate::network::simulate::{ping, resolve_dns, traceroute, traffic};
use crate::network::validate::validate_network;
use crate::save::ActiveGame;
use crate::save::storage::DataDir;
use crate::shift::{ShiftTally, try_resolve_with_action};
use crate::states::ActiveOverlay;
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::theme::{self, ModalUi};

/// Satu baris output terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalLine {
    pub text: String,
    pub ok: bool,
}

/// Hasil eksekusi satu perintah terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalOutput {
    pub command: String,
    pub lines: Vec<TerminalLine>,
    pub success: bool,
}

/// State riwayat perintah terminal di UI.
#[derive(Resource, Debug, Clone)]
pub struct TerminalState {
    pub src_node: String,
    pub lines: Vec<TerminalLine>,
}

impl Default for TerminalState {
    fn default() -> Self {
        Self {
            src_node: "client-1".to_string(),
            lines: Vec::new(),
        }
    }
}

impl TerminalState {
    pub fn execute(&mut self, state: &NetworkState, cmd: &str) -> TerminalOutput {
        let out = run_terminal_command(state, &self.src_node, cmd);
        self.lines.push(TerminalLine {
            text: format!("$ {}", out.command),
            ok: true,
        });
        for line in &out.lines {
            if self.lines.len() >= 18 {
                self.lines.remove(0);
            }
            self.lines.push(line.clone());
        }
        out
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }
}

/// Eksekusi perintah terminal secara deterministik terhadap `NetworkState`.
///
/// Perintah didukung:
/// - `ping <ip|domain>`
/// - `traceroute <ip>`
/// - `nslookup <domain>`
/// - `show ip` / `show traffic` / `show routes` / `show vlan` / `show log`
/// - `validate`
/// - `help`
pub fn run_terminal_command(state: &NetworkState, src_node: &str, raw_cmd: &str) -> TerminalOutput {
    let command = raw_cmd.trim().to_string();
    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.is_empty() {
        return TerminalOutput {
            command,
            lines: vec![TerminalLine {
                text: "help | ping <ip> | traceroute <ip> | nslookup <domain> | show ip|traffic|routes|vlan|log | validate".into(),
                ok: true,
            }],
            success: true,
        };
    }

    match parts
        .first()
        .copied()
        .unwrap_or("help")
        .to_ascii_lowercase()
        .as_str()
    {
        "help" => TerminalOutput {
            command,
            lines: vec![
                TerminalLine {
                    text: "ping <ip|domain>      - ICMP echo test".into(),
                    ok: true,
                },
                TerminalLine {
                    text: "traceroute <ip>       - Hop-by-hop trace".into(),
                    ok: true,
                },
                TerminalLine {
                    text: "nslookup <domain>     - DNS query".into(),
                    ok: true,
                },
                TerminalLine {
                    text: "show ip|traffic|routes|vlan|log".into(),
                    ok: true,
                },
                TerminalLine {
                    text: "validate              - Run all 15 rules".into(),
                    ok: true,
                },
            ],
            success: true,
        },
        "ping" => {
            let target = parts.get(1).copied().unwrap_or("");
            let ip = match Ipv4Addr::from_str(target) {
                Ok(ip) => ip,
                Err(_) => {
                    let dns = resolve_dns(state, src_node, target);
                    match dns.resolved_ip {
                        Some(ip) => ip,
                        None => {
                            return TerminalOutput {
                                command: command.clone(),
                                lines: vec![TerminalLine {
                                    text: format!("ping: cannot resolve {target}"),
                                    ok: false,
                                }],
                                success: false,
                            };
                        }
                    }
                }
            };
            let res = ping(state, src_node, ip);
            let line = if res.ok {
                TerminalLine {
                    text: format!(
                        "Reply from {ip}: hops={} time={}ms",
                        res.hops,
                        res.rtt_ms.unwrap_or(0.0)
                    ),
                    ok: true,
                }
            } else {
                TerminalLine {
                    text: format!("Request failed ({ip}): {:?}", res.reason),
                    ok: false,
                }
            };
            TerminalOutput {
                command,
                lines: vec![line],
                success: res.ok,
            }
        }
        "traceroute" | "tracert" => {
            let target = parts.get(1).copied().unwrap_or("");
            let Ok(ip) = Ipv4Addr::from_str(target) else {
                return TerminalOutput {
                    command: command.clone(),
                    lines: vec![TerminalLine {
                        text: format!("traceroute: invalid IPv4 '{target}'"),
                        ok: false,
                    }],
                    success: false,
                };
            };
            let res = traceroute(state, src_node, ip);
            let mut lines = Vec::new();
            for hop in &res.hops {
                let ip_str = hop.ip.map_or("*".to_string(), |addr| addr.to_string());
                let text = if hop.ok {
                    format!(
                        " {:>2}  {:<14} {:<15} {:.1} ms",
                        hop.index,
                        hop.node_id,
                        ip_str,
                        hop.rtt_ms.unwrap_or(0.0)
                    )
                } else {
                    format!(
                        " {:>2}  {:<14} {:<15} ! {:?}",
                        hop.index, hop.node_id, ip_str, hop.reason
                    )
                };
                lines.push(TerminalLine { text, ok: hop.ok });
            }
            TerminalOutput {
                command,
                lines,
                success: res.reached,
            }
        }
        "nslookup" | "dig" => {
            let domain = parts.get(1).copied().unwrap_or(INTRANET_HOST);
            let res = resolve_dns(state, src_node, domain);
            let line = if res.ok {
                TerminalLine {
                    text: format!(
                        "{} -> {} (via {})",
                        res.domain,
                        res.resolved_ip
                            .map_or("-".to_string(), |addr| addr.to_string()),
                        res.server.map_or("-".to_string(), |addr| addr.to_string())
                    ),
                    ok: true,
                }
            } else {
                TerminalLine {
                    text: format!("DNS fail ({}): {:?}", res.domain, res.fail_reason),
                    ok: false,
                }
            };
            TerminalOutput {
                command,
                lines: vec![line],
                success: res.ok,
            }
        }
        "validate" => {
            let issues = validate_network(state);
            if issues.is_empty() {
                TerminalOutput {
                    command,
                    lines: vec![TerminalLine {
                        text: "OK: 0 violations (15 rules passed)".into(),
                        ok: true,
                    }],
                    success: true,
                }
            } else {
                let lines = issues
                    .iter()
                    .map(|i| TerminalLine {
                        text: format!("[{}] node={} field={}", i.code.code(), i.node_id, i.field),
                        ok: false,
                    })
                    .collect();
                TerminalOutput {
                    command,
                    lines,
                    success: false,
                }
            }
        }
        "show" => match parts.get(1).map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("ip") => {
                let mut lines = Vec::new();
                for node in &state.nodes {
                    for iface in &node.interfaces {
                        if let Some(ip) = iface.ip {
                            lines.push(TerminalLine {
                                text: format!(
                                    "{:<12} {:<10} {:<18} vlan={}",
                                    node.id, iface.name, ip, iface.vlan
                                ),
                                ok: iface.enabled,
                            });
                        }
                    }
                }
                TerminalOutput {
                    command,
                    lines,
                    success: true,
                }
            }
            Some("traffic") => {
                let lines = traffic(state)
                    .into_iter()
                    .map(|t| TerminalLine {
                        text: format!(
                            "{:<16} {}/{} Mbps ({:.0}%) lat={:.1}ms loss={:.0}% [{}]",
                            t.link_id,
                            t.traffic_mbps,
                            t.capacity_mbps,
                            t.utilization_pct,
                            t.latency_ms,
                            t.packet_loss_pct,
                            t.state.as_str()
                        ),
                        ok: t.packet_loss_pct == 0.0 && t.utilization_pct <= 90.0,
                    })
                    .collect();
                TerminalOutput {
                    command,
                    lines,
                    success: true,
                }
            }
            Some("routes") => {
                let mut lines = Vec::new();
                for node in &state.nodes {
                    for iface in &node.interfaces {
                        for r in &iface.routes {
                            lines.push(TerminalLine {
                                text: format!(
                                    "{} -> {} via {}",
                                    node.id, r.destination, r.next_hop
                                ),
                                ok: true,
                            });
                        }
                    }
                }
                TerminalOutput {
                    command,
                    lines,
                    success: true,
                }
            }
            Some("vlan") => {
                let mut lines = Vec::new();
                for node in &state.nodes {
                    for iface in &node.interfaces {
                        lines.push(TerminalLine {
                            text: format!(
                                "{:<12} {:<10} mode={} vlan={} allow={:?}",
                                node.id,
                                iface.name,
                                iface.mode.as_str(),
                                iface.vlan,
                                iface.allowed_vlans
                            ),
                            ok: (1..=4094).contains(&iface.vlan),
                        });
                    }
                }
                TerminalOutput {
                    command,
                    lines,
                    success: true,
                }
            }
            Some("log") => {
                let lines = state
                    .logs
                    .iter()
                    .rev()
                    .take(10)
                    .rev()
                    .map(|l| TerminalLine {
                        text: format!(
                            "[{} {}] {}: {}",
                            l.timestamp,
                            l.level.as_str(),
                            l.node_id,
                            l.message
                        ),
                        ok: l.level != crate::network::model::LogLevel::Error,
                    })
                    .collect();
                TerminalOutput {
                    command,
                    lines,
                    success: true,
                }
            }
            _ => TerminalOutput {
                command,
                lines: vec![TerminalLine {
                    text: "Usage: show ip|traffic|routes|vlan|log".into(),
                    ok: false,
                }],
                success: false,
            },
        },
        other => TerminalOutput {
            command,
            lines: vec![TerminalLine {
                text: format!("Unknown command '{other}'. Type 'help'."),
                ok: false,
            }],
            success: false,
        },
    }
}

#[derive(Component)]
pub struct TerminalOutputText;

/// Proses aksi tombol terminal cepat dan navigasi ke overlay terminal.
#[allow(clippy::too_many_arguments)]
pub fn handle_terminal_actions(
    mut pending: ResMut<PendingAction>,
    mut overlay: ResMut<ActiveOverlay>,
    network: Res<NetworkState>,
    mut term: ResMut<TerminalState>,
    mut game: ResMut<ActiveGame>,
    mut incident: ResMut<ActiveIncident>,
    mut status: ResMut<NetworkStatus>,
    mut tally: ResMut<ShiftTally>,
    mut plan: ResMut<DailyPlan>,
    dir: Res<DataDir>,
) {
    let actions = pending.take_where(|action| {
        matches!(
            action,
            UiAction::OpenTerminal
                | UiAction::TerminalQuickPing
                | UiAction::TerminalQuickTrace
                | UiAction::TerminalQuickDns
                | UiAction::TerminalQuickTraffic
                | UiAction::TerminalQuickValidate
                | UiAction::TerminalQuickLog
                | UiAction::TerminalClear
        )
    });
    for action in actions {
        match action {
            UiAction::OpenTerminal => {
                // Hanya dari dashboard/monitor saat shift berjalan.
                if matches!(
                    *overlay,
                    ActiveOverlay::Map | ActiveOverlay::Monitor | ActiveOverlay::Terminal
                ) {
                    *overlay = ActiveOverlay::Terminal;
                }
            }
            UiAction::TerminalQuickPing => {
                term.execute(&network, &format!("ping {PUBLIC_DNS}"));
            }
            UiAction::TerminalQuickTrace => {
                term.execute(&network, &format!("traceroute {PUBLIC_DNS}"));
            }
            UiAction::TerminalQuickDns => {
                term.execute(&network, &format!("nslookup {INTRANET_HOST}"));
            }
            UiAction::TerminalQuickTraffic => {
                term.execute(&network, "show traffic");
            }
            UiAction::TerminalQuickValidate => {
                term.execute(&network, "validate");
            }
            UiAction::TerminalQuickLog => {
                term.execute(&network, "show log");
            }
            UiAction::TerminalClear => term.clear(),
            _ => {}
        }
        // Perintah diagnostik cepat menyelesaikan task terminal aktif
        // (ping/traceroute pelanggan, ONT remote, backup, eskalasi).
        if !matches!(action, UiAction::OpenTerminal | UiAction::TerminalClear) {
            try_resolve_with_action(
                TaskAction::Terminal,
                &mut game,
                &mut incident,
                &mut status,
                &mut tally,
                &mut plan,
                &dir,
            );
        }
    }
}

/// Bangun overlay UI terminal diagnostik.
pub fn spawn_terminal_ui(commands: &mut Commands, locale: &Locale, term: &TerminalState) -> Entity {
    let body = if term.lines.is_empty() {
        locale.t("terminal.ready")
    } else {
        term.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };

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
                    max_width: px(1100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
                    padding: UiRect::all(px(14)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::BUTTON_BORDER),
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|header| {
                        header.spawn(theme::led_dot(theme::ACCENT));
                        header.spawn((
                            Text::new(locale.t("terminal.title")),
                            theme::font(20.0),
                            TextColor(theme::ACCENT),
                        ));
                        header
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: px(6),
                                ..default()
                            })
                            .with_children(|btns| {
                                btns.spawn(theme::button_i18n(
                                    UiAction::OpenMap,
                                    "dashboard.title",
                                    170.0,
                                ));
                                btns.spawn(theme::button_i18n(
                                    UiAction::CloseOverlay,
                                    "common.close",
                                    90.0,
                                ));
                            });
                    });

                panel
                    .spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(6),
                        row_gap: px(6),
                        ..default()
                    })
                    .with_children(|bar| {
                        bar.spawn(theme::button_i18n(
                            UiAction::TerminalQuickPing,
                            "terminal.btn_ping",
                            92.0,
                        ));
                        bar.spawn(theme::button_i18n(
                            UiAction::TerminalQuickTrace,
                            "terminal.btn_trace",
                            116.0,
                        ));
                        bar.spawn(theme::button_i18n(
                            UiAction::TerminalQuickDns,
                            "terminal.btn_dns",
                            96.0,
                        ));
                        bar.spawn(theme::button_i18n(
                            UiAction::TerminalQuickTraffic,
                            "terminal.btn_traffic",
                            96.0,
                        ));
                        bar.spawn(theme::button_i18n(
                            UiAction::TerminalQuickValidate,
                            "terminal.btn_validate",
                            104.0,
                        ));
                        bar.spawn(theme::button_i18n(
                            UiAction::TerminalQuickLog,
                            "terminal.btn_log",
                            82.0,
                        ));
                        bar.spawn(theme::button_i18n(
                            UiAction::TerminalClear,
                            "terminal.btn_clear",
                            90.0,
                        ));
                    });

                panel
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            width: percent(100),
                            padding: UiRect::all(px(10)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(theme::RADIUS)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(theme::BG),
                        BorderColor::all(theme::BUTTON_BORDER),
                    ))
                    .with_children(|screen| {
                        screen.spawn((
                            Text::new(body),
                            TerminalOutputText,
                            theme::font(13.0),
                            TextColor(theme::TEXT),
                        ));
                    });
            });
    });
    root
}

/// Segarkan isi teks terminal saat perintah baru dijalankan.
pub fn refresh_terminal_ui(
    term: Res<TerminalState>,
    locale: Res<Locale>,
    mut output: Query<&mut Text, With<TerminalOutputText>>,
) {
    if !term.is_changed() && !locale.is_changed() {
        return;
    }
    let body = if term.lines.is_empty() {
        locale.t("terminal.ready")
    } else {
        term.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };
    for mut text in &mut output {
        if text.as_str() != body {
            **text = body.clone();
        }
    }
}
