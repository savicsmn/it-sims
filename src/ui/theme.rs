//! Bahasa desain tunggal IT SIMS (M7): console NOC flat dan fungsional.
//!
//! Warna solid terbatas, panel datar berborder 1px, sudut kecil konsisten,
//! tipografi tegas, spacing kelipatan 4, tombol sentuh besar, aksen LED
//! seperlunya, latar polos dengan grid sangat tipis dari node UI sendiri.
//! Tanpa latar fotorealistik hasil generate, glow, panel kaca, dekorasi ramai.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};

use super::actions::{PendingAction, UiAction};
use crate::i18n::I18nText;

pub const BG: Color = Color::srgb(0.043, 0.063, 0.075);
pub const PANEL: Color = Color::srgb(0.075, 0.102, 0.122);
pub const PANEL_LIGHT: Color = Color::srgb(0.106, 0.145, 0.173);
pub const GRID_LINE: Color = Color::srgb(0.075, 0.106, 0.125);
pub const OVERLAY: Color = Color::srgba(0.027, 0.043, 0.055, 0.94);
pub const ACCENT: Color = Color::srgb(0.18, 0.78, 0.70);
pub const ACCENT_WARM: Color = Color::srgb(0.95, 0.62, 0.22);
pub const TEXT: Color = Color::srgb(0.93, 0.96, 0.97);
pub const TEXT_DIM: Color = Color::srgb(0.66, 0.73, 0.78);
pub const DANGER: Color = Color::srgb(0.93, 0.36, 0.34);
pub const OK: Color = Color::srgb(0.35, 0.85, 0.52);
pub const BUTTON_BG: Color = Color::srgb(0.118, 0.161, 0.196);
pub const BUTTON_HOVER: Color = Color::srgb(0.157, 0.216, 0.259);
pub const BUTTON_PRESS: Color = Color::srgb(0.10, 0.42, 0.40);
pub const BUTTON_BORDER: Color = Color::srgb(0.235, 0.333, 0.388);
pub const PRIMARY_BG: Color = Color::srgb(0.13, 0.66, 0.59);
pub const PRIMARY_HOVER: Color = Color::srgb(0.17, 0.76, 0.68);
pub const PRIMARY_PRESS: Color = Color::srgb(0.09, 0.50, 0.45);
pub const PRIMARY_TEXT: Color = Color::srgb(0.02, 0.07, 0.07);

pub const RADIUS: f32 = 4.0;
pub const SAFE_INSET: f32 = 18.0;
pub const TOUCH_MIN: f32 = 54.0;
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 18.0;
pub const SPACE_XL: f32 = 28.0;
pub const FONT_MIN: f32 = 12.0;
pub const FONT_BODY: f32 = 15.0;
pub const FONT_TITLE: f32 = 30.0;

#[derive(Component, Debug, Clone)]
pub struct UiButton {
    pub action: UiAction,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonKind {
    #[default]
    Normal,
    Primary,
    /// Tombol terang ala aplikasi desktop (MakroBox WinBox 4).
    Light,
    /// Ikon desktop di layar monitor: transparan, hover putih tipis.
    Desktop,
    /// Baris menu terang tanpa kotak (sidebar WinBox 4).
    FlatLight,
    /// Baris menu terang terpilih (sidebar WinBox 4).
    FlatLightSelected,
    /// Tab aktif browser Krom: putih menyatu toolbar.
    ChromeTabActive,
    /// Tab tidak aktif browser Krom: abu strip tab.
    ChromeTab,
    /// Tombol ikon bulat toolbar Krom: transparan, hover abu.
    ChromeIcon,
}

#[derive(Component)]
pub struct ScreenUi;
#[derive(Component)]
pub struct OverlayUi;
#[derive(Component)]
pub struct HudUi;
#[derive(Component)]
pub struct ModalUi;
#[derive(Component)]
pub struct PhaseUi;

pub fn font(size: f32) -> TextFont {
    TextFont {
        font_size: FontSize::Px(size.max(FONT_MIN)),
        ..default()
    }
}

pub fn i18n_label(key: &'static str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(""),
        I18nText::new(key),
        font(size),
        TextColor(color),
    )
}

pub fn dyn_label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(text.into()), font(size), TextColor(color))
}

pub fn screen_root() -> impl Bundle {
    (
        // Layar menu di atas dunia 3D, di bawah dialog fase/tutorial.
        GlobalZIndex(10),
        Node {
            width: percent(100),
            height: percent(100),
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(SPACE_SM),
            padding: UiRect::all(px(SAFE_INSET)),
            ..default()
        },
    )
}

pub fn panel_node(max_width: f32) -> Node {
    Node {
        width: percent(100),
        max_width: px(max_width),
        flex_direction: FlexDirection::Column,
        row_gap: px(SPACE_SM),
        padding: UiRect::all(px(SPACE_LG)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(RADIUS)),
        ..default()
    }
}

/// Grid latar sangat tipis dari node UI sendiri (bukan gambar).
/// Panggil pertama di akar layar; node absolut tidak mengganggu flex.
pub fn spawn_grid_backdrop(parent: &mut ChildSpawnerCommands) {
    for i in 1..10 {
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(i as f32 * 10.0),
                top: px(0),
                width: px(1),
                height: percent(100),
                ..default()
            },
            BackgroundColor(GRID_LINE),
            Pickable::IGNORE,
        ));
    }
    for i in 1..6 {
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: percent(i as f32 * 16.66),
                width: percent(100),
                height: px(1),
                ..default()
            },
            BackgroundColor(GRID_LINE),
            Pickable::IGNORE,
        ));
    }
}

pub fn led_dot(color: Color) -> impl Bundle {
    (
        Node {
            width: px(9),
            height: px(9),
            border_radius: BorderRadius::all(px(2)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(color),
        Pickable::IGNORE,
    )
}

/// Bar header console: LED + judul di kiri, status di kanan.
pub fn spawn_console_header(
    parent: &mut ChildSpawnerCommands,
    title_key: &'static str,
    status_key: &'static str,
) {
    parent
        .spawn((
            Node {
                width: percent(100),
                max_width: px(1020),
                min_height: px(46),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(SPACE_MD),
                padding: UiRect::axes(px(SPACE_LG), px(SPACE_SM)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(RADIUS)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(BUTTON_BORDER),
        ))
        .with_children(|bar| {
            bar.spawn(led_dot(OK));
            bar.spawn(led_dot(ACCENT));
            bar.spawn(led_dot(ACCENT_WARM));
            bar.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..default()
                },
                children![i18n_label(title_key, 17.0, TEXT)],
            ));
            bar.spawn(i18n_label(status_key, 13.0, TEXT_DIM));
        });
}

pub fn spawn_status_row(
    parent: &mut ChildSpawnerCommands,
    color: Color,
    key: &'static str,
    size: f32,
    text_color: Color,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(SPACE_MD),
            ..default()
        })
        .with_children(|row| {
            row.spawn(led_dot(color));
            row.spawn(i18n_label(key, size, text_color));
        });
}

fn button_node(width: f32) -> Node {
    Node {
        width: px(width),
        min_height: px(TOUCH_MIN),
        padding: UiRect::axes(px(SPACE_LG), px(SPACE_SM)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(RADIUS)),
        ..default()
    }
}

pub fn button_i18n(action: UiAction, key: &'static str, width: f32) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        UiButton { action },
        ButtonKind::Normal,
        button_node(width),
        BackgroundColor(BUTTON_BG),
        BorderColor::all(BUTTON_BORDER),
        children![i18n_label(key, 19.0, TEXT)],
    )
}

pub fn button_primary(action: UiAction, key: &'static str, width: f32) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        UiButton { action },
        ButtonKind::Primary,
        button_node(width),
        BackgroundColor(PRIMARY_BG),
        BorderColor::all(PRIMARY_BG),
        children![i18n_label(key, 20.0, PRIMARY_TEXT)],
    )
}

pub fn button_text(action: UiAction, text: impl Into<String>, width: f32) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        UiButton { action },
        ButtonKind::Normal,
        button_node(width),
        BackgroundColor(BUTTON_BG),
        BorderColor::all(BUTTON_BORDER),
        children![dyn_label(text, 18.0, TEXT)],
    )
}

pub fn button_keypad(action: UiAction, text: impl Into<String>) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        UiButton { action },
        ButtonKind::Normal,
        Node {
            width: px(66),
            min_height: px(50),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(RADIUS)),
            ..default()
        },
        BackgroundColor(PANEL_LIGHT),
        BorderColor::all(BUTTON_BORDER),
        children![dyn_label(text, 21.0, TEXT)],
    )
}

pub fn on_activate(
    activate: On<Activate>,
    buttons: Query<&UiButton>,
    mut pending: ResMut<PendingAction>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        pending.push(button.action.clone());
    }
}

#[allow(clippy::type_complexity)]
pub fn button_visuals(
    mut buttons: Query<
        (
            &Hovered,
            Has<Pressed>,
            Option<&ButtonKind>,
            &mut BackgroundColor,
        ),
        With<Button>,
    >,
) {
    for (hovered, pressed, kind, mut bg) in &mut buttons {
        let target = match (kind, pressed, hovered.get()) {
            (Some(ButtonKind::Light), true, _) => Color::srgb(0.82, 0.90, 0.97),
            (Some(ButtonKind::Light), false, true) => Color::srgb(0.92, 0.96, 0.99),
            (Some(ButtonKind::Light), false, false) => Color::srgb(0.97, 0.97, 0.98),
            (Some(ButtonKind::Desktop), true, _) => Color::srgba(1.0, 1.0, 1.0, 0.28),
            (Some(ButtonKind::Desktop), false, true) => Color::srgba(1.0, 1.0, 1.0, 0.16),
            (Some(ButtonKind::Desktop), false, false) => Color::srgba(1.0, 1.0, 1.0, 0.0),
            (Some(ButtonKind::FlatLight), true, _) => Color::srgb(0.84, 0.90, 0.97),
            (Some(ButtonKind::FlatLight), false, true) => Color::srgb(0.91, 0.94, 0.98),
            (Some(ButtonKind::FlatLight), false, false) => Color::srgba(1.0, 1.0, 1.0, 0.0),
            (Some(ButtonKind::FlatLightSelected), _, _) => Color::srgb(0.84, 0.90, 0.97),
            (Some(ButtonKind::ChromeTabActive), _, _) => Color::WHITE,
            (Some(ButtonKind::ChromeTab), _, true) => Color::srgb(0.84, 0.86, 0.89),
            (Some(ButtonKind::ChromeTab), _, false) => Color::srgba(1.0, 1.0, 1.0, 0.0),
            (Some(ButtonKind::ChromeIcon), true, _) => Color::srgb(0.85, 0.87, 0.90),
            (Some(ButtonKind::ChromeIcon), false, true) => Color::srgb(0.93, 0.94, 0.96),
            (Some(ButtonKind::ChromeIcon), false, false) => Color::srgba(1.0, 1.0, 1.0, 0.0),
            (Some(ButtonKind::Primary), true, _) => PRIMARY_PRESS,
            (Some(ButtonKind::Primary), false, true) => PRIMARY_HOVER,
            (Some(ButtonKind::Primary), false, false) => PRIMARY_BG,
            (_, true, _) => BUTTON_PRESS,
            (_, false, true) => BUTTON_HOVER,
            (_, false, false) => BUTTON_BG,
        };
        if bg.0 != target {
            bg.0 = target;
        }
    }
}

/// Hasher FNV-1a ringan untuk signature render per frame.
/// DefaultHasher (SipHash) terukur lebih lambat dari format! lama pada
/// benchmark lokal; FNV cukup untuk deteksi perubahan UI.
#[derive(Default)]
pub struct FnvHasher(u64);

impl std::hash::Hasher for FnvHasher {
    fn finish(&self) -> u64 {
        if self.0 == 0 {
            0xcbf2_9ce4_8422_2325
        } else {
            self.0
        }
    }

    fn write(&mut self, bytes: &[u8]) {
        let mut h = if self.0 == 0 {
            0xcbf2_9ce4_8422_2325
        } else {
            self.0
        };
        for byte in bytes {
            h ^= u64::from(*byte);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.0 = h;
    }
}

pub fn despawn_marked<T: Component>(mut commands: Commands, roots: Query<Entity, With<T>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}
