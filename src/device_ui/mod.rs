//! Layar aplikasi manajemen perangkat (MakroBox, TepiOmada, OLT
//! manager) — mobile sentuh, flat console, menu bisa digulir,
//! target sentuh min 52px, render event-driven per signature.

pub mod model;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::i18n::Locale;
use crate::states::{ActiveOverlay, GameState, ShiftPhase};
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::theme::{self, UiButton};
use model::{DeviceApp, DeviceField, DeviceManager};

const FIELDS: [DeviceField; 12] = [
    DeviceField::Identity,
    DeviceField::LanCidr,
    DeviceField::Gateway,
    DeviceField::Dns,
    DeviceField::DhcpPool,
    DeviceField::Vlan,
    DeviceField::Ssid,
    DeviceField::PppoeUser,
    DeviceField::QueueLimit,
    DeviceField::OntSerial,
    DeviceField::ServiceProfile,
    DeviceField::Terminal,
];

#[derive(Component)]
pub struct DeviceUi;

#[derive(Resource, Default)]
struct DeviceUiState {
    signature: u64,
    menu_scroll: usize,
    safe_mode: bool,
    arrange_selected: Option<usize>,
    /// Menu Start desktop monitor terbuka.
    start_open: bool,
    /// Dialog edit/keypad sentuh terbuka di atas work area.
    keypad_open: bool,
    /// Flyout submenu MakroBox terbuka: 0=IP, 1=System.
    flyout: Option<usize>,
    /// Offset jendela anak MakroBox (bisa diseret/digeser).
    window_offset: (i32, i32),
    /// Jendela anak utama di depan tumpukan.
    window_front: bool,
    /// Tab browser Krom terbuka di monitor (None = desktop).
    browser_tab: Option<usize>,
    /// Tab remote perangkat: (alamat, indeks aplikasi tujuan).
    browser_tabs: Vec<(String, Option<usize>)>,
    /// Ketikan address bar bebas (IP/hostname perangkat).
    browser_input: String,
    /// Riwayat remote perangkat terakhir.
    browser_history: Vec<String>,
    /// Tumpukan navigasi back/forward browser Krom.
    browser_back: Vec<(String, Option<usize>)>,
    browser_forward: Vec<(String, Option<usize>)>,
    /// Menu titik tiga Krom terbuka.
    browser_menu_open: bool,
    /// Keypad ketik alamat Krom terbuka (ketuk omnibox).
    browser_keypad_open: bool,
    /// Halaman aktif ditandai bintang bookmark.
    browser_starred: bool,
    /// Aplikasi yang sedang berjalan di monitor (chip taskbar).
    taskbar_apps: Vec<TaskbarApp>,
}

/// Aplikasi berjalan di monitor untuk chip taskbar dinamis.
#[derive(Clone, PartialEq)]
enum TaskbarKind {
    Device(usize),
    Browser,
    Store,
}

#[derive(Clone, PartialEq)]
struct TaskbarApp {
    label: String,
    kind: TaskbarKind,
}

impl DeviceUiState {
    fn taskbar_register(&mut self, label: &str, kind: TaskbarKind) {
        if !self.taskbar_apps.iter().any(|a| a.kind == kind) {
            self.taskbar_apps.push(TaskbarApp {
                label: label.to_string(),
                kind,
            });
        }
    }
}

/// Alamat halaman tab baru Krom.
const NEW_TAB: &str = "krom://tab-baru";

fn text(parent: &mut ChildSpawnerCommands, value: String, size: f32, color: Color) {
    parent.spawn((Text::new(value), theme::font(size), TextColor(color)));
}

fn action_button(
    parent: &mut ChildSpawnerCommands,
    action: UiAction,
    label: String,
    width: f32,
    primary: bool,
) {
    parent.spawn((
        Button,
        Hovered::default(),
        UiButton { action },
        if primary {
            theme::ButtonKind::Primary
        } else {
            theme::ButtonKind::Normal
        },
        Node {
            width: px(width),
            min_height: px(52),
            padding: UiRect::axes(px(10), px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(theme::RADIUS)),
            ..default()
        },
        BackgroundColor(if primary {
            theme::PRIMARY_BG
        } else {
            theme::BUTTON_BG
        }),
        BorderColor::all(theme::BUTTON_BORDER),
        children![(
            Text::new(label),
            theme::font(14.0),
            TextColor(if primary {
                theme::PRIMARY_TEXT
            } else {
                theme::TEXT
            })
        )],
    ));
}

/// Hash signature tanpa alokasi: sebelumnya format! String besar
/// (termasuk join seluruh output terminal) dibangun tiap frame hanya
/// untuk dibandingkan lalu dibuang.
fn signature(manager: &DeviceManager, scroll: usize) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = crate::ui::theme::FnvHasher::default();
    std::mem::discriminant(&manager.app).hash(&mut h);
    manager.menu.hash(&mut h);
    scroll.hash(&mut h);
    std::mem::discriminant(&manager.focus).hash(&mut h);
    for field in [
        &manager.identity,
        &manager.lan_cidr,
        &manager.gateway,
        &manager.dns,
        &manager.dhcp_pool,
        &manager.vlan,
        &manager.ssid,
        &manager.pppoe_user,
        &manager.queue_limit,
        &manager.ont_serial,
        &manager.service_profile,
        &manager.terminal_input,
        &manager.message,
    ] {
        field.hash(&mut h);
    }
    manager.terminal_output.hash(&mut h);
    manager.applied.hash(&mut h);
    h.finish()
}

#[allow(clippy::too_many_arguments)]
fn handle_device_actions(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut overlay: ResMut<ActiveOverlay>,
    mut manager: ResMut<DeviceManager>,
    mut ui_state: ResMut<DeviceUiState>,
    mut router: ResMut<crate::network::model::RouterConfig>,
    mut active: ResMut<crate::save::ActiveGame>,
    dir: Res<crate::save::storage::DataDir>,
) {
    let actions = pending.take_where(|action| {
        matches!(
            action,
            UiAction::DeviceClose
                | UiAction::DeviceApp(_)
                | UiAction::DeviceMenu(_)
                | UiAction::DeviceField(_)
                | UiAction::DeviceKey(_)
                | UiAction::DeviceBackspace
                | UiAction::DeviceClear
                | UiAction::DeviceApply
                | UiAction::DeviceTerminalRun
                | UiAction::DeviceScroll(_)
                | UiAction::DeviceSafeMode
                | UiAction::DeviceFlyout(_)
                | UiAction::DeviceWindowMove(_, _)
                | UiAction::DeviceWindowFront
                | UiAction::BrowserOpen
                | UiAction::BrowserTab(_)
                | UiAction::BrowserTabClose(_)
                | UiAction::BrowserClose
                | UiAction::BrowserBack
                | UiAction::BrowserForward
                | UiAction::BrowserReload
                | UiAction::BrowserHome
                | UiAction::BrowserMenu
                | UiAction::BrowserStar
                | UiAction::BrowserOmnibox
                | UiAction::BrowserKey(_)
                | UiAction::BrowserBackspace
                | UiAction::BrowserGo
                | UiAction::BrowserBookmark(_)
                | UiAction::TaskbarApp(_)
                | UiAction::TaskbarClose(_)
                | UiAction::MonitorStartToggle
                | UiAction::StoreOpen
                | UiAction::BuyRack(_)
                | UiAction::ArrangeOpen
                | UiAction::ArrangeSelect(_)
                | UiAction::ArrangeCancel
                | UiAction::ArrangeCell(_)
                | UiAction::ArrangeRotate
        )
    });
    for action in actions {
        // Monitor/aplikasi/store/arrange hanya saat shift berjalan;
        // BuyRack juga dari rekap. Aksi basi di menu/briefing/jeda
        // tidak boleh membuka overlay menutupi layar lain.
        let allowed = *state.get() == GameState::Shift
            && (*phase.get() == ShiftPhase::Working
                || (*phase.get() == ShiftPhase::Recap && matches!(action, UiAction::BuyRack(_))));
        if !allowed {
            continue;
        }
        match action {
            // Kembali ke layar monitor, bukan langsung ke ruangan.
            UiAction::DeviceClose => *overlay = ActiveOverlay::Monitor,
            UiAction::DeviceApp(index) => {
                if let Some(app) = DeviceApp::ALL.get(index) {
                    // Aplikasi hanya dibuka dari layar monitor.
                    *overlay = ActiveOverlay::DeviceManager;
                    ui_state.start_open = false;
                    ui_state.taskbar_register(app.title(), TaskbarKind::Device(index));
                    manager.open_app(*app);
                    ui_state.menu_scroll = 0;
                }
            }
            UiAction::DeviceMenu(index) => {
                manager.menu = index.min(manager.app.menus().len() - 1);
            }
            UiAction::DeviceField(index) => {
                if let Some(field) = FIELDS.get(index) {
                    manager.focus = *field;
                    ui_state.keypad_open = true;
                }
            }
            UiAction::DeviceKey(ch) => {
                let field = manager.focus;
                let value = manager.field_mut(field);
                if value.len() < 64 {
                    value.push(ch);
                }
            }
            UiAction::DeviceBackspace => {
                let field = manager.focus;
                manager.field_mut(field).pop();
            }
            UiAction::DeviceClear => {
                let field = manager.focus;
                manager.field_mut(field).clear();
            }
            UiAction::DeviceApply => {
                let applied = manager.apply();
                if applied {
                    ui_state.keypad_open = false;
                }
                if applied && let Ok(config) = manager.validate() {
                    *router = config;
                }
            }
            UiAction::DeviceTerminalRun => {
                let command = manager.terminal_input.clone();
                manager.run_terminal(&command);
                manager.terminal_input.clear();
                if manager.applied
                    && let Ok(config) = manager.validate()
                {
                    *router = config;
                }
            }
            UiAction::DeviceScroll(delta) => {
                let max = manager.app.menus().len().saturating_sub(8);
                ui_state.menu_scroll =
                    (ui_state.menu_scroll as i32 + delta).clamp(0, max as i32) as usize;
            }
            UiAction::DeviceSafeMode => ui_state.safe_mode = !ui_state.safe_mode,
            UiAction::DeviceFlyout(group) => {
                ui_state.flyout = if ui_state.flyout == Some(group) {
                    None
                } else {
                    Some(group)
                };
            }
            UiAction::DeviceWindowMove(dx, dy) => {
                ui_state.window_offset.0 = (ui_state.window_offset.0 + dx).clamp(-80, 220);
                ui_state.window_offset.1 = (ui_state.window_offset.1 + dy).clamp(-40, 160);
            }
            UiAction::DeviceWindowFront => ui_state.window_front = !ui_state.window_front,
            UiAction::BrowserOpen => {
                if ui_state.browser_tabs.is_empty() {
                    ui_state.browser_tabs.push((NEW_TAB.to_string(), None));
                }
                ui_state.browser_tab = Some(0);
                ui_state.taskbar_register("Krom", TaskbarKind::Browser);
                *overlay = ActiveOverlay::Monitor;
            }
            UiAction::BrowserTab(index) => {
                ui_state.browser_menu_open = false;
                if index < ui_state.browser_tabs.len() {
                    ui_state.browser_tab = Some(index);
                } else if ui_state.browser_tabs.len() < 6 {
                    ui_state.browser_tabs.push((NEW_TAB.to_string(), None));
                    ui_state.browser_tab = Some(ui_state.browser_tabs.len() - 1);
                }
            }
            UiAction::BrowserTabClose(index) => {
                if index < ui_state.browser_tabs.len() {
                    ui_state.browser_tabs.remove(index);
                    if ui_state.browser_tabs.is_empty() {
                        ui_state.browser_tab = None;
                    } else {
                        let active = ui_state.browser_tab.unwrap_or(0);
                        ui_state.browser_tab = Some(active.min(ui_state.browser_tabs.len() - 1));
                    }
                }
            }
            UiAction::BrowserClose => ui_state.browser_tab = None,
            UiAction::BrowserBack => {
                if let Some(prev) = ui_state.browser_back.pop()
                    && let Some(tab) = ui_state.browser_tab
                    && let Some(slot) = ui_state.browser_tabs.get_mut(tab)
                {
                    let current = std::mem::replace(slot, prev);
                    ui_state.browser_forward.push(current);
                }
            }
            UiAction::BrowserForward => {
                if let Some(next) = ui_state.browser_forward.pop()
                    && let Some(tab) = ui_state.browser_tab
                    && let Some(slot) = ui_state.browser_tabs.get_mut(tab)
                {
                    let current = std::mem::replace(slot, next);
                    ui_state.browser_back.push(current);
                }
            }
            UiAction::BrowserReload => {
                ui_state.browser_input.clear();
                ui_state.browser_menu_open = false;
            }
            UiAction::BrowserHome => {
                browser_navigate(&mut ui_state, NEW_TAB.to_string(), None);
            }
            UiAction::BrowserMenu => {
                ui_state.browser_menu_open = !ui_state.browser_menu_open;
            }
            UiAction::BrowserStar => {
                ui_state.browser_starred = !ui_state.browser_starred;
            }
            UiAction::BrowserOmnibox => {
                ui_state.browser_keypad_open = !ui_state.browser_keypad_open;
                ui_state.browser_menu_open = false;
            }
            UiAction::BrowserKey(ch) => {
                if ui_state.browser_input.len() < 48 {
                    ui_state.browser_input.push(ch);
                }
            }
            UiAction::BrowserBackspace => {
                ui_state.browser_input.pop();
            }
            UiAction::BrowserGo => {
                let address = ui_state.browser_input.trim().to_string();
                if !address.is_empty() {
                    let app = resolve_remote(&address);
                    if let Some(index) = app
                        && matches!(index, 4 | 5)
                        && let Some(app) = DeviceApp::ALL.get(index).copied()
                    {
                        manager.open_app(app);
                    }
                    browser_navigate(&mut ui_state, address.clone(), app);
                    ui_state.browser_history.retain(|h| h != &address);
                    ui_state.browser_history.insert(0, address);
                    ui_state.browser_history.truncate(6);
                    ui_state.browser_input.clear();
                    ui_state.browser_keypad_open = false;
                }
            }
            UiAction::BrowserBookmark(index) => {
                if let Some((_, address, app)) = BROWSER_BOOKMARKS.get(index) {
                    let (address, app) = ((*address).to_string(), *app);
                    if let Some(index) = app
                        && matches!(index, 4 | 5)
                        && let Some(app) = DeviceApp::ALL.get(index).copied()
                    {
                        manager.open_app(app);
                    }
                    browser_navigate(&mut ui_state, address.clone(), app);
                    ui_state.browser_history.retain(|h| h != &address);
                    ui_state.browser_history.insert(0, address);
                    ui_state.browser_history.truncate(6);
                    ui_state.browser_menu_open = false;
                }
            }
            UiAction::MonitorStartToggle => ui_state.start_open = !ui_state.start_open,
            UiAction::StoreOpen => {
                ui_state.start_open = false;
                ui_state.taskbar_register("Store", TaskbarKind::Store);
                *overlay = ActiveOverlay::Store;
            }
            UiAction::TaskbarApp(index) => {
                if let Some(app) = ui_state.taskbar_apps.get(index).cloned() {
                    match app.kind {
                        TaskbarKind::Device(app_index) => {
                            let foreground = *overlay == ActiveOverlay::DeviceManager
                                && DeviceApp::ALL.get(app_index).copied() == Some(manager.app);
                            if foreground {
                                // Minimize ke desktop, chip tetap.
                                *overlay = ActiveOverlay::Monitor;
                                ui_state.browser_tab = None;
                            } else {
                                ui_state.browser_tab = None;
                                *overlay = ActiveOverlay::DeviceManager;
                                if let Some(app) = DeviceApp::ALL.get(app_index).copied() {
                                    manager.open_app(app);
                                }
                                ui_state.menu_scroll = 0;
                            }
                        }
                        TaskbarKind::Browser => {
                            if ui_state.browser_tab.is_some() {
                                ui_state.browser_tab = None;
                            } else {
                                if ui_state.browser_tabs.is_empty() {
                                    ui_state.browser_tabs.push((NEW_TAB.to_string(), None));
                                }
                                ui_state.browser_tab = Some(0);
                                *overlay = ActiveOverlay::Monitor;
                            }
                        }
                        TaskbarKind::Store => {
                            if *overlay == ActiveOverlay::Store {
                                *overlay = ActiveOverlay::Monitor;
                                ui_state.browser_tab = None;
                            } else {
                                ui_state.browser_tab = None;
                                *overlay = ActiveOverlay::Store;
                            }
                        }
                    }
                }
            }
            UiAction::TaskbarClose(index) => {
                if index < ui_state.taskbar_apps.len() {
                    let app = ui_state.taskbar_apps.remove(index);
                    match app.kind {
                        TaskbarKind::Browser => {
                            ui_state.browser_tab = None;
                            ui_state.browser_tabs.clear();
                            *overlay = ActiveOverlay::Monitor;
                        }
                        TaskbarKind::Device(app_index) => {
                            if *overlay == ActiveOverlay::DeviceManager
                                && DeviceApp::ALL.get(app_index).copied() == Some(manager.app)
                            {
                                *overlay = ActiveOverlay::Monitor;
                            }
                        }
                        TaskbarKind::Store => {
                            if *overlay == ActiveOverlay::Store {
                                *overlay = ActiveOverlay::Monitor;
                            }
                        }
                    }
                }
            }
            UiAction::BuyRack(index) => {
                if let Some(product) = crate::career::racks::RACK_PRODUCTS.get(index) {
                    let result = crate::career::racks::buy_rack(&mut active.data, product.id);
                    manager.message = format!("Store: {result:?} {}", product.label);
                    if result == crate::career::racks::BuyRackResult::Bought {
                        let _ = active.save(&dir);
                    }
                }
            }
            UiAction::ArrangeOpen => {
                ui_state.start_open = false;
                ui_state.arrange_selected = None;
                *overlay = ActiveOverlay::Arrange;
            }
            UiAction::ArrangeSelect(index) => {
                if let Some(product) = crate::career::racks::RACK_PRODUCTS.get(index)
                    && active.data.owned_racks.iter().any(|r| r == product.id)
                {
                    ui_state.arrange_selected = Some(index);
                }
            }
            UiAction::ArrangeCell(cell) => {
                if let Some(index) = ui_state.arrange_selected
                    && let Some(product) = crate::career::racks::RACK_PRODUCTS.get(index)
                    && let Some(mut place) =
                        crate::career::racks::placement_of(&active.data, product.id)
                {
                    // Peta lantai ruang server 7 x 6 sel bebas.
                    place.x = 1.65 + (cell % 7) as f32 * 0.48;
                    place.z = -2.85 + (cell / 7) as f32 * 1.05;
                    if crate::career::racks::set_placement(&mut active.data, place) {
                        let _ = active.save(&dir);
                    }
                }
            }
            UiAction::ArrangeRotate => {
                if let Some(index) = ui_state.arrange_selected
                    && let Some(product) = crate::career::racks::RACK_PRODUCTS.get(index)
                    && let Some(mut place) =
                        crate::career::racks::placement_of(&active.data, product.id)
                {
                    place.yaw_deg = (place.yaw_deg + 90.0) % 360.0;
                    if crate::career::racks::set_placement(&mut active.data, place) {
                        let _ = active.save(&dir);
                    }
                }
            }
            UiAction::ArrangeCancel => {
                ui_state.arrange_selected = None;
                *overlay = ActiveOverlay::Monitor;
            }
            _ => {}
        }
    }
}

/// Bookmark perangkat NOC di browser Krom: (label, alamat, aplikasi).
const BROWSER_BOOKMARKS: [(&str, &str, Option<usize>); 7] = [
    ("Status Jaringan", "status.noc.local", None),
    ("Router MakroTrik", "10.77.3.1", Some(0)),
    ("Controller TepiOmada", "omada.noc.local", Some(1)),
    ("OLT Wahwei", "wahwei.noc.local", Some(2)),
    ("OLT Zetia", "zetia.noc.local", Some(3)),
    ("OLT FokusHis", "192.168.0.88", Some(4)),
    ("OLT EsGeKu", "192.168.0.89", Some(5)),
];

/// Remote perangkat bebas: IP/hostname apa pun yang dikenal
/// membuka web interface sesuai mereknya (simulasi offline).
fn resolve_remote(address: &str) -> Option<usize> {
    let a = address.trim().to_lowercase();
    let a = a
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches('/');
    if a.is_empty() || a.contains("status") {
        return None;
    }
    if a.contains("fokushis") || a == "192.168.0.88" {
        Some(4)
    } else if a.contains("esgeku") || a == "192.168.0.89" {
        Some(5)
    } else if a.contains("omada") || a.contains("tepi") {
        Some(1)
    } else if a.contains("wahwei") || a.contains("imaster") {
        Some(2)
    } else if a.contains("zetia") || a.contains("netnumen") {
        Some(3)
    } else {
        // IP/hostname lain dianggap router MakroTrik (WinBox/web).
        Some(0)
    }
}

/// Satu ikon aplikasi di desktop monitor: gambar ikon buatan
/// sendiri (assets/icons/*.png, scripts/buat_ikon_desktop.py)
/// plus label, target sentuh besar.
fn desktop_icon(
    parent: &mut ChildSpawnerCommands,
    action: UiAction,
    icon: Handle<Image>,
    label: String,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            UiButton { action },
            theme::ButtonKind::Desktop,
            Node {
                width: px(108),
                min_height: px(104),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(6),
                padding: UiRect::all(px(6)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
        ))
        .with_children(|cell| {
            cell.spawn((
                ImageNode {
                    image: icon,
                    ..default()
                },
                Node {
                    width: px(64),
                    height: px(64),
                    ..default()
                },
            ));
            cell.spawn((
                Text::new(label),
                theme::font(13.0),
                TextColor(Color::WHITE),
                TextLayout::justify(Justify::Center),
            ));
        });
}

/// Layar monitor meja NOC/IT berbentuk monitor sungguhan: bezel,
/// stand, desktop ala Windows (JendelaOS) dengan ikon aplikasi
/// setting, taskbar, menu Start, jam shift, status offline.
/// Satu-satunya pintu aplikasi perangkat, dashboard/peta, terminal.
/// Jam biasa format 24 jam (WIB, UTC+7) untuk taskbar monitor.
fn real_clock_minutes() -> u64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    (secs + 7 * 3600) / 60
}

fn real_clock_24h() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let local = secs + 7 * 3600;
    format!("{:02}:{:02}", (local / 3600) % 24, (local / 60) % 60)
}

/// Navigasi tab aktif Krom: halaman lama masuk tumpukan back.
fn browser_navigate(ui_state: &mut DeviceUiState, address: String, app: Option<usize>) {
    if let Some(tab) = ui_state.browser_tab
        && let Some(slot) = ui_state.browser_tabs.get_mut(tab)
    {
        let current = std::mem::replace(slot, (address, app));
        if current.0 != NEW_TAB {
            ui_state.browser_back.push(current);
            ui_state.browser_back.truncate(12);
        }
        ui_state.browser_forward.clear();
        ui_state.browser_starred = false;
    }
}

/// Warna favicon per aplikasi tujuan remote.
fn favicon_color(app: Option<usize>) -> Color {
    match app {
        Some(0) => Color::srgb(0.92, 0.45, 0.10),
        Some(1) => Color::srgb(0.00, 0.62, 0.58),
        Some(2) => Color::srgb(0.85, 0.10, 0.18),
        Some(3) => Color::srgb(0.10, 0.35, 0.85),
        Some(4) => Color::srgb(0.15, 0.62, 0.25),
        Some(5) => Color::srgb(0.45, 0.25, 0.75),
        _ => Color::srgb(0.26, 0.52, 0.96),
    }
}

fn tab_title(address: &str, app: Option<usize>) -> String {
    if address == NEW_TAB {
        return "Tab Baru".to_string();
    }
    match app {
        Some(index) => DeviceApp::ALL.get(index).map_or_else(
            || "Status Jaringan".to_string(),
            |app| app.title().to_string(),
        ),
        None => "Status Jaringan".to_string(),
    }
}

/// Favicon bulat kecil dengan huruf awal, digambar sendiri.
fn favicon(parent: &mut ChildSpawnerCommands, app: Option<usize>, size: f32) {
    let letter = match app {
        Some(index) => DeviceApp::ALL
            .get(index)
            .map_or("Krom", |app| app.title())
            .chars()
            .next()
            .unwrap_or('K')
            .to_string(),
        None => "K".to_string(),
    };
    parent
        .spawn((
            Node {
                width: px(size),
                height: px(size),
                border_radius: BorderRadius::all(px(size / 2.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(favicon_color(app)),
        ))
        .with_children(|dot| {
            wb_text(dot, letter, size * 0.55, Color::WHITE);
        });
}

/// Tombol ikon bulat toolbar Krom ala Chrome, ikon gambar
/// sendiri (assets/icons/krom-*.png, scripts/buat_ikon_krom.py).
fn chrome_icon_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    action: UiAction,
    icon: &str,
    enabled: bool,
) {
    parent.spawn((
        Button,
        Hovered::default(),
        UiButton { action },
        theme::ButtonKind::ChromeIcon,
        Node {
            width: px(40),
            height: px(40),
            border_radius: BorderRadius::all(px(20)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
        children![(
            ImageNode {
                image: asset_server.load(format!("icons/krom-{icon}.png")),
                color: if enabled {
                    Color::WHITE
                } else {
                    Color::srgba(1.0, 1.0, 1.0, 0.35)
                },
                ..default()
            },
            Node {
                width: px(22),
                height: px(22),
                ..default()
            }
        )],
    ));
}

/// Ikon gambar kecil Krom (search/bintang/backspace).
fn chrome_icon(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    icon: &str,
    size: f32,
) {
    parent.spawn((
        ImageNode {
            image: asset_server.load(format!("icons/krom-{icon}.png")),
            ..default()
        },
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            ..default()
        },
    ));
}

/// Ikon gembok omnibox digambar dari node, bukan emoji/logo.
fn lock_icon(parent: &mut ChildSpawnerCommands) {
    let gray = Color::srgb(0.42, 0.45, 0.49);
    parent
        .spawn(Node {
            width: px(16),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|lock| {
            lock.spawn((
                Node {
                    width: px(9),
                    height: px(7),
                    border: UiRect::new(px(2), px(2), px(2), px(0)),
                    border_radius: BorderRadius::top(px(5)),
                    ..default()
                },
                BorderColor::all(gray),
            ));
            lock.spawn((
                Node {
                    width: px(13),
                    height: px(9),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(gray),
            ));
        });
}

/// Browser Krom di monitor, tampilan persis Chrome desktop:
/// strip tab membulat, toolbar back/forward/reload/home,
/// omnibox pill dengan gembok + bintang, profil, menu titik
/// tiga, bookmark bar, halaman tab baru logo + pencarian +
/// shortcut. Fungsi remote perangkat tetap: ketik IP/hostname
/// di omnibox, bookmark perangkat, tab banyak. FokusHis dan
/// EsGeKu hanya diakses dari sini, web interface-nya tertanam
/// di tab. Nama Krom plesetan, ikon digambar sendiri.
fn spawn_browser(
    commands: &mut Commands,
    asset_server: &AssetServer,
    ui_state: &DeviceUiState,
    manager: &DeviceManager,
) {
    let ink = Color::srgb(0.12, 0.13, 0.14);
    let gray_text = Color::srgb(0.38, 0.41, 0.45);
    let tab = ui_state.browser_tab.unwrap_or(0);
    let (address, app) = ui_state
        .browser_tabs
        .get(tab)
        .cloned()
        .unwrap_or((NEW_TAB.to_string(), None));
    let new_tab_page = address == NEW_TAB;
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgb(0.87, 0.89, 0.92)),
            DeviceUi,
            GlobalZIndex(40),
        ))
        .with_children(|win| {
            // Strip tab abu Chrome: tab membulat di atas,
            // tab aktif putih menyatu toolbar.
            win.spawn((
                Node {
                    width: percent(100),
                    height: px(44),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::FlexEnd,
                    column_gap: px(4),
                    padding: UiRect::new(px(10), px(8), px(6), px(0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.87, 0.89, 0.92)),
            ))
            .with_children(|strip| {
                for (i, (addr, tab_app)) in ui_state.browser_tabs.iter().enumerate() {
                    let active = i == tab;
                    strip
                        .spawn((
                            Button,
                            Hovered::default(),
                            UiButton {
                                action: UiAction::BrowserTab(i),
                            },
                            if active {
                                theme::ButtonKind::ChromeTabActive
                            } else {
                                theme::ButtonKind::ChromeTab
                            },
                            Node {
                                width: px(220),
                                height: px(38),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: px(8),
                                padding: UiRect::axes(px(12), px(4)),
                                border_radius: BorderRadius::top(px(10)),
                                ..default()
                            },
                            BackgroundColor(if active {
                                Color::WHITE
                            } else {
                                Color::srgba(1.0, 1.0, 1.0, 0.0)
                            }),
                        ))
                        .with_children(|tab_node| {
                            favicon(tab_node, *tab_app, 18.0);
                            tab_node.spawn((
                                Text::new(tab_title(addr, *tab_app)),
                                sans_font(13.5),
                                TextColor(ink),
                                Node {
                                    flex_grow: 1.0,
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                            ));
                            tab_node.spawn((
                                Button,
                                Hovered::default(),
                                UiButton {
                                    action: UiAction::BrowserTabClose(i),
                                },
                                theme::ButtonKind::ChromeIcon,
                                Node {
                                    width: px(24),
                                    height: px(24),
                                    border_radius: BorderRadius::all(px(12)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                                children![(
                                    Text::new("×".to_string()),
                                    sans_font(15.0),
                                    TextColor(gray_text)
                                )],
                            ));
                        });
                }
                chrome_icon_button(
                    strip,
                    asset_server,
                    UiAction::BrowserTab(ui_state.browser_tabs.len()),
                    "plus",
                    true,
                );
                strip.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                });
                // Kontrol jendela kanan atas.
                chrome_icon_button(
                    strip,
                    asset_server,
                    UiAction::BrowserClose,
                    "minimize",
                    true,
                );
                chrome_icon_button(
                    strip,
                    asset_server,
                    UiAction::BrowserClose,
                    "maximize",
                    true,
                );
                chrome_icon_button(strip, asset_server, UiAction::BrowserClose, "close", true);
            });
            // Toolbar putih: navigasi, omnibox, profil, menu.
            win.spawn((
                Node {
                    width: percent(100),
                    height: px(54),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(4),
                    padding: UiRect::axes(px(10), px(6)),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ))
            .with_children(|bar| {
                chrome_icon_button(
                    bar,
                    asset_server,
                    UiAction::BrowserBack,
                    "back",
                    !ui_state.browser_back.is_empty(),
                );
                chrome_icon_button(
                    bar,
                    asset_server,
                    UiAction::BrowserForward,
                    "forward",
                    !ui_state.browser_forward.is_empty(),
                );
                chrome_icon_button(bar, asset_server, UiAction::BrowserReload, "reload", true);
                chrome_icon_button(bar, asset_server, UiAction::BrowserHome, "home", true);
                // Omnibox pill abu terang, ketuk untuk keypad.
                bar.spawn((
                    Button,
                    Hovered::default(),
                    UiButton {
                        action: UiAction::BrowserOmnibox,
                    },
                    theme::ButtonKind::ChromeIcon,
                    Node {
                        flex_grow: 1.0,
                        height: px(42),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(10),
                        padding: UiRect::axes(px(14), px(4)),
                        border_radius: BorderRadius::all(px(21)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.945, 0.953, 0.961)),
                ))
                .with_children(|omni| {
                    if new_tab_page && ui_state.browser_input.is_empty() {
                        chrome_icon(omni, asset_server, "search", 20.0);
                        omni.spawn((
                            Text::new("Telusuri Krom atau ketik URL perangkat".to_string()),
                            sans_font(14.5),
                            TextColor(gray_text),
                            Node {
                                flex_grow: 1.0,
                                ..default()
                            },
                        ));
                    } else {
                        lock_icon(omni);
                        let shown = if ui_state.browser_input.is_empty() {
                            address.clone()
                        } else {
                            ui_state.browser_input.clone()
                        };
                        omni.spawn((
                            Text::new(shown),
                            sans_font(14.5),
                            TextColor(ink),
                            Node {
                                flex_grow: 1.0,
                                overflow: Overflow::clip(),
                                ..default()
                            },
                        ));
                    }
                    omni.spawn((
                        Button,
                        Hovered::default(),
                        UiButton {
                            action: UiAction::BrowserStar,
                        },
                        theme::ButtonKind::ChromeIcon,
                        Node {
                            width: px(32),
                            height: px(32),
                            border_radius: BorderRadius::all(px(16)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                    ))
                    .with_children(|star| {
                        chrome_icon(
                            star,
                            asset_server,
                            if ui_state.browser_starred {
                                "star-filled"
                            } else {
                                "star"
                            },
                            20.0,
                        );
                    });
                });
                if ui_state.browser_keypad_open && !ui_state.browser_input.is_empty() {
                    bar.spawn((
                        Button,
                        Hovered::default(),
                        UiButton {
                            action: UiAction::BrowserGo,
                        },
                        theme::ButtonKind::ChromeIcon,
                        Node {
                            height: px(38),
                            padding: UiRect::axes(px(16), px(4)),
                            border_radius: BorderRadius::all(px(19)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.10, 0.45, 0.95)),
                        children![(
                            Text::new("Remote".to_string()),
                            sans_font(14.0),
                            TextColor(Color::WHITE)
                        )],
                    ));
                }
                // Avatar profil + menu titik tiga.
                bar.spawn((
                    Node {
                        width: px(34),
                        height: px(34),
                        border_radius: BorderRadius::all(px(17)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.10, 0.45, 0.95)),
                ))
                .with_children(|avatar| {
                    wb_text(avatar, "N".to_string(), 16.0, Color::WHITE);
                });
                chrome_icon_button(bar, asset_server, UiAction::BrowserMenu, "menu", true);
            });
            // Bookmark bar putih tipis.
            win.spawn((
                Node {
                    width: percent(100),
                    height: px(36),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(2),
                    padding: UiRect::axes(px(12), px(2)),
                    border: UiRect::bottom(px(1)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
                BorderColor::all(Color::srgb(0.88, 0.89, 0.91)),
            ))
            .with_children(|bar| {
                for (i, (label, _, bookmark_app)) in BROWSER_BOOKMARKS.iter().enumerate() {
                    bar.spawn((
                        Button,
                        Hovered::default(),
                        UiButton {
                            action: UiAction::BrowserBookmark(i),
                        },
                        theme::ButtonKind::ChromeIcon,
                        Node {
                            height: px(30),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(6),
                            padding: UiRect::axes(px(10), px(2)),
                            border_radius: BorderRadius::all(px(15)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                    ))
                    .with_children(|item| {
                        favicon(item, *bookmark_app, 16.0);
                        wb_text(item, (*label).to_string(), 13.0, ink);
                    });
                }
            });
            // Area halaman.
            win.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ))
            .with_children(|page| {
                if new_tab_page {
                    spawn_new_tab_page(page, asset_server, ui_state);
                } else if matches!(app, Some(4) | Some(5)) {
                    // Web OLT tertanam di tab, bukan aplikasi
                    // desktop terpisah.
                    spawn_embedded_olt_web(page, app.unwrap_or(4), &address, manager);
                } else {
                    spawn_remote_page(page, app, &address, manager, ui_state);
                }
            });
            // Keypad ketik alamat, panel bawah ala keyboard
            // sentuh, hanya saat omnibox diketuk.
            if ui_state.browser_keypad_open {
                win.spawn((
                    Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(12), px(8)),
                        row_gap: px(6),
                        border: UiRect::top(px(1)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.93, 0.94, 0.96)),
                    BorderColor::all(Color::srgb(0.85, 0.86, 0.88)),
                ))
                .with_children(|pad| {
                    for row_chars in ["1234567890.", "abcdefghi", "jklmnopqr", "stuvwxyz-:/"] {
                        pad.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(6),
                            ..default()
                        })
                        .with_children(|row| {
                            for ch in row_chars.chars() {
                                row.spawn((
                                    Button,
                                    Hovered::default(),
                                    UiButton {
                                        action: UiAction::BrowserKey(ch),
                                    },
                                    theme::ButtonKind::ChromeIcon,
                                    Node {
                                        width: px(58),
                                        height: px(44),
                                        border_radius: BorderRadius::all(px(8)),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    BackgroundColor(Color::WHITE),
                                    children![(
                                        Text::new(ch.to_string()),
                                        sans_font(16.0),
                                        TextColor(ink)
                                    )],
                                ));
                            }
                            if row_chars.starts_with('1') {
                                row.spawn((
                                    Button,
                                    Hovered::default(),
                                    UiButton {
                                        action: UiAction::BrowserBackspace,
                                    },
                                    theme::ButtonKind::ChromeIcon,
                                    Node {
                                        width: px(96),
                                        height: px(44),
                                        border_radius: BorderRadius::all(px(8)),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.85, 0.87, 0.90)),
                                ))
                                .with_children(|key| {
                                    chrome_icon(key, asset_server, "backspace", 26.0);
                                });
                            }
                        });
                    }
                });
            }
            // Menu titik tiga melayang kanan atas.
            if ui_state.browser_menu_open {
                win.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(12),
                        top: px(104),
                        width: px(300),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(px(6), px(8)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                    BorderColor::all(Color::srgb(0.85, 0.86, 0.88)),
                    GlobalZIndex(45),
                ))
                .with_children(|menu| {
                    let items: [(UiAction, &str); 4] = [
                        (
                            UiAction::BrowserTab(ui_state.browser_tabs.len()),
                            "Tab baru",
                        ),
                        (UiAction::BrowserHome, "Halaman tab baru"),
                        (UiAction::BrowserReload, "Muat ulang"),
                        (UiAction::BrowserClose, "Keluar dari Krom"),
                    ];
                    for (action, label) in items {
                        menu.spawn((
                            Button,
                            Hovered::default(),
                            UiButton { action },
                            theme::ButtonKind::ChromeIcon,
                            Node {
                                width: percent(100),
                                height: px(42),
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(px(14), px(4)),
                                border_radius: BorderRadius::all(px(8)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                            children![(
                                Text::new(label.to_string()),
                                sans_font(14.5),
                                TextColor(ink)
                            )],
                        ));
                    }
                    if !ui_state.browser_history.is_empty() {
                        menu.spawn((
                            Node {
                                padding: UiRect::axes(px(14), px(6)),
                                ..default()
                            },
                            children![(
                                Text::new(format!(
                                    "Riwayat: {}",
                                    ui_state.browser_history.join(", ")
                                )),
                                sans_font(12.5),
                                TextColor(gray_text)
                            )],
                        ));
                    }
                });
            }
        });
}

/// Halaman tab baru Krom ala Chrome: logo tengah, kotak
/// pencarian pill besar, shortcut perangkat melingkar.
fn spawn_new_tab_page(
    page: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    ui_state: &DeviceUiState,
) {
    let ink = Color::srgb(0.12, 0.13, 0.14);
    let gray_text = Color::srgb(0.38, 0.41, 0.45);
    page.spawn(Node {
        flex_grow: 1.0,
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(22),
        padding: UiRect::all(px(24)),
        ..default()
    })
    .with_children(|ntp| {
        ntp.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(16),
            ..default()
        })
        .with_children(|logo| {
            logo.spawn((
                ImageNode {
                    image: asset_server.load("icons/krom.png"),
                    ..default()
                },
                Node {
                    width: px(84),
                    height: px(84),
                    ..default()
                },
            ));
            wb_text(logo, "Krom".to_string(), 56.0, ink);
        });
        // Kotak pencarian tengah, ketuk membuka keypad omnibox.
        ntp.spawn((
            Button,
            Hovered::default(),
            UiButton {
                action: UiAction::BrowserOmnibox,
            },
            theme::ButtonKind::ChromeIcon,
            Node {
                width: px(600),
                max_width: percent(92),
                height: px(52),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(12),
                padding: UiRect::axes(px(20), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(26)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::srgb(0.85, 0.86, 0.88)),
        ))
        .with_children(|search| {
            chrome_icon(search, asset_server, "search", 22.0);
            let shown = if ui_state.browser_input.is_empty() {
                "Telusuri Krom atau ketik URL perangkat".to_string()
            } else {
                ui_state.browser_input.clone()
            };
            search.spawn((
                Text::new(shown),
                sans_font(15.5),
                TextColor(if ui_state.browser_input.is_empty() {
                    gray_text
                } else {
                    ink
                }),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
        });
        // Shortcut perangkat melingkar ala Chrome.
        ntp.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(10),
            ..default()
        })
        .with_children(|shortcuts| {
            for (i, (label, _, bookmark_app)) in BROWSER_BOOKMARKS.iter().enumerate() {
                shortcuts
                    .spawn((
                        Button,
                        Hovered::default(),
                        UiButton {
                            action: UiAction::BrowserBookmark(i),
                        },
                        theme::ButtonKind::ChromeIcon,
                        Node {
                            width: px(104),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(8),
                            padding: UiRect::axes(px(4), px(10)),
                            border_radius: BorderRadius::all(px(12)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                    ))
                    .with_children(|shortcut| {
                        shortcut
                            .spawn((
                                Node {
                                    width: px(52),
                                    height: px(52),
                                    border_radius: BorderRadius::all(px(26)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.945, 0.953, 0.961)),
                            ))
                            .with_children(|circle| {
                                favicon(circle, *bookmark_app, 30.0);
                            });
                        shortcut.spawn((
                            Text::new((*label).to_string()),
                            sans_font(12.5),
                            TextColor(ink),
                            TextLayout::justify(Justify::Center),
                        ));
                    });
            }
        });
    });
}

/// Halaman remote perangkat non-web / status jaringan.
fn spawn_remote_page(
    page: &mut ChildSpawnerCommands,
    app: Option<usize>,
    address: &str,
    manager: &DeviceManager,
    ui_state: &DeviceUiState,
) {
    let ink = Color::srgb(0.12, 0.13, 0.14);
    let gray_text = Color::srgb(0.38, 0.41, 0.45);
    page.spawn(Node {
        flex_grow: 1.0,
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(36)),
        row_gap: px(14),
        ..default()
    })
    .with_children(|body| {
        match app {
            Some(index) => {
                let Some(target) = DeviceApp::ALL.get(index).copied() else {
                    return;
                };
                wb_text(body, target.title().to_string(), 30.0, ink);
                wb_text(
                    body,
                    format!(
                        "Remote ke {address} berhasil (simulasi offline). \
                         Config di aplikasi ini dinilai logika jaringan."
                    ),
                    15.0,
                    gray_text,
                );
                body.spawn((
                    Button,
                    Hovered::default(),
                    UiButton {
                        action: UiAction::DeviceApp(index),
                    },
                    theme::ButtonKind::ChromeIcon,
                    Node {
                        width: px(300),
                        height: px(44),
                        border_radius: BorderRadius::all(px(22)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.10, 0.45, 0.95)),
                    children![(
                        Text::new(format!("Buka {}", target.title())),
                        sans_font(14.5),
                        TextColor(Color::WHITE)
                    )],
                ));
            }
            None => {
                wb_text(body, "Status Jaringan NOC".to_string(), 30.0, ink);
                wb_text(
                    body,
                    format!(
                        "Gateway {}  LAN {}  DNS {}  ONT online 42",
                        manager.gateway, manager.lan_cidr, manager.dns
                    ),
                    15.0,
                    gray_text,
                );
                wb_text(
                    body,
                    "Ketik IP/hostname perangkat di omnibox, \
                     mis. 192.168.0.88 atau omada.noc.local"
                        .to_string(),
                    14.0,
                    gray_text,
                );
            }
        }
        if !ui_state.browser_history.is_empty() {
            wb_text(
                body,
                format!("Riwayat remote: {}", ui_state.browser_history.join("  |  ")),
                13.0,
                gray_text,
            );
        }
    });
}

/// Web interface OLT FokusHis/EsGeKu tertanam di tab Krom:
/// banner merek, pohon menu kiri, form config kanan. Field
/// memakai DeviceManager yang sama, dinilai simulasi.
fn spawn_embedded_olt_web(
    page: &mut ChildSpawnerCommands,
    index: usize,
    address: &str,
    manager: &DeviceManager,
) {
    let ink = Color::srgb(0.12, 0.13, 0.14);
    let (brand, banner, menus): (&str, Color, [&str; 6]) = if index == 4 {
        (
            "FokusHis OLT Web",
            Color::srgb(0.10, 0.48, 0.22),
            ["System", "OLT", "ONU", "Profile", "VLAN", "DBA"],
        )
    } else {
        (
            "EsGeKu OLT Web GUI",
            Color::srgb(0.30, 0.20, 0.62),
            ["Dashboard", "ONU", "PON", "VLAN", "DBA", "Optical"],
        )
    };
    page.spawn(Node {
        flex_grow: 1.0,
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|web| {
        web.spawn((
            Node {
                width: percent(100),
                height: px(54),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(14),
                padding: UiRect::axes(px(20), px(6)),
                ..default()
            },
            BackgroundColor(banner),
        ))
        .with_children(|head| {
            favicon(head, Some(index), 30.0);
            wb_text(head, brand.to_string(), 21.0, Color::WHITE);
            head.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            wb_text(head, address.to_string(), 14.0, Color::WHITE);
        });
        web.spawn(Node {
            flex_grow: 1.0,
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|body| {
            // Pohon menu kiri web OLT.
            body.spawn((
                Node {
                    width: px(210),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(8), px(12)),
                    row_gap: px(2),
                    border: UiRect::right(px(1)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.96, 0.97, 0.98)),
                BorderColor::all(Color::srgb(0.86, 0.87, 0.89)),
            ))
            .with_children(|tree| {
                for (i, menu) in menus.iter().enumerate() {
                    tree.spawn((
                        Button,
                        Hovered::default(),
                        UiButton {
                            action: UiAction::DeviceMenu(i),
                        },
                        theme::ButtonKind::ChromeIcon,
                        Node {
                            width: percent(100),
                            height: px(40),
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(px(14), px(4)),
                            border_radius: BorderRadius::all(px(8)),
                            ..default()
                        },
                        BackgroundColor(if manager.menu == i {
                            Color::srgb(0.88, 0.92, 0.98)
                        } else {
                            Color::srgba(1.0, 1.0, 1.0, 0.0)
                        }),
                        children![(
                            Text::new((*menu).to_string()),
                            sans_font(14.5),
                            TextColor(ink)
                        )],
                    ));
                }
            });
            // Form config kanan.
            body.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(22)),
                row_gap: px(10),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|form| {
                wb_text(
                    form,
                    format!(
                        "{} — {}",
                        menus.get(manager.menu.min(5)).copied().unwrap_or("Menu"),
                        address
                    ),
                    20.0,
                    ink,
                );
                for (i, field) in FIELDS.iter().take(6).enumerate() {
                    form.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(12),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new(field.label().to_string()),
                            sans_font(14.0),
                            TextColor(ink),
                            Node {
                                width: px(190),
                                ..default()
                            },
                        ));
                        row.spawn((
                            Button,
                            Hovered::default(),
                            UiButton {
                                action: UiAction::DeviceField(i),
                            },
                            theme::ButtonKind::ChromeIcon,
                            Node {
                                width: px(300),
                                height: px(40),
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(px(12), px(4)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(6)),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                            BorderColor::all(Color::srgb(0.78, 0.80, 0.83)),
                            children![(
                                Text::new(manager.field_value(*field).to_string()),
                                sans_font(14.0),
                                TextColor(ink)
                            )],
                        ));
                    });
                }
                form.spawn((
                    Button,
                    Hovered::default(),
                    UiButton {
                        action: UiAction::DeviceApply,
                    },
                    theme::ButtonKind::ChromeIcon,
                    Node {
                        width: px(220),
                        height: px(44),
                        border_radius: BorderRadius::all(px(8)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(banner),
                    children![(
                        Text::new("Apply / Terapkan".to_string()),
                        sans_font(14.5),
                        TextColor(Color::WHITE)
                    )],
                ));
                if !manager.message.is_empty() {
                    wb_text(
                        form,
                        manager.message.clone(),
                        13.5,
                        Color::srgb(0.38, 0.41, 0.45),
                    );
                }
            });
        });
    });
}

fn spawn_monitor_launcher(
    commands: &mut Commands,
    asset_server: &AssetServer,
    locale: &Locale,
    _office: bool,
    _clock: &crate::shift::clock::ShiftClock,
    taskbar_apps: &[TaskbarApp],
    _start_open: bool,
) {
    // Ikon aplikasi perangkat per merek plesetan (gambar sendiri).
    // FokusHis/EsGeKu tidak punya ikon desktop: aslinya
    // disetting lewat web browser, akses hanya remote Krom.
    let device_icons: [(&str, &str); 4] = [
        ("icons/makrobox.png", "MakroBox"),
        ("icons/tepiomada.png", "TepiOmada"),
        ("icons/wahwei-olt.png", "Wahwei OLT"),
        ("icons/zetia-olt.png", "Zetia OLT"),
    ];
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
                padding: UiRect::all(px(theme::SAFE_INSET)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.03, 0.04, 0.05)),
            DeviceUi,
            GlobalZIndex(40),
        ))
        .with_children(|root| {
            // Bezel monitor: bingkai hitam tebal, layar di dalamnya.
            root.spawn((
                Node {
                    width: px(1020),
                    max_width: percent(98),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::new(px(16), px(16), px(16), px(8)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(14)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.05, 0.055, 0.06)),
                BorderColor::all(Color::srgb(0.22, 0.24, 0.26)),
            ))
            .with_children(|bezel| {
                // Layar: desktop JendelaOS.
                bezel
                    .spawn((
                        Node {
                            width: percent(100),
                            height: px(540),
                            max_height: percent(100),
                            flex_direction: FlexDirection::Column,
                            border: UiRect::all(px(1)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.07, 0.32, 0.52)),
                        BorderColor::all(Color::srgb(0.0, 0.0, 0.0)),
                    ))
                    .with_children(|screen| {
                        // Wallpaper polos: lingkaran abstrak tipis kanan.
                        screen.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: px(-120),
                                top: px(-140),
                                width: px(420),
                                height: px(420),
                                border_radius: BorderRadius::all(px(210)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.35, 0.75, 0.95, 0.20)),
                            Pickable::IGNORE,
                        ));
                        screen.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: px(90),
                                bottom: px(30),
                                width: px(240),
                                height: px(240),
                                border_radius: BorderRadius::all(px(120)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.15, 0.85, 0.70, 0.16)),
                            Pickable::IGNORE,
                        ));
                        // Area desktop: ikon aplikasi di kiri.
                        screen
                            .spawn(Node {
                                flex_grow: 1.0,
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(px(18)),
                                row_gap: px(8),
                                ..default()
                            })
                            .with_children(|desktop| {
                                for chunk in device_icons.chunks(3) {
                                    desktop
                                        .spawn(Node {
                                            flex_direction: FlexDirection::Row,
                                            column_gap: px(10),
                                            ..default()
                                        })
                                        .with_children(|row| {
                                            for (path, label) in chunk {
                                                let index = device_icons
                                                    .iter()
                                                    .position(|(_, l)| l == label)
                                                    .unwrap_or(0);
                                                desktop_icon(
                                                    row,
                                                    UiAction::DeviceApp(index),
                                                    asset_server.load(*path),
                                                    (*label).to_string(),
                                                );
                                            }
                                        });
                                }
                                desktop
                                    .spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(10),
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        desktop_icon(
                                            row,
                                            UiAction::BrowserOpen,
                                            asset_server.load("icons/krom.png"),
                                            "Krom".to_string(),
                                        );
                                        desktop_icon(
                                            row,
                                            UiAction::OpenTerminal,
                                            asset_server.load("icons/terminal.png"),
                                            locale.t("monitor.terminal"),
                                        );
                                        desktop_icon(
                                            row,
                                            UiAction::StoreOpen,
                                            asset_server.load("icons/store.png"),
                                            locale.t("monitor.store"),
                                        );
                                    });
                            });
                        // Taskbar bawah: aplikasi berjalan + jam 24 jam.
                        screen
                            .spawn((
                                Node {
                                    width: percent(100),
                                    min_height: px(54),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: px(10),
                                    padding: UiRect::axes(px(10), px(6)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.05, 0.10, 0.16)),
                            ))
                            .with_children(|bar| {
                                // Chip dinamis: hanya aplikasi yang
                                // sedang berjalan. Ketuk chip untuk
                                // pindah/minimize, x untuk menutup.
                                for (i, app) in taskbar_apps.iter().enumerate() {
                                    bar.spawn((
                                        Node {
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: px(4),
                                            padding: UiRect::axes(px(6), px(4)),
                                            border_radius: BorderRadius::all(px(8)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                                    ))
                                    .with_children(|chip| {
                                        chip.spawn((
                                            Button,
                                            Hovered::default(),
                                            UiButton {
                                                action: UiAction::TaskbarApp(i),
                                            },
                                            theme::ButtonKind::Desktop,
                                            Node {
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                column_gap: px(7),
                                                padding: UiRect::axes(px(8), px(6)),
                                                border_radius: BorderRadius::all(px(6)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                                        ))
                                        .with_children(
                                            |btn| {
                                                btn.spawn(theme::led_dot(theme::OK));
                                                text(btn, app.label.clone(), 13.0, Color::WHITE);
                                            },
                                        );
                                        chip.spawn((
                                            Button,
                                            Hovered::default(),
                                            UiButton {
                                                action: UiAction::TaskbarClose(i),
                                            },
                                            theme::ButtonKind::Desktop,
                                            Node {
                                                width: px(26),
                                                height: px(26),
                                                border_radius: BorderRadius::all(px(13)),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                                            children![(
                                                Text::new("×".to_string()),
                                                theme::font(14.0),
                                                TextColor(Color::WHITE)
                                            )],
                                        ));
                                    });
                                }
                                bar.spawn(Node {
                                    flex_grow: 1.0,
                                    ..default()
                                });
                                text(bar, real_clock_24h(), 16.0, Color::WHITE);
                            });
                    });
                // Dagu bezel: merek plesetan + LED daya.
                bezel
                    .spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: px(8),
                        padding: UiRect::top(px(6)),
                        ..default()
                    })
                    .with_children(|chin| {
                        text(
                            chin,
                            "NOCView 24".to_string(),
                            12.0,
                            Color::srgb(0.55, 0.58, 0.62),
                        );
                        chin.spawn(theme::led_dot(theme::OK));
                    });
            });
            // Stand monitor: leher + alas.
            root.spawn((
                Node {
                    width: px(130),
                    height: px(30),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.075, 0.08)),
            ));
            root.spawn((
                Node {
                    width: px(300),
                    height: px(14),
                    border_radius: BorderRadius::all(px(7)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.09, 0.095, 0.10)),
            ));
        });
}

/// Font sans (Noto Sans, OFL) untuk aplikasi perangkat, meniru
/// tipografi sans aplikasi asli, bukan monospace bawaan.
static SANS_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();

fn sans_font(size: f32) -> TextFont {
    let mut font = theme::font(size);
    if let Some(handle) = SANS_FONT.get() {
        font.font = bevy::text::FontSource::Handle(handle.clone());
    }
    font
}

/// Ikon desktop/Krom dimuat di awal agar klik pertama membuka monitor
/// tidak menunggu decode PNG di jalur klik.
#[derive(Resource, Default)]
struct PreloadedIcons {
    #[allow(dead_code)]
    handles: Vec<Handle<Image>>,
}

fn preload_icons(asset_server: Res<AssetServer>, mut preloaded: ResMut<PreloadedIcons>) {
    // Hanya logo + ikon desktop: 19 PNG bersamaan saat startup
    // adalah decode+upload tekstur beruntun sebelum layar pertama
    // di HP lemah. Ikon toolbar Krom dimuat malas saat Krom dibuka
    // (asset_server.load di spawn-nya, ter-cache sesudahnya).
    const ICONS: [&str; 8] = [
        "icons/logo-it-sims.png",
        "icons/makrobox.png",
        "icons/tepiomada.png",
        "icons/wahwei-olt.png",
        "icons/zetia-olt.png",
        "icons/krom.png",
        "icons/terminal.png",
        "icons/store.png",
    ];
    preloaded.handles = ICONS.iter().map(|path| asset_server.load(*path)).collect();
}

fn load_sans_font(asset_server: Res<AssetServer>) {
    let _ = SANS_FONT.set(asset_server.load("fonts/NotoSans-Regular.ttf"));
}

fn wb_text(parent: &mut ChildSpawnerCommands, value: String, size: f32, color: Color) {
    parent.spawn((Text::new(value), sans_font(size), TextColor(color)));
}

fn wb_button(
    parent: &mut ChildSpawnerCommands,
    action: UiAction,
    label: String,
    width: f32,
    bg: Color,
    fg: Color,
) {
    parent.spawn((
        Button,
        Hovered::default(),
        UiButton { action },
        theme::ButtonKind::Light,
        Node {
            width: px(width),
            min_height: px(30),
            padding: UiRect::axes(px(8), px(3)),
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(Color::srgb(0.82, 0.84, 0.86)),
        children![(Text::new(label), sans_font(13.0), TextColor(fg))],
    ));
}

fn menu_icon(menu: &str) -> &'static str {
    // Ikon garis biru WinBox digambar ulang sebagai chip singkatan
    // ASCII buatan sendiri, bukan aset MikroTik.
    match menu {
        "Quick Set" => "QS",
        "WiFi" => "Wi",
        "Interfaces" => "If",
        "WireGuard" => "WG",
        "Bridge" => "Br",
        "PPP" => "PP",
        "Switch" => "Sw",
        "Mesh" => "Me",
        m if m.starts_with("IP >") => "v4",
        "IPv6" => "v6",
        "MPLS" => "MP",
        "Routing" => "Rt",
        m if m.starts_with("System") => "Sy",
        "Queues" => "Qu",
        "Dot1X" => "1X",
        "Files" => "Fi",
        "Log" => "Lo",
        "New Terminal" => ">_",
        "Dashboard" => "Db",
        "Devices" | "ONU" | "ONT List" => "Dv",
        "Clients" => "Cl",
        m if m.contains("PON") => "PN",
        m if m.contains("VLAN") => "VL",
        m if m.contains("Optical") || m.contains("Redaman") => "Op",
        _ => "--",
    }
}

/// Tombol datar tanpa kotak, gaya baris menu/toolbar WinBox 4.
#[allow(clippy::too_many_arguments)]
fn wb_flat(
    parent: &mut ChildSpawnerCommands,
    action: UiAction,
    label: String,
    width: f32,
    height: f32,
    selected: bool,
    fg: Color,
    size: f32,
) {
    parent.spawn((
        Button,
        Hovered::default(),
        UiButton { action },
        if selected {
            theme::ButtonKind::FlatLightSelected
        } else {
            theme::ButtonKind::FlatLight
        },
        Node {
            width: px(width),
            min_height: px(height),
            padding: UiRect::axes(px(6), px(2)),
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
        children![(
            Text::new(label),
            sans_font(size),
            TextColor(fg),
            TextLayout::no_wrap()
        )],
    ));
}

/// Baris sidebar WinBox 4: chip ikon biru kecil + label + chevron.
#[allow(clippy::too_many_arguments)]
fn wb_menu_row(
    parent: &mut ChildSpawnerCommands,
    action: UiAction,
    icon: &str,
    label: String,
    selected: bool,
    indent: bool,
    chevron: bool,
    fg: Color,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            UiButton { action },
            if selected {
                theme::ButtonKind::FlatLightSelected
            } else {
                theme::ButtonKind::FlatLight
            },
            Node {
                width: percent(100),
                min_height: px(30),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(8),
                padding: UiRect::new(px(if indent { 30 } else { 10 }), px(8), px(2), px(2)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
        ))
        .with_children(|row| {
            // Ikon garis digambar ulang dari node UI (bukan chip
            // singkatan, bukan aset vendor): bingkai + garis/dots.
            row.spawn((
                Node {
                    width: px(20),
                    height: px(20),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: px(2),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                BorderColor::all(Color::srgb(0.20, 0.45, 0.85)),
            ))
            .with_children(|glyph| {
                let line = Color::srgb(0.20, 0.45, 0.85);
                // Pola garis beda per jenis menu, meniru ikon garis
                // aplikasi asli (wifi, port, tabel, grafik, globe).
                let widths: &[f32] = match icon {
                    "Wi" | "Me" => &[13.0, 9.0, 4.0],
                    "If" | "Sw" | "Br" | "Dv" | "PN" => &[4.0, 4.0, 4.0],
                    "Db" | "Cl" => &[12.0, 12.0, 12.0],
                    "v4" | "v6" | "VL" | "Rt" => &[13.0, 6.0, 13.0],
                    "Fi" | "Lo" | "Qu" => &[9.0, 12.0, 7.0],
                    "Op" => &[4.0, 10.0, 4.0],
                    ">_" => &[6.0, 11.0],
                    "QS" => &[12.0, 5.0],
                    _ => &[11.0, 7.0],
                };
                for w in widths {
                    glyph.spawn((
                        Node {
                            width: px(*w),
                            height: px(2),
                            border_radius: BorderRadius::all(px(1)),
                            ..default()
                        },
                        BackgroundColor(line),
                    ));
                }
            });
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                children![(
                    Text::new(label),
                    sans_font(13.0),
                    TextColor(if selected {
                        Color::srgb(0.10, 0.16, 0.28)
                    } else {
                        fg
                    }),
                    TextLayout::no_wrap()
                )],
            ));
            if chevron {
                wb_text(row, ">".into(), 13.0, fg);
            }
        });
}

/// Toolbar tabel WinBox 4: teks datar, Find/Filter di kanan.
fn wb_table_toolbar(parent: &mut ChildSpawnerCommands, ink: Color) {
    let dim = Color::srgb(0.62, 0.64, 0.67);
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(2),
            padding: UiRect::axes(px(6), px(2)),
            ..default()
        })
        .with_children(|tools| {
            wb_flat(
                tools,
                UiAction::DeviceApply,
                "+ New".into(),
                62.0,
                28.0,
                false,
                ink,
                13.0,
            );
            wb_flat(
                tools,
                UiAction::DeviceApply,
                "> Enable".into(),
                76.0,
                28.0,
                false,
                dim,
                13.0,
            );
            wb_flat(
                tools,
                UiAction::DeviceApply,
                "|| Disable".into(),
                82.0,
                28.0,
                false,
                dim,
                13.0,
            );
            wb_flat(
                tools,
                UiAction::DeviceApply,
                "x Remove".into(),
                82.0,
                28.0,
                false,
                dim,
                13.0,
            );
            wb_flat(
                tools,
                UiAction::DeviceApply,
                "Comment".into(),
                84.0,
                28.0,
                false,
                dim,
                13.0,
            );
            tools.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            wb_flat(
                tools,
                UiAction::DeviceApply,
                "Find".into(),
                56.0,
                28.0,
                false,
                ink,
                13.0,
            );
            wb_flat(
                tools,
                UiAction::DeviceApply,
                "Filter".into(),
                62.0,
                28.0,
                false,
                ink,
                13.0,
            );
        });
}

/// Header kolom tabel dengan pemisah vertikal tipis.
fn wb_table_header(parent: &mut ChildSpawnerCommands, cols: &[(&str, f32)], ink: Color) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                border: UiRect::vertical(px(1)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.933, 0.941, 0.949)),
            BorderColor::all(Color::srgb(0.82, 0.84, 0.86)),
        ))
        .with_children(|head| {
            for (col, width) in cols {
                head.spawn((
                    Node {
                        width: px(*width),
                        min_height: px(26),
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(8), px(3)),
                        border: UiRect::right(px(1)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.86, 0.87, 0.89)),
                    children![(
                        Text::new((*col).to_string()),
                        theme::font(12.0),
                        TextColor(ink)
                    )],
                ));
            }
        });
}

/// Baris tabel padat gaya WinBox: flag, nama berikon, detail.
fn wb_table_row(parent: &mut ChildSpawnerCommands, row: &str, ink: Color) {
    let (name, detail) = match row.split_once(['|', ' ']) {
        Some((n, d)) => (n.to_string(), d.trim().to_string()),
        None => (row.to_string(), String::new()),
    };
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BorderColor::all(Color::srgb(0.90, 0.91, 0.92)),
        ))
        .with_children(|r| {
            r.spawn((
                Node {
                    width: px(44),
                    min_height: px(26),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(8), px(3)),
                    border: UiRect::right(px(1)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.90, 0.91, 0.92)),
                children![(
                    Text::new("R".to_string()),
                    theme::font(12.0),
                    TextColor(ink)
                )],
            ));
            r.spawn((
                Node {
                    width: px(196),
                    min_height: px(26),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(7),
                    padding: UiRect::axes(px(8), px(3)),
                    border: UiRect::right(px(1)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.90, 0.91, 0.92)),
            ))
            .with_children(|cell| {
                cell.spawn((
                    Node {
                        width: px(14),
                        height: px(10),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(2)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.10, 0.45, 0.85)),
                ));
                wb_text(cell, name, 13.0, ink);
            });
            for cell in detail.split('|') {
                r.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_height: px(26),
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(8), px(3)),
                        border: UiRect::right(px(1)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.90, 0.91, 0.92)),
                    children![(
                        Text::new(cell.trim().to_string()),
                        theme::font(13.0),
                        TextColor(ink),
                        TextLayout::no_wrap()
                    )],
                ));
            }
        });
}

/// Footer jendela anak: kotak jumlah + Live.
fn wb_child_footer(parent: &mut ChildSpawnerCommands, count: usize, ink: Color) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                border: UiRect::top(px(1)),
                ..default()
            },
            BorderColor::all(Color::srgb(0.85, 0.86, 0.88)),
        ))
        .with_children(|foot| {
            foot.spawn((
                Node {
                    width: px(52),
                    min_height: px(26),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::right(px(1)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.93, 0.94, 0.95)),
                BorderColor::all(Color::srgb(0.85, 0.86, 0.88)),
                children![(
                    Text::new(count.to_string()),
                    theme::font(12.0),
                    TextColor(ink)
                )],
            ));
            foot.spawn((
                Node {
                    width: px(76),
                    min_height: px(26),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(10), px(3)),
                    border: UiRect::right(px(1)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.85, 0.86, 0.88)),
                children![(
                    Text::new("> Live".to_string()),
                    theme::font(12.0),
                    TextColor(ink)
                )],
            ));
        });
}

/// Layar aplikasi perangkat meniru tata letak WinBox 4.5 dari
/// screenshot resmi manual MikroTik (Configuration interface):
/// sidebar ramping #eef0f2 berlogo di kiri penuh, toolbar hanya di
/// atas work area, work area abu #acb2b7, jendela anak putih
/// melayang bertab, tabel padat, panel Configuration kanan,
/// resources bar bawah. Nama/ikon plesetan digambar ulang.
/// TepiOmada/OLT memakai kerangka sama dengan aksen warnanya.
#[allow(clippy::too_many_arguments)]
fn spawn_app_window(
    commands: &mut Commands,
    manager: &DeviceManager,
    locale: &Locale,
    scroll: usize,
    safe_mode: bool,
    keypad_open: bool,
    flyout: Option<usize>,
    window_offset: (i32, i32),
    window_front: bool,
) {
    let makro = manager.app == DeviceApp::MakroBox;
    // Warna sampel screenshot resmi WinBox 4.
    let sidebar_bg = if makro {
        Color::srgb(0.933, 0.941, 0.949)
    } else if manager.app == DeviceApp::TepiOmada {
        Color::srgb(0.10, 0.35, 0.30)
    } else {
        Color::srgb(0.12, 0.16, 0.24)
    };
    let sidebar_fg = if makro {
        Color::srgb(0.15, 0.16, 0.18)
    } else {
        Color::WHITE
    };
    let work_bg = Color::srgb(0.675, 0.698, 0.718);
    let ink = Color::srgb(0.13, 0.14, 0.16);
    let menu_name = manager
        .app
        .menus()
        .get(manager.menu)
        .copied()
        .unwrap_or("Menu");
    let rows = manager.menu_rows();
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                flex_direction: FlexDirection::Row,
                ..default()
            },
            BackgroundColor(work_bg),
            DeviceUi,
            GlobalZIndex(40),
        ))
        .with_children(|root| {
            // Sidebar penuh kiri: logo + menu + ganti aplikasi.
            root.spawn((
                Node {
                    width: px(154),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.0,
                    padding: UiRect::axes(px(4), px(8)),
                    ..default()
                },
                BackgroundColor(sidebar_bg),
            ))
            .with_children(|side| {
                side.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(7),
                    padding: UiRect::axes(px(8), px(4)),
                    ..default()
                })
                .with_children(|logo| {
                    logo.spawn((
                        Node {
                            width: px(24),
                            height: px(24),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(5)),
                            ..default()
                        },
                        BorderColor::all(sidebar_fg),
                        children![(
                            Text::new("M".to_string()),
                            theme::font(14.0),
                            TextColor(sidebar_fg)
                        )],
                    ));
                    wb_text(
                        logo,
                        if makro {
                            "MAKROTRIK".into()
                        } else {
                            manager
                                .app
                                .title()
                                .split(" - ")
                                .next()
                                .unwrap_or("")
                                .to_uppercase()
                        },
                        13.0,
                        sidebar_fg,
                    );
                });
                side.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                })
                .with_children(|scroll_row| {
                    wb_flat(
                        scroll_row,
                        UiAction::DeviceScroll(-6),
                        "^".into(),
                        34.0,
                        22.0,
                        false,
                        sidebar_fg,
                        13.0,
                    );
                    wb_flat(
                        scroll_row,
                        UiAction::DeviceScroll(6),
                        "v".into(),
                        34.0,
                        22.0,
                        false,
                        sidebar_fg,
                        13.0,
                    );
                });
                // Sidebar WinBox 4: hanya menu induk, submenu
                // IP/System muncul sebagai flyout di kanan sidebar.
                let parents: [(Option<usize>, &str, Option<usize>); 17] = [
                    (Some(0), "Quick Set", None),
                    (Some(1), "WiFi", None),
                    (Some(2), "Interfaces", None),
                    (Some(3), "WireGuard", None),
                    (Some(4), "Bridge", None),
                    (Some(5), "PPP", None),
                    (Some(6), "Switch", None),
                    (Some(7), "Mesh", None),
                    (None, "IP", Some(0)),
                    (Some(14), "IPv6", None),
                    (Some(15), "MPLS", None),
                    (Some(16), "Routing", None),
                    (None, "System", Some(1)),
                    (Some(19), "Queues", None),
                    (Some(20), "Dot1X", None),
                    (Some(21), "Files", None),
                    (Some(22), "Log", None),
                ];
                for (index, label, group) in parents.iter().skip(scroll).take(17) {
                    let action = match group {
                        Some(g) => UiAction::DeviceFlyout(*g),
                        None => UiAction::DeviceMenu(index.unwrap_or(23)),
                    };
                    let selected = index == &Some(manager.menu)
                        || (group == &Some(0) && (8..=13).contains(&manager.menu))
                        || (group == &Some(1) && (17..=18).contains(&manager.menu));
                    wb_menu_row(
                        side,
                        action,
                        menu_icon(label),
                        (*label).to_string(),
                        selected,
                        false,
                        group.is_some(),
                        sidebar_fg,
                    );
                }
                wb_menu_row(
                    side,
                    UiAction::DeviceMenu(23),
                    ">_",
                    "New Terminal".to_string(),
                    manager.menu == 23,
                    false,
                    false,
                    sidebar_fg,
                );
                side.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                });
                // Ganti aplikasi hanya lewat desktop monitor/taskbar.
            });
            // Kolom kanan: toolbar, work area, resources bar.
            root.spawn(Node {
                flex_grow: 1.0,
                height: percent(100),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|right| {
                // Toolbar atas WinBox 4, hanya di atas work area.
                right
                    .spawn((
                        Node {
                            width: percent(100),
                            min_height: px(36),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(10),
                            padding: UiRect::axes(px(12), px(3)),
                            border: UiRect::bottom(px(1)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.933, 0.941, 0.949)),
                        BorderColor::all(Color::srgb(0.82, 0.84, 0.86)),
                    ))
                    .with_children(|bar| {
                        wb_text(bar, "Workspace:".into(), 13.0, ink);
                        bar.spawn((
                            Node {
                                width: px(150),
                                min_height: px(26),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                padding: UiRect::axes(px(8), px(2)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(4)),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                            BorderColor::all(Color::srgb(0.78, 0.80, 0.83)),
                        ))
                        .with_children(|ws| {
                            wb_text(ws, "<own>".into(), 13.0, ink);
                            wb_text(ws, "v".into(), 12.0, ink);
                        });
                        wb_text(bar, "[] 1".into(), 13.0, ink);
                        wb_text(bar, "Search".into(), 13.0, ink);
                        bar.spawn(Node {
                            flex_grow: 1.0,
                            ..default()
                        });
                        wb_text(bar, "<-  ->".into(), 13.0, ink);
                        wb_text(bar, "Safe Mode".into(), 13.0, ink);
                        // Saklar Safe Mode gaya WinBox 4.
                        bar.spawn((
                            Button,
                            Hovered::default(),
                            UiButton {
                                action: UiAction::DeviceSafeMode,
                            },
                            theme::ButtonKind::FlatLight,
                            Node {
                                width: px(46),
                                min_height: px(24),
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(px(3), px(2)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(12)),
                                justify_content: if safe_mode {
                                    JustifyContent::FlexEnd
                                } else {
                                    JustifyContent::FlexStart
                                },
                                ..default()
                            },
                            BackgroundColor(if safe_mode {
                                Color::srgb(0.35, 0.75, 0.45)
                            } else {
                                Color::srgb(0.82, 0.84, 0.86)
                            }),
                            BorderColor::all(Color::srgb(0.70, 0.72, 0.75)),
                            children![(
                                Node {
                                    width: px(18),
                                    height: px(18),
                                    border_radius: BorderRadius::all(px(9)),
                                    ..default()
                                },
                                BackgroundColor(Color::WHITE)
                            )],
                        ));
                        wb_flat(
                            bar,
                            UiAction::DeviceClose,
                            "Disconnect".into(),
                            96.0,
                            30.0,
                            false,
                            ink,
                            13.0,
                        );
                        wb_text(bar, "=".into(), 16.0, ink);
                    });
                // Work area abu + jendela anak melayang.
                right
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(px(12)),
                            row_gap: px(12),
                            ..default()
                        },
                        BackgroundColor(work_bg),
                    ))
                    .with_children(|work| {
                        // Jendela anak kedua: Addresses, seperti
                        // komposisi screenshot resmi WinBox 4.
                        if makro {
                            work.spawn((
                                Node {
                                    width: px(640),
                                    max_width: percent(96),
                                    margin: UiRect::left(px(96)),
                                    flex_direction: FlexDirection::Column,
                                    border: UiRect::all(px(1)),
                                    ..default()
                                },
                                BackgroundColor(Color::WHITE),
                                BorderColor::all(Color::srgb(0.62, 0.65, 0.68)),
                            ))
                            .with_children(|win| {
                                win.spawn((
                                    Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: px(8),
                                        padding: UiRect::axes(px(10), px(5)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.86, 0.89, 0.92)),
                                ))
                                .with_children(|title| {
                                    title.spawn((
                                        Node {
                                            width: px(14),
                                            height: px(10),
                                            border: UiRect::all(px(1)),
                                            border_radius: BorderRadius::all(px(2)),
                                            ..default()
                                        },
                                        BorderColor::all(Color::srgb(0.10, 0.45, 0.85)),
                                    ));
                                    wb_text(title, "Addresses".into(), 14.0, ink);
                                    title.spawn(Node {
                                        flex_grow: 1.0,
                                        ..default()
                                    });
                                    wb_text(title, "[]  x".into(), 13.0, ink);
                                });
                                wb_table_toolbar(win, ink);
                                wb_table_header(
                                    win,
                                    &[
                                        (">", 44.0),
                                        ("Address", 196.0),
                                        ("Network", 170.0),
                                        ("Interface", 130.0),
                                        ("VRF", 96.0),
                                    ],
                                    ink,
                                );
                                wb_table_row(
                                    win,
                                    &format!("{}|LAN|bridge1|main", manager.lan_cidr),
                                    ink,
                                );
                                wb_table_row(win, "100.64.0.2/30|PPPoE|pppoe-out1|main", ink);
                                wb_child_footer(win, 2, ink);
                            });
                        }
                        // Jendela anak utama menu aktif: bisa
                        // digeser (offset), ditumpuk, ber-bayangan.
                        work.spawn((
                            Node {
                                flex_grow: 1.0,
                                margin: UiRect::new(
                                    px(window_offset.0 as f32),
                                    px(0),
                                    px(window_offset.1 as f32),
                                    px(0),
                                ),
                                flex_direction: FlexDirection::Column,
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                            BorderColor::all(Color::srgb(0.62, 0.65, 0.68)),
                            GlobalZIndex(if window_front { 42 } else { 41 }),
                            BoxShadow(vec![ShadowStyle {
                                color: Color::srgba(0.0, 0.0, 0.0, 0.35),
                                x_offset: px(6),
                                y_offset: px(6),
                                spread_radius: px(0),
                                blur_radius: px(12),
                            }]),
                        ))
                        .with_children(|win| {
                            // Bar tab jendela anak.
                            win.spawn((
                                Node {
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: px(2),
                                    padding: UiRect::new(px(6), px(6), px(4), px(0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.86, 0.89, 0.92)),
                            ))
                            .with_children(|tabs| {
                                tabs.spawn((
                                    Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: px(7),
                                        padding: UiRect::axes(px(10), px(6)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.78, 0.86, 0.94)),
                                ))
                                .with_children(|tab| {
                                    tab.spawn((
                                        Node {
                                            width: px(14),
                                            height: px(10),
                                            border: UiRect::all(px(1)),
                                            border_radius: BorderRadius::all(px(2)),
                                            ..default()
                                        },
                                        BorderColor::all(Color::srgb(0.10, 0.45, 0.85)),
                                    ));
                                    wb_text(tab, menu_name.to_string(), 14.0, ink);
                                    wb_text(tab, "v".into(), 11.0, ink);
                                });
                                let extra_tabs: &[&str] = if menu_name == "Interfaces" {
                                    &[
                                        "Interface",
                                        "Ethernet",
                                        "EoIP Tunnel",
                                        "IP Tunnel",
                                        "GRE Tunnel",
                                        "VLAN",
                                        "VXLAN",
                                        "VRRP",
                                        "MACsec",
                                        "Bonding",
                                        "LTE",
                                    ]
                                } else {
                                    &["Status", "Log"]
                                };
                                for tab in extra_tabs {
                                    tabs.spawn((
                                        Node {
                                            padding: UiRect::axes(px(10), px(6)),
                                            ..default()
                                        },
                                        children![(
                                            Text::new((*tab).to_string()),
                                            theme::font(13.0),
                                            TextColor(ink)
                                        )],
                                    ));
                                }
                                tabs.spawn(Node {
                                    flex_grow: 1.0,
                                    ..default()
                                });
                                for (label, action) in [
                                    ("<", UiAction::DeviceWindowMove(-24, 0)),
                                    (">", UiAction::DeviceWindowMove(24, 0)),
                                    ("^", UiAction::DeviceWindowMove(0, -18)),
                                    ("v", UiAction::DeviceWindowMove(0, 18)),
                                    ("Tumpuk", UiAction::DeviceWindowFront),
                                ] {
                                    wb_flat(
                                        tabs,
                                        action,
                                        label.into(),
                                        52.0,
                                        28.0,
                                        false,
                                        ink,
                                        12.0,
                                    );
                                }
                                wb_text(tabs, "[]  x".into(), 13.0, ink);
                            });
                            // Badan jendela: tabel + panel Configuration.
                            win.spawn(Node {
                                flex_grow: 1.0,
                                flex_direction: FlexDirection::Row,
                                ..default()
                            })
                            .with_children(|body| {
                                body.spawn(Node {
                                    flex_grow: 1.0,
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                })
                                .with_children(|table| {
                                    wb_table_toolbar(table, ink);
                                    if menu_name == "Interfaces" {
                                        wb_table_header(
                                            table,
                                            &[
                                                (">", 44.0),
                                                ("Name", 196.0),
                                                ("Type", 110.0),
                                                ("Actual MTU", 110.0),
                                                ("Tx", 110.0),
                                                ("Rx", 110.0),
                                            ],
                                            ink,
                                        );
                                    } else {
                                        wb_table_header(
                                            table,
                                            &[(">", 44.0), ("Name", 196.0), ("Detail", 320.0)],
                                            ink,
                                        );
                                    }
                                    for row in &rows {
                                        wb_table_row(table, row, ink);
                                    }
                                    if menu_name == "New Terminal" || menu_name == "Terminal" {
                                        for line in
                                            manager.terminal_output.iter().rev().take(5).rev()
                                        {
                                            wb_text(
                                                table,
                                                line.clone(),
                                                13.0,
                                                Color::srgb(0.05, 0.35, 0.10),
                                            );
                                        }
                                    }
                                    table.spawn(Node {
                                        flex_grow: 1.0,
                                        ..default()
                                    });
                                    wb_child_footer(table, rows.len(), ink);
                                });
                                // Panel Configuration kanan, seperti
                                // jendela Interfaces di referensi.
                                body.spawn((
                                    Node {
                                        width: px(306),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(6),
                                        padding: UiRect::all(px(12)),
                                        border: UiRect::left(px(1)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.96, 0.97, 0.98)),
                                    BorderColor::all(Color::srgb(0.85, 0.86, 0.88)),
                                ))
                                .with_children(|panel| {
                                    wb_text(panel, "Configuration".into(), 14.0, ink);
                                    wb_text(panel, "Detect Internet".into(), 13.0, ink);
                                    for chunk in FIELDS.chunks(2) {
                                        panel
                                            .spawn(Node {
                                                flex_direction: FlexDirection::Row,
                                                column_gap: px(5),
                                                ..default()
                                            })
                                            .with_children(|row| {
                                                for field in chunk {
                                                    let index = FIELDS
                                                        .iter()
                                                        .position(|f| f == field)
                                                        .unwrap_or(0);
                                                    wb_button(
                                                        row,
                                                        UiAction::DeviceField(index),
                                                        format!(
                                                            "{}: {}",
                                                            field.label(),
                                                            manager.field_value(*field)
                                                        ),
                                                        138.0,
                                                        if *field == manager.focus {
                                                            Color::srgb(0.85, 0.92, 0.98)
                                                        } else {
                                                            Color::WHITE
                                                        },
                                                        ink,
                                                    );
                                                }
                                            });
                                    }
                                    panel
                                        .spawn(Node {
                                            flex_direction: FlexDirection::Row,
                                            column_gap: px(6),
                                            ..default()
                                        })
                                        .with_children(|row| {
                                            wb_button(
                                                row,
                                                UiAction::DeviceApply,
                                                "OK / Terapkan".into(),
                                                138.0,
                                                Color::srgb(0.85, 0.95, 0.88),
                                                ink,
                                            );
                                            wb_button(
                                                row,
                                                UiAction::DeviceTerminalRun,
                                                "Terminal".into(),
                                                138.0,
                                                Color::WHITE,
                                                ink,
                                            );
                                        });
                                    if !manager.message.is_empty() {
                                        wb_text(
                                            panel,
                                            manager.message.clone(),
                                            13.0,
                                            if manager.applied {
                                                Color::srgb(0.05, 0.45, 0.15)
                                            } else {
                                                Color::srgb(0.75, 0.30, 0.05)
                                            },
                                        );
                                    }
                                    let _ = locale;
                                });
                            });
                        });
                    });
                // Resources bar bawah WinBox 4.
                right
                    .spawn((
                        Node {
                            width: percent(100),
                            min_height: px(26),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(16),
                            padding: UiRect::axes(px(12), px(3)),
                            border: UiRect::top(px(1)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.97, 0.97, 0.98)),
                        BorderColor::all(Color::srgb(0.82, 0.84, 0.86)),
                    ))
                    .with_children(|bar| {
                        wb_text(
                            bar,
                            format!(
                                "{}  {}  arm64 / MakroTrik hAP ac3 / MakroOS 7.x",
                                manager.identity, manager.lan_cidr
                            ),
                            12.0,
                            ink,
                        );
                        wb_text(bar, "CPU 1%".into(), 12.0, ink);
                        wb_text(bar, "416.3 MiB / 95.7 MiB / 512.0 MiB".into(), 12.0, ink);
                        wb_text(bar, "03:33:07".into(), 12.0, ink);
                        if safe_mode {
                            wb_text(
                                bar,
                                "Safe Mode aktif".into(),
                                12.0,
                                Color::srgb(0.05, 0.45, 0.15),
                            );
                        }
                    });
            });
            // Flyout submenu IP/System di kanan sidebar.
            if let Some(group) = flyout {
                let subs: &[(usize, &str)] = if group == 0 {
                    &[
                        (8, "Addresses"),
                        (9, "DHCP Server"),
                        (10, "DHCP Client"),
                        (11, "DNS"),
                        (12, "Firewall"),
                        (13, "Routes"),
                    ]
                } else {
                    &[(17, "Identity"), (18, "Resources")]
                };
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(154),
                        top: px(if group == 0 { 300 } else { 430 }),
                        width: px(190),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(px(6), px(8)),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                    BorderColor::all(Color::srgb(0.78, 0.80, 0.83)),
                    GlobalZIndex(45),
                ))
                .with_children(|panel| {
                    for (index, label) in subs {
                        wb_menu_row(
                            panel,
                            UiAction::DeviceMenu(*index),
                            menu_icon(label),
                            (*label).to_string(),
                            *index == manager.menu,
                            false,
                            false,
                            ink,
                        );
                    }
                });
            }
            // Dialog edit/keypad sentuh di atas work area.
            if keypad_open {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(24),
                        bottom: px(44),
                        width: px(452),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        padding: UiRect::all(px(12)),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                    BorderColor::all(Color::srgb(0.62, 0.65, 0.68)),
                    GlobalZIndex(50),
                ))
                .with_children(|dialog| {
                    wb_text(
                        dialog,
                        format!(
                            "{}: {}",
                            manager.focus.label(),
                            manager.field_value(manager.focus)
                        ),
                        14.0,
                        ink,
                    );
                    for keys in ["1234567890./-", "qwertyuiop", "asdfghjkl@_", "zxcvbnm "] {
                        dialog
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: px(3),
                                ..default()
                            })
                            .with_children(|row| {
                                for ch in keys.chars() {
                                    wb_button(
                                        row,
                                        UiAction::DeviceKey(ch),
                                        ch.to_string(),
                                        30.0,
                                        Color::srgb(0.96, 0.96, 0.97),
                                        ink,
                                    );
                                }
                            });
                    }
                    dialog
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(6),
                            ..default()
                        })
                        .with_children(|row| {
                            wb_button(
                                row,
                                UiAction::DeviceBackspace,
                                "Hapus".into(),
                                100.0,
                                Color::WHITE,
                                ink,
                            );
                            wb_button(
                                row,
                                UiAction::DeviceClear,
                                "Bersihkan".into(),
                                120.0,
                                Color::WHITE,
                                ink,
                            );
                            wb_button(
                                row,
                                UiAction::DeviceApply,
                                "OK / Terapkan".into(),
                                150.0,
                                Color::srgb(0.85, 0.95, 0.88),
                                ink,
                            );
                        });
                });
            }
        });
}

/// Palet + kerangka per aplikasi vendor, disampel dari screenshot/
/// dokumentasi resmi masing-masing. Tiap aplikasi beda tata letak:
/// TepiOmada (Omada: rail ikon teal, top bar site, kartu widget),
/// Wahwei (iMaster NCE: header navy, alarm severity, topologi),
/// Zetia (NetNumen: menu bar klasik, NE tree, tabel alarm bawah),
/// FokusHis (web OLT lama: banner hijau, pohon menu, form tabel),
/// EsGeKu (web GUI HSGQ: tab atas ungu-biru, tabel ONU).
struct VendorStyle {
    header_bg: Color,
    header_fg: Color,
    side_bg: Color,
    side_fg: Color,
    accent: Color,
    content_bg: Color,
    brand: &'static str,
    subtitle: &'static str,
}

fn vendor_style(app: DeviceApp) -> VendorStyle {
    match app {
        DeviceApp::TepiOmada => VendorStyle {
            header_bg: Color::WHITE,
            header_fg: Color::srgb(0.16, 0.20, 0.22),
            side_bg: Color::srgb(0.05, 0.42, 0.40),
            side_fg: Color::WHITE,
            accent: Color::srgb(0.0, 0.66, 0.62),
            content_bg: Color::srgb(0.94, 0.96, 0.96),
            brand: "TepiOmada",
            subtitle: "Site: NOC-Pusat",
        },
        DeviceApp::WahweiOlt => VendorStyle {
            header_bg: Color::srgb(0.04, 0.10, 0.22),
            header_fg: Color::WHITE,
            side_bg: Color::srgb(0.07, 0.15, 0.30),
            side_fg: Color::srgb(0.85, 0.90, 0.98),
            accent: Color::srgb(0.85, 0.15, 0.20),
            content_bg: Color::srgb(0.92, 0.94, 0.97),
            brand: "Wahwei iMaster NCE",
            subtitle: "Monitor > Topology",
        },
        DeviceApp::ZetiaOlt => VendorStyle {
            header_bg: Color::srgb(0.16, 0.35, 0.62),
            header_fg: Color::WHITE,
            side_bg: Color::srgb(0.90, 0.93, 0.97),
            side_fg: Color::srgb(0.13, 0.20, 0.32),
            accent: Color::srgb(0.16, 0.45, 0.85),
            content_bg: Color::srgb(0.96, 0.97, 0.99),
            brand: "Zetia NetNumen U31",
            subtitle: "Topology Management",
        },
        DeviceApp::FokusHisOlt => VendorStyle {
            header_bg: Color::srgb(0.10, 0.45, 0.28),
            header_fg: Color::WHITE,
            side_bg: Color::srgb(0.92, 0.95, 0.92),
            side_fg: Color::srgb(0.12, 0.25, 0.16),
            accent: Color::srgb(0.10, 0.55, 0.30),
            content_bg: Color::WHITE,
            brand: "FokusHis OLT Web",
            subtitle: "192.168.0.88  admin",
        },
        _ => VendorStyle {
            header_bg: Color::srgb(0.30, 0.20, 0.58),
            header_fg: Color::WHITE,
            side_bg: Color::srgb(0.94, 0.93, 0.98),
            side_fg: Color::srgb(0.22, 0.18, 0.40),
            accent: Color::srgb(0.45, 0.30, 0.85),
            content_bg: Color::srgb(0.97, 0.97, 0.99),
            brand: "EsGeKu OLT Web GUI",
            subtitle: "GPON OLT  Dashboard",
        },
    }
}

fn vendor_card(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    value: String,
    accent: Color,
    ink: Color,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                padding: UiRect::all(px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::srgb(0.86, 0.88, 0.90)),
        ))
        .with_children(|card| {
            card.spawn((
                Node {
                    width: px(28),
                    height: px(4),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(accent),
            ));
            wb_text(card, title.to_string(), 12.0, Color::srgb(0.45, 0.50, 0.55));
            wb_text(card, value, 17.0, ink);
        });
}

fn vendor_topology(parent: &mut ChildSpawnerCommands, style: &VendorStyle, dark: bool) {
    let bg = if dark {
        Color::srgb(0.05, 0.12, 0.26)
    } else {
        Color::WHITE
    };
    let fg = if dark {
        Color::WHITE
    } else {
        Color::srgb(0.15, 0.20, 0.28)
    };
    parent
        .spawn((
            Node {
                width: percent(100),
                min_height: px(118),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(10),
                padding: UiRect::all(px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(Color::srgb(0.84, 0.87, 0.90)),
        ))
        .with_children(|topo| {
            for (i, node) in ["Internet", "OLT-Core-1", "Splitter 1:8", "ONT F663"]
                .iter()
                .enumerate()
            {
                if i > 0 {
                    topo.spawn((
                        Node {
                            width: px(46),
                            height: px(2),
                            ..default()
                        },
                        BackgroundColor(style.accent),
                    ));
                }
                topo.spawn((
                    Node {
                        width: px(104),
                        min_height: px(64),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: px(5),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(8)),
                        ..default()
                    },
                    BackgroundColor(if dark {
                        Color::srgb(0.09, 0.20, 0.40)
                    } else {
                        Color::srgb(0.95, 0.98, 0.98)
                    }),
                    BorderColor::all(style.accent),
                ))
                .with_children(|n| {
                    n.spawn(theme::led_dot(theme::OK));
                    wb_text(n, (*node).to_string(), 12.0, fg);
                });
            }
        });
}

fn spawn_vendor_app(
    commands: &mut Commands,
    manager: &DeviceManager,
    scroll: usize,
    keypad_open: bool,
) {
    let style = vendor_style(manager.app);
    let ink = Color::srgb(0.14, 0.18, 0.24);
    let menu_name = manager
        .app
        .menus()
        .get(manager.menu)
        .copied()
        .unwrap_or("Menu");
    let rows = manager.menu_rows();
    let omada = manager.app == DeviceApp::TepiOmada;
    let wahwei = manager.app == DeviceApp::WahweiOlt;
    let zetia = manager.app == DeviceApp::ZetiaOlt;
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(style.content_bg),
            DeviceUi,
            GlobalZIndex(40),
        ))
        .with_children(|root| {
            // Header aplikasi: merek + konteks + alarm/aksi kanan.
            root.spawn((
                Node {
                    width: percent(100),
                    min_height: px(52),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(12),
                    padding: UiRect::axes(px(16), px(6)),
                    border: UiRect::bottom(px(1)),
                    ..default()
                },
                BackgroundColor(style.header_bg),
                BorderColor::all(Color::srgb(0.82, 0.85, 0.88)),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Node {
                        width: px(30),
                        height: px(30),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    BorderColor::all(style.accent),
                    children![(
                        Text::new(style.brand.chars().next().unwrap_or('A').to_string()),
                        sans_font(16.0),
                        TextColor(style.accent)
                    )],
                ));
                wb_text(bar, style.brand.to_string(), 17.0, style.header_fg);
                wb_text(bar, style.subtitle.to_string(), 13.0, style.header_fg);
                bar.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                });
                if wahwei || zetia {
                    for (label, color) in [
                        ("Critical 0", Color::srgb(0.85, 0.15, 0.20)),
                        ("Major 1", Color::srgb(0.95, 0.55, 0.10)),
                        ("Minor 1", Color::srgb(0.95, 0.80, 0.15)),
                        ("Warning 1", Color::srgb(0.25, 0.55, 0.95)),
                    ] {
                        bar.spawn((
                            Node {
                                padding: UiRect::axes(px(9), px(4)),
                                border_radius: BorderRadius::all(px(10)),
                                ..default()
                            },
                            BackgroundColor(color),
                            children![(
                                Text::new(label.to_string()),
                                sans_font(12.0),
                                TextColor(Color::WHITE)
                            )],
                        ));
                    }
                }
                if omada {
                    wb_text(bar, "Search  |  Site Manager  |  admin".into(), 13.0, ink);
                }
                wb_flat(
                    bar,
                    UiAction::DeviceClose,
                    "Keluar".into(),
                    74.0,
                    36.0,
                    false,
                    style.header_fg,
                    13.0,
                );
            });
            // Badan: sidebar khas aplikasi + konten.
            root.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|body| {
                body.spawn((
                    Node {
                        width: px(232),
                        height: percent(100),
                        flex_direction: FlexDirection::Column,
                        flex_shrink: 0.0,
                        padding: UiRect::axes(px(6), px(10)),
                        row_gap: px(2),
                        ..default()
                    },
                    BackgroundColor(style.side_bg),
                ))
                .with_children(|side| {
                    for (index, menu) in
                        manager.app.menus().iter().enumerate().skip(scroll).take(14)
                    {
                        wb_menu_row(
                            side,
                            UiAction::DeviceMenu(index),
                            menu_icon(menu),
                            menu.rsplit(" > ").next().unwrap_or(menu).to_string(),
                            index == manager.menu,
                            menu.contains(" > "),
                            menu.contains(" > "),
                            style.side_fg,
                        );
                    }
                    side.spawn(Node {
                        flex_grow: 1.0,
                        ..default()
                    });
                    // Ganti aplikasi hanya lewat desktop monitor/taskbar.
                });
                body.spawn(Node {
                    flex_grow: 1.0,
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(14)),
                    row_gap: px(12),
                    ..default()
                })
                .with_children(|content| {
                    wb_text(content, menu_name.to_string(), 20.0, ink);
                    // Kartu ringkasan khas dashboard tiap aplikasi.
                    content
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(10),
                            ..default()
                        })
                        .with_children(|cards| {
                            if omada {
                                vendor_card(cards, "ISP Load", "Good".into(), style.accent, ink);
                                vendor_card(cards, "Devices", "7 online".into(), style.accent, ink);
                                vendor_card(cards, "Clients", "38".into(), style.accent, ink);
                                vendor_card(cards, "Guests", "2".into(), style.accent, ink);
                            } else if wahwei {
                                vendor_card(cards, "NE Online", "2 / 2".into(), style.accent, ink);
                                vendor_card(cards, "ONT Online", "42".into(), style.accent, ink);
                                vendor_card(cards, "Current Alarms", "3".into(), style.accent, ink);
                                vendor_card(
                                    cards,
                                    "CPU / Memory",
                                    "34% / 58%".into(),
                                    style.accent,
                                    ink,
                                );
                            } else if zetia {
                                vendor_card(cards, "Managed NE", "2".into(), style.accent, ink);
                                vendor_card(cards, "Active Alarm", "3".into(), style.accent, ink);
                                vendor_card(cards, "ONU Online", "42".into(), style.accent, ink);
                                vendor_card(cards, "PON Port", "2 up".into(), style.accent, ink);
                            } else {
                                vendor_card(cards, "ONU Online", "42".into(), style.accent, ink);
                                vendor_card(cards, "PON", "2 port".into(), style.accent, ink);
                                vendor_card(cards, "VLAN", manager.vlan.clone(), style.accent, ink);
                                vendor_card(
                                    cards,
                                    "Profile",
                                    manager.service_profile.clone(),
                                    style.accent,
                                    ink,
                                );
                            }
                        });
                    vendor_topology(content, &style, wahwei);
                    // Tabel isi menu + panel config bebas.
                    content
                        .spawn(Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Row,
                            column_gap: px(12),
                            ..default()
                        })
                        .with_children(|split| {
                            split
                                .spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        flex_direction: FlexDirection::Column,
                                        border: UiRect::all(px(1)),
                                        border_radius: BorderRadius::all(px(6)),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::WHITE),
                                    BorderColor::all(Color::srgb(0.86, 0.88, 0.90)),
                                ))
                                .with_children(|table| {
                                    wb_table_header(
                                        table,
                                        &[(">", 44.0), ("Name", 220.0), ("Detail", 360.0)],
                                        ink,
                                    );
                                    for row in &rows {
                                        wb_table_row(table, row, ink);
                                    }
                                    table.spawn(Node {
                                        flex_grow: 1.0,
                                        ..default()
                                    });
                                    if zetia {
                                        wb_text(
                                            table,
                                            "Active Alarm: Major LOS PON 0/1/2 ONT 003".into(),
                                            12.0,
                                            Color::srgb(0.80, 0.25, 0.10),
                                        );
                                    }
                                    wb_child_footer(table, rows.len(), ink);
                                });
                            split
                                .spawn((
                                    Node {
                                        width: px(292),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(6),
                                        padding: UiRect::all(px(12)),
                                        border: UiRect::all(px(1)),
                                        border_radius: BorderRadius::all(px(6)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::WHITE),
                                    BorderColor::all(Color::srgb(0.86, 0.88, 0.90)),
                                ))
                                .with_children(|panel| {
                                    wb_text(panel, "Configuration".into(), 15.0, ink);
                                    for chunk in FIELDS.chunks(2) {
                                        panel
                                            .spawn(Node {
                                                flex_direction: FlexDirection::Row,
                                                column_gap: px(5),
                                                ..default()
                                            })
                                            .with_children(|row| {
                                                for field in chunk {
                                                    let index = FIELDS
                                                        .iter()
                                                        .position(|f| f == field)
                                                        .unwrap_or(0);
                                                    wb_button(
                                                        row,
                                                        UiAction::DeviceField(index),
                                                        format!(
                                                            "{}: {}",
                                                            field.label(),
                                                            manager.field_value(*field)
                                                        ),
                                                        130.0,
                                                        if *field == manager.focus {
                                                            Color::srgb(0.88, 0.96, 0.95)
                                                        } else {
                                                            Color::WHITE
                                                        },
                                                        ink,
                                                    );
                                                }
                                            });
                                    }
                                    wb_button(
                                        panel,
                                        UiAction::DeviceApply,
                                        "Save / Apply".into(),
                                        266.0,
                                        Color::srgb(0.88, 0.96, 0.90),
                                        ink,
                                    );
                                    if !manager.message.is_empty() {
                                        wb_text(
                                            panel,
                                            manager.message.clone(),
                                            12.0,
                                            if manager.applied {
                                                Color::srgb(0.05, 0.45, 0.15)
                                            } else {
                                                Color::srgb(0.75, 0.30, 0.05)
                                            },
                                        );
                                    }
                                });
                        });
                });
            });
            if keypad_open {
                spawn_keypad_dialog(root, manager, ink);
            }
        });
}

/// Dialog edit/keypad sentuh bersama semua aplikasi perangkat.
fn spawn_keypad_dialog(root: &mut ChildSpawnerCommands, manager: &DeviceManager, ink: Color) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(24),
            bottom: px(44),
            width: px(452),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        BorderColor::all(Color::srgb(0.62, 0.65, 0.68)),
        GlobalZIndex(50),
    ))
    .with_children(|dialog| {
        wb_text(
            dialog,
            format!(
                "{}: {}",
                manager.focus.label(),
                manager.field_value(manager.focus)
            ),
            14.0,
            ink,
        );
        for keys in ["1234567890./-", "qwertyuiop", "asdfghjkl@_", "zxcvbnm "] {
            dialog
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(3),
                    ..default()
                })
                .with_children(|row| {
                    for ch in keys.chars() {
                        wb_button(
                            row,
                            UiAction::DeviceKey(ch),
                            ch.to_string(),
                            30.0,
                            Color::srgb(0.96, 0.96, 0.97),
                            ink,
                        );
                    }
                });
        }
        dialog
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(6),
                ..default()
            })
            .with_children(|row| {
                wb_button(
                    row,
                    UiAction::DeviceBackspace,
                    "Hapus".into(),
                    100.0,
                    Color::WHITE,
                    ink,
                );
                wb_button(
                    row,
                    UiAction::DeviceClear,
                    "Bersihkan".into(),
                    120.0,
                    Color::WHITE,
                    ink,
                );
                wb_button(
                    row,
                    UiAction::DeviceApply,
                    "Save / Apply".into(),
                    150.0,
                    Color::srgb(0.85, 0.95, 0.88),
                    ink,
                );
            });
    });
}

fn spawn_store(
    commands: &mut Commands,
    locale: &Locale,
    active: &crate::save::ActiveGame,
    message: &str,
) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(theme::SAFE_INSET)),
                row_gap: px(8),
                ..default()
            },
            BackgroundColor(theme::OVERLAY),
            DeviceUi,
            GlobalZIndex(40),
        ))
        .with_children(|root| {
            text(root, locale.t("store.title"), 24.0, theme::TEXT);
            text(
                root,
                format!("Rp{}", crate::ui::hud::format_rupiah(active.data.money)),
                16.0,
                theme::ACCENT_WARM,
            );
            if !message.is_empty() {
                text(root, message.to_string(), 14.0, theme::TEXT_DIM);
            }
            for (index, product) in crate::career::racks::RACK_PRODUCTS.iter().enumerate() {
                let owned = active.data.owned_racks.iter().any(|r| r == product.id);
                let label = if owned {
                    format!("{} - {}", product.label, locale.t("store.owned"))
                } else {
                    format!(
                        "{} - {} Rp{} - {} {}",
                        product.label,
                        locale.t("store.buy"),
                        crate::ui::hud::format_rupiah(product.price),
                        locale.t("store.rank"),
                        product.min_rank_level
                    )
                };
                action_button(root, UiAction::BuyRack(index), label, 560.0, owned);
            }
            // Atur ruangan dari Store, bukan ikon desktop.
            action_button(
                root,
                UiAction::ArrangeOpen,
                locale.t("monitor.arrange"),
                360.0,
                false,
            );
            action_button(
                root,
                UiAction::DeviceClose,
                locale.t("common.back"),
                220.0,
                false,
            );
        });
}

fn spawn_arrange(
    commands: &mut Commands,
    locale: &Locale,
    active: &crate::save::ActiveGame,
    selected: Option<usize>,
) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(theme::SAFE_INSET)),
                row_gap: px(8),
                ..default()
            },
            BackgroundColor(theme::OVERLAY),
            DeviceUi,
            GlobalZIndex(40),
        ))
        .with_children(|root| {
            text(root, locale.t("arrange.title"), 24.0, theme::TEXT);
            text(root, locale.t("arrange.hint"), 14.0, theme::TEXT_DIM);
            // Pilih rack terbeli.
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(6),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                for (index, product) in crate::career::racks::RACK_PRODUCTS.iter().enumerate() {
                    if active.data.owned_racks.iter().any(|r| r == product.id) {
                        action_button(
                            row,
                            UiAction::ArrangeSelect(index),
                            product.label.to_string(),
                            190.0,
                            selected == Some(index),
                        );
                    }
                }
            });
            // Peta lantai ruang server: ketuk sel = posisi bebas rack.
            for row_idx in 0..6usize {
                root.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(4),
                    ..default()
                })
                .with_children(|row| {
                    for col in 0..7usize {
                        let cell = row_idx * 7 + col;
                        let x = 1.65 + col as f32 * 0.48;
                        let z = -2.85 + row_idx as f32 * 1.05;
                        let occupant = crate::career::racks::placements(&active.data)
                            .into_iter()
                            .find(|p| (p.x - x).abs() < 0.3 && (p.z - z).abs() < 0.55);
                        let label = occupant.map_or_else(
                            || "·".to_string(),
                            |p| p.id.chars().take(4).collect::<String>(),
                        );
                        action_button(row, UiAction::ArrangeCell(cell), label, 92.0, false);
                    }
                });
            }
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(8),
                ..default()
            })
            .with_children(|row| {
                action_button(
                    row,
                    UiAction::ArrangeRotate,
                    locale.t("arrange.rotate"),
                    220.0,
                    false,
                );
                action_button(
                    row,
                    UiAction::ArrangeCancel,
                    locale.t("arrange.cancel"),
                    220.0,
                    false,
                );
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn render_device_screen(
    mut commands: Commands,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    asset_server: Res<AssetServer>,
    overlay: Res<ActiveOverlay>,
    manager: Res<DeviceManager>,
    locale: Res<Locale>,
    active: Res<crate::save::ActiveGame>,
    clock: Res<crate::shift::clock::ShiftClock>,
    mut ui_state: ResMut<DeviceUiState>,
    roots: Query<Entity, With<DeviceUi>>,
) {
    // Overlay perangkat hanya hidup saat shift berjalan; di luar
    // itu buang root-nya agar tidak menutupi menu/dialog fase.
    if *state.get() != GameState::Shift || *phase.get() != ShiftPhase::Working {
        if ui_state.signature != 0 {
            for entity in &roots {
                commands.entity(entity).despawn();
            }
            ui_state.signature = 0;
        }
        return;
    }
    use std::hash::{Hash, Hasher};
    let mut hasher = crate::ui::theme::FnvHasher::default();
    let sig: u64 = match *overlay {
        ActiveOverlay::DeviceManager => {
            signature(&manager, ui_state.menu_scroll).hash(&mut hasher);
            ui_state.safe_mode.hash(&mut hasher);
            ui_state.keypad_open.hash(&mut hasher);
            ui_state.flyout.hash(&mut hasher);
            ui_state.window_offset.hash(&mut hasher);
            ui_state.window_front.hash(&mut hasher);
            hasher.finish()
        }
        ActiveOverlay::Monitor => {
            // Termasuk signature manager agar ketikan di web interface
            // tertanam (FokusHis/EsGeKu) langsung tampil, bukan menunggu.
            signature(&manager, ui_state.menu_scroll).hash(&mut hasher);
            (active.data.path == crate::save::model::CareerPath::OfficeIt).hash(&mut hasher);
            locale.lang.code().hash(&mut hasher);
            real_clock_minutes().hash(&mut hasher);
            ui_state.start_open.hash(&mut hasher);
            ui_state.browser_tab.hash(&mut hasher);
            for (address, app) in &ui_state.browser_tabs {
                address.hash(&mut hasher);
                app.hash(&mut hasher);
            }
            ui_state.browser_input.hash(&mut hasher);
            ui_state.browser_history.hash(&mut hasher);
            ui_state.browser_back.len().hash(&mut hasher);
            ui_state.browser_forward.len().hash(&mut hasher);
            ui_state.browser_menu_open.hash(&mut hasher);
            ui_state.browser_keypad_open.hash(&mut hasher);
            ui_state.browser_starred.hash(&mut hasher);
            ui_state.keypad_open.hash(&mut hasher);
            for app in &ui_state.taskbar_apps {
                app.label.hash(&mut hasher);
            }
            hasher.finish()
        }
        ActiveOverlay::Store => {
            manager.message.hash(&mut hasher);
            active.data.money.hash(&mut hasher);
            active.data.owned_racks.hash(&mut hasher);
            active.data.rank.hash(&mut hasher);
            hasher.finish()
        }
        ActiveOverlay::Arrange => {
            active.data.rack_slots.hash(&mut hasher);
            active.data.rack_placements.hash(&mut hasher);
            ui_state.arrange_selected.hash(&mut hasher);
            hasher.finish()
        }
        _ => 0,
    };
    if sig == ui_state.signature {
        return;
    }
    ui_state.signature = sig;
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    match *overlay {
        ActiveOverlay::Monitor => {
            let office = active.data.path == crate::save::model::CareerPath::OfficeIt;
            if ui_state.browser_tab.is_some() {
                spawn_browser(&mut commands, &asset_server, &ui_state, &manager);
            } else {
                spawn_monitor_launcher(
                    &mut commands,
                    &asset_server,
                    &locale,
                    office,
                    &clock,
                    &ui_state.taskbar_apps,
                    ui_state.start_open,
                );
            }
        }
        ActiveOverlay::DeviceManager => {
            if manager.app == DeviceApp::MakroBox {
                spawn_app_window(
                    &mut commands,
                    &manager,
                    &locale,
                    ui_state.menu_scroll,
                    ui_state.safe_mode,
                    ui_state.keypad_open,
                    ui_state.flyout,
                    ui_state.window_offset,
                    ui_state.window_front,
                );
            } else {
                spawn_vendor_app(
                    &mut commands,
                    &manager,
                    ui_state.menu_scroll,
                    ui_state.keypad_open,
                );
            }
        }
        ActiveOverlay::Store => spawn_store(&mut commands, &locale, &active, &manager.message),
        ActiveOverlay::Arrange => {
            spawn_arrange(&mut commands, &locale, &active, ui_state.arrange_selected)
        }
        _ => {}
    }
}

pub struct DeviceUiPlugin;

impl Plugin for DeviceUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DeviceManager>()
            .init_resource::<DeviceUiState>()
            .init_resource::<PreloadedIcons>()
            .add_systems(Startup, (load_sans_font, preload_icons))
            .add_systems(
                Update,
                (handle_device_actions, render_device_screen).chain(),
            );
    }
}
