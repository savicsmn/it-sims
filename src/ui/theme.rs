//! Palet gelap netral + aksen teal/oranye dan helper widget UI.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};

use super::actions::{PendingAction, UiAction};
use crate::i18n::I18nText;

/// Warna latar utama.
pub const BG: Color = Color::srgb(0.045, 0.06, 0.08);
/// Panel kartu.
pub const PANEL: Color = Color::srgb(0.085, 0.11, 0.14);
/// Panel lebih terang.
pub const PANEL_LIGHT: Color = Color::srgb(0.12, 0.155, 0.195);
/// Aksen teal.
pub const ACCENT: Color = Color::srgb(0.16, 0.78, 0.72);
/// Aksen oranye.
pub const ACCENT_WARM: Color = Color::srgb(0.96, 0.62, 0.2);
/// Teks utama.
pub const TEXT: Color = Color::srgb(0.93, 0.96, 0.98);
/// Teks redup.
pub const TEXT_DIM: Color = Color::srgb(0.62, 0.69, 0.75);
/// Bahaya / gagal.
pub const DANGER: Color = Color::srgb(0.92, 0.3, 0.3);
/// Sukses.
pub const OK: Color = Color::srgb(0.32, 0.84, 0.5);

pub const BUTTON_BG: Color = Color::srgb(0.13, 0.18, 0.22);
pub const BUTTON_HOVER: Color = Color::srgb(0.17, 0.25, 0.3);
pub const BUTTON_PRESS: Color = Color::srgb(0.12, 0.42, 0.4);
pub const BUTTON_BORDER: Color = Color::srgb(0.25, 0.36, 0.42);

/// Penanda tombol yang membawa aksi UI.
#[derive(Component, Debug, Clone)]
pub struct UiButton {
    pub action: UiAction,
}

/// Akar UI layar menu (dibersihkan saat keluar state).
#[derive(Component)]
pub struct ScreenUi;

/// Akar overlay di dalam shift (peta, form, jeda, briefing, rekap).
#[derive(Component)]
pub struct OverlayUi;

/// Akar HUD gameplay.
#[derive(Component)]
pub struct HudUi;

/// Akar overlay modal saat Working (peta, form router).
#[derive(Component)]
pub struct ModalUi;

/// Akar overlay fase shift (briefing, jeda, rekap).
#[derive(Component)]
pub struct PhaseUi;

pub fn font(size: f32) -> TextFont {
    TextFont {
        font_size: FontSize::Px(size),
        ..default()
    }
}

/// Teks statis berpenanda i18n.
pub fn i18n_label(key: &'static str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(""),
        I18nText::new(key),
        font(size),
        TextColor(color),
    )
}

/// Teks dinamis (diisi sistem lain).
pub fn dyn_label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(text.into()), font(size), TextColor(color))
}

/// Tombol dengan label statis i18n.
pub fn button_i18n(action: UiAction, key: &'static str, width: f32) -> impl Bundle {
    let bg = BUTTON_BG;
    (
        Button,
        Hovered::default(),
        UiButton { action },
        Node {
            width: px(width),
            min_height: px(52),
            padding: UiRect::axes(px(16), px(10)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(BUTTON_BORDER),
        children![i18n_label(key, 20.0, TEXT)],
    )
}

/// Tombol dengan label teks jadi (dinamis).
pub fn button_text(action: UiAction, text: impl Into<String>, width: f32) -> impl Bundle {
    let bg = BUTTON_BG;
    (
        Button,
        Hovered::default(),
        UiButton { action },
        Node {
            width: px(width),
            min_height: px(52),
            padding: UiRect::axes(px(16), px(10)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(BUTTON_BORDER),
        children![dyn_label(text, 20.0, TEXT)],
    )
}

/// Tombol khusus keypad angka form config (lebih ringkas).
pub fn button_keypad(action: UiAction, text: impl Into<String>) -> impl Bundle {
    let bg = PANEL_LIGHT;
    (
        Button,
        Hovered::default(),
        UiButton { action },
        Node {
            width: px(64),
            min_height: px(48),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(BUTTON_BORDER),
        children![dyn_label(text, 22.0, TEXT)],
    )
}

/// Observer global: tombol `Activate` mengisi `PendingAction`.
pub fn on_activate(
    activate: On<Activate>,
    buttons: Query<&UiButton>,
    mut pending: ResMut<PendingAction>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        pending.push(button.action.clone());
    }
}

/// Efek hover/tekan untuk semua tombol.
pub fn button_visuals(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, mut bg) in &mut buttons {
        let target = if pressed {
            BUTTON_PRESS
        } else if hovered.get() {
            BUTTON_HOVER
        } else {
            BUTTON_BG
        };
        if bg.0 != target {
            bg.0 = target;
        }
    }
}

/// Sistem generik untuk membersihkan entity berpenanda.
pub fn despawn_marked<T: Component>(mut commands: Commands, roots: Query<Entity, With<T>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}
