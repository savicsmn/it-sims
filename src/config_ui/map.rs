//! Peta jaringan dengan node dan link berstatus (Milestone 2).
//!
//! `build_map_snapshot` murni logika sehingga bisa diuji tanpa Bevy UI.

use bevy::prelude::*;

use crate::network::model::{LinkMedia, LinkStatus, NetworkState};
use crate::network::simulate::{TrafficState, traffic};
use crate::network::validate::validate_network;
use crate::ui::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeHealth {
    Up,
    Warn,
    Down,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapNodeView {
    pub id: String,
    pub label: String,
    pub ip_text: String,
    pub vlan: u16,
    pub health: NodeHealth,
    pub issue_count: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapLinkView {
    pub id: String,
    pub from: String,
    pub to: String,
    pub media: LinkMedia,
    pub utilization_pct: f32,
    pub latency_ms: f32,
    pub packet_loss_pct: f32,
    pub state: TrafficState,
    pub attenuation_db: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapSnapshot {
    pub nodes: Vec<MapNodeView>,
    pub links: Vec<MapLinkView>,
}

/// Bangun snapshot peta jaringan dari `NetworkState` dan hasil validasi.
pub fn build_map_snapshot(state: &NetworkState) -> MapSnapshot {
    let issues = validate_network(state);
    let link_stats = traffic(state);

    let nodes = state
        .nodes
        .iter()
        .map(|node| {
            let issue_count = issues.iter().filter(|i| i.node_id == node.id).count();
            let any_link_up = state
                .links_of(&node.id)
                .iter()
                .any(|l| l.status != LinkStatus::Down);
            let health = if !any_link_up && !state.links_of(&node.id).is_empty() {
                NodeHealth::Down
            } else if issue_count > 0 {
                NodeHealth::Warn
            } else {
                NodeHealth::Up
            };
            let ip_text = node
                .primary_ip()
                .map_or("-".to_string(), |ip| ip.to_string());
            let vlan = node.interfaces.first().map_or(1, |i| i.vlan);
            MapNodeView {
                id: node.id.clone(),
                label: node.label.clone(),
                ip_text,
                vlan,
                health,
                issue_count,
            }
        })
        .collect();

    let links = state
        .links
        .iter()
        .zip(link_stats.iter())
        .map(|(link, stat)| MapLinkView {
            id: link.id.clone(),
            from: link.from.clone(),
            to: link.to.clone(),
            media: link.media,
            utilization_pct: stat.utilization_pct,
            latency_ms: stat.latency_ms,
            packet_loss_pct: stat.packet_loss_pct,
            state: stat.state,
            attenuation_db: link.attenuation_db,
        })
        .collect();

    MapSnapshot { nodes, links }
}

/// Warna border berdasarkan kesehatan node.
pub fn node_color(health: NodeHealth) -> Color {
    match health {
        NodeHealth::Up => theme::OK,
        NodeHealth::Warn => theme::ACCENT_WARM,
        NodeHealth::Down => theme::DANGER,
    }
}

/// Warna berdasarkan status trafik link.
pub fn link_color(state: TrafficState) -> Color {
    match state {
        TrafficState::Normal => theme::OK,
        TrafficState::Congested => theme::ACCENT_WARM,
        TrafficState::Overloaded | TrafficState::Down => theme::DANGER,
    }
}

/// Bangun baris kartu node untuk dashboard peta jaringan.
pub fn spawn_map_nodes_row(parent: &mut ChildSpawnerCommands, snapshot: &MapSnapshot) {
    parent
        .spawn(Node {
            width: percent(100),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(6),
            row_gap: px(6),
            ..default()
        })
        .with_children(|row| {
            for node in &snapshot.nodes {
                let color = node_color(node.health);
                let badge = match node.health {
                    NodeHealth::Up => "UP".to_string(),
                    NodeHealth::Warn => format!("WARN ({})", node.issue_count),
                    NodeHealth::Down => "DOWN".to_string(),
                };
                row.spawn((
                    Node {
                        min_width: px(108),
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: px(2),
                        padding: UiRect::axes(px(6), px(7)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(theme::PANEL_LIGHT),
                    BorderColor::all(color),
                    children![
                        (
                            Text::new(node.label.clone()),
                            theme::font(12.0),
                            TextColor(theme::TEXT)
                        ),
                        (
                            Text::new(format!("{} | V{}", node.ip_text, node.vlan)),
                            theme::font(12.0),
                            TextColor(theme::TEXT_DIM),
                        ),
                        (Text::new(badge), theme::font(12.0), TextColor(color)),
                    ],
                ));
            }
        });
}
