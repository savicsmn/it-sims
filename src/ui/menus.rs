//! Menu utama, pilih slot, buat karakter, pengaturan.

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::i18n::{I18nText, Lang, Locale};
use crate::save::ActiveGame;
use crate::save::model::{CareerPath, SaveData};
use crate::save::storage::{DataDir, SlotLoad, read_slot};
use crate::settings::{Settings, persist_settings};
use crate::states::{GameState, ShiftPhase};
use crate::tutorial::TutorialState;
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::theme::{self, ScreenUi};

/// Slot yang dipilih di layar pilih slot / buat karakter.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct SelectedSlot(pub usize);

/// Data karakter baru yang sedang diisi di layar buat karakter.
#[derive(Resource, Debug, Clone)]
pub struct NewCharacter {
    pub slot: usize,
    pub name: String,
    pub lang: Lang,
    /// Jalur karier terpilih (M6): NOC atau IT kantor.
    pub path: CareerPath,
}

impl Default for NewCharacter {
    fn default() -> Self {
        Self {
            slot: 1,
            name: "Raka".to_string(),
            lang: Lang::Id,
            path: CareerPath::Noc,
        }
    }
}

/// Kembali ke layar mana setelah halaman pengaturan ditutup.
#[derive(Resource, Debug, Clone, Copy)]
pub struct SettingsReturn(pub GameState);

impl Default for SettingsReturn {
    fn default() -> Self {
        Self(GameState::MainMenu)
    }
}

/// True bila percobaan konfirmasi nama gagal (menampilkan pesan error).
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct NewCharacterError(pub bool);

/// Penanda teks nama di layar buat karakter.
#[derive(Component)]
pub struct CharNameText;

/// Kartu pilihan jalur karier; true = IT kantor (M6).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathCard(pub bool);

/// Label "Dipilih" pada kartu jalur aktif (bukan warna saja).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathSelectedLabel(pub bool);

/// Penanda teks error nama.
#[derive(Component)]
pub struct CharErrorText;

/// Jenis nilai dinamis yang ditampilkan di tombol pengaturan/jeda.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueLabel {
    Language,
    Graphics,
    Sensitivity,
    Volume,
    Mute,
    Auto,
    Fps,
}

/// Teks nilai untuk `ValueLabel` berdasarkan locale & pengaturan aktif.
pub fn value_label_text(locale: &Locale, settings: &Settings, kind: ValueLabel) -> String {
    match kind {
        ValueLabel::Language => {
            let lang_name = match settings.lang {
                Lang::Id => locale.t("lang.id"),
                Lang::En => locale.t("lang.en"),
            };
            locale.t_params("settings.language_value", &[("value", lang_name)])
        }
        ValueLabel::Graphics => {
            let preset = locale.t(settings.graphics.label_key());
            locale.t_params("settings.graphics_value", &[("value", preset)])
        }
        ValueLabel::Sensitivity => format!("{:.2}", settings.sensitivity),
        ValueLabel::Volume => format!("{:.0}%", settings.volume * 100.0),
        ValueLabel::Mute => locale.t(if settings.muted {
            "settings.on"
        } else {
            "settings.off"
        }),
        ValueLabel::Auto => locale.t(if settings.auto_downgrade {
            "settings.on"
        } else {
            "settings.off"
        }),
        ValueLabel::Fps => locale.t(if settings.show_fps {
            "settings.on"
        } else {
            "settings.off"
        }),
    }
}

fn label_bundle(kind: ValueLabel) -> impl Bundle {
    (
        Text::new(""),
        theme::font(18.0),
        TextColor(theme::TEXT),
        kind,
    )
}

const KEY_ROWS: [&str; 3] = ["ABCDEFGHI", "JKLMNOPQR", "STUVWXYZ"];

/// Homepage: console NOC flat. Kiri identitas + fitur, kanan panel menu.
/// Latar polos + grid tipis node UI; tanpa gambar generate/glow/kaca.
pub fn spawn_main_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((theme::screen_root(), BackgroundColor(theme::BG), ScreenUi))
        .with_children(|root| {
            theme::spawn_grid_backdrop(root);
            theme::spawn_console_header(root, "menu.hero.kicker", "menu.hero.status");
            root.spawn(Node {
                width: percent(100),
                max_width: px(1020),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                column_gap: px(theme::SPACE_LG),
                flex_grow: 1.0,
                ..default()
            })
            .with_children(|cols| {
                // Kolom kiri: judul + ringkasan fitur ber-LED.
                cols.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        row_gap: px(theme::SPACE_MD),
                        padding: UiRect::all(px(theme::SPACE_XL)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(theme::PANEL),
                    BorderColor::all(theme::BUTTON_BORDER),
                ))
                .with_children(|left| {
                    // Logo game buatan sendiri (scripts/buat_logo.py).
                    left.spawn((
                        ImageNode {
                            image: asset_server.load("icons/logo-it-sims.png"),
                            ..default()
                        },
                        Node {
                            width: px(132),
                            height: px(132),
                            ..default()
                        },
                    ));
                    left.spawn(theme::i18n_label("app.title", 56.0, theme::TEXT));
                    left.spawn(theme::i18n_label("app.tagline", 16.0, theme::ACCENT));
                    left.spawn(theme::i18n_label("menu.hero.line1", 22.0, theme::TEXT));
                    left.spawn(theme::i18n_label("menu.hero.line2", 15.0, theme::TEXT_DIM));
                    left.spawn(Node {
                        height: px(theme::SPACE_SM),
                        ..default()
                    });
                    theme::spawn_status_row(
                        left,
                        theme::OK,
                        "menu.feature.monitor",
                        15.0,
                        theme::TEXT,
                    );
                    theme::spawn_status_row(
                        left,
                        theme::ACCENT,
                        "menu.feature.diagnose",
                        15.0,
                        theme::TEXT,
                    );
                    theme::spawn_status_row(
                        left,
                        theme::ACCENT_WARM,
                        "menu.feature.config",
                        15.0,
                        theme::TEXT,
                    );
                    theme::spawn_status_row(
                        left,
                        theme::OK,
                        "menu.feature.career",
                        15.0,
                        theme::TEXT,
                    );
                });
                // Kolom kanan: panel menu, aksi utama paling menonjol.
                cols.spawn((
                    Node {
                        width: px(340),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        row_gap: px(theme::SPACE_MD),
                        padding: UiRect::all(px(theme::SPACE_LG)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(theme::PANEL),
                    BorderColor::all(theme::BUTTON_BORDER),
                ))
                .with_children(|right| {
                    right.spawn(theme::i18n_label("menu.panel.title", 14.0, theme::TEXT_DIM));
                    right.spawn(theme::button_primary(
                        UiAction::GoSlotSelect,
                        "menu.play",
                        304.0,
                    ));
                    right.spawn(theme::button_i18n(
                        UiAction::GoSettings,
                        "menu.settings",
                        304.0,
                    ));
                    right.spawn(theme::button_i18n(UiAction::GoAbout, "menu.about", 304.0));
                    right.spawn(theme::button_i18n(UiAction::QuitApp, "menu.quit", 304.0));
                    right.spawn(Node {
                        height: px(theme::SPACE_XS),
                        ..default()
                    });
                    theme::spawn_status_row(
                        right,
                        theme::OK,
                        "menu.hero.status",
                        13.0,
                        theme::TEXT_DIM,
                    );
                });
            });
            root.spawn(theme::i18n_label("menu.footer", 13.0, theme::TEXT_DIM));
        });
}

/// Layar Tentang / kredit aset (M7, pra-rilis; bukan rilis v1.0).
/// Sekalian menampilkan crash terakhir (breadcrumb + panic) agar
/// pemain bisa melaporkannya dari screenshot tanpa adb/logcat:
/// file crash-log ada di folder data internal yang tidak bisa
/// dibuka dari file manager HP biasa.
pub fn spawn_about(mut commands: Commands, dir: Res<DataDir>) {
    let crash_info = {
        let crumb = crate::save::storage::read_breadcrumb(&dir);
        let panic = crate::save::storage::read_crash_log(&dir);
        match (crumb, panic) {
            (None, None) => None,
            (crumb, panic) => {
                let mut text = String::from("Crash terakhir / Last crash:");
                if let Some(crumb) = crumb {
                    text.push_str(&format!("\nTahap: {crumb}"));
                }
                if let Some(panic) = panic {
                    let short: String = panic.chars().take(300).collect();
                    text.push_str(&format!("\nPanic: {short}"));
                } else {
                    text.push_str("\nTanpa panic (OOM/driver).");
                }
                Some(text)
            }
        }
    };
    commands
        .spawn((theme::screen_root(), BackgroundColor(theme::BG), ScreenUi))
        .with_children(|root| {
            theme::spawn_grid_backdrop(root);
            theme::spawn_console_header(root, "about.title", "about.version");
            root.spawn((
                theme::panel_node(860.0),
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::BUTTON_BORDER),
            ))
            .with_children(|panel| {
                panel.spawn(theme::i18n_label("about.version", 15.0, theme::ACCENT_WARM));
                panel.spawn(theme::i18n_label("about.body", 16.0, theme::TEXT));
                panel.spawn(theme::i18n_label(
                    "about.credits.title",
                    17.0,
                    theme::ACCENT,
                ));
                panel.spawn(theme::i18n_label("about.credits.body", 15.0, theme::TEXT));
                panel.spawn(theme::i18n_label("about.tech.title", 17.0, theme::ACCENT));
                panel.spawn(theme::i18n_label("about.tech.body", 15.0, theme::TEXT));
                panel.spawn(theme::i18n_label("about.trademark", 14.0, theme::TEXT_DIM));
                if let Some(info) = &crash_info {
                    panel.spawn(theme::dyn_label(info.clone(), 14.0, theme::ACCENT_WARM));
                }
            });
            root.spawn(theme::button_primary(
                UiAction::GoMainMenu,
                "common.back",
                240.0,
            ));
        });
}

/// Layar pilih 5 slot.
pub fn spawn_slot_select(mut commands: Commands, dir: Res<DataDir>, locale: Res<Locale>) {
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
                row_gap: px(8),
                padding: UiRect::all(px(18)),
                ..default()
            },
            BackgroundColor(theme::BG),
            ScreenUi,
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            theme::spawn_grid_backdrop(root);
            theme::spawn_console_header(root, "slot.title", "menu.hero.status");
            root.spawn((
                Text::new(""),
                I18nText::new("slot.title"),
                theme::font(30.0),
                TextColor(theme::TEXT),
            ));
            root.spawn((
                Text::new(""),
                I18nText::new("slot.subtitle"),
                theme::font(13.0),
                TextColor(theme::TEXT_DIM),
            ));

            for slot in 1..=5usize {
                let load = read_slot(&dir.0, slot);
                let slot_line = locale.t_params("slot.number", &[("n", slot.to_string())]);
                let (line1, line2, button_label, action) = match load {
                    SlotLoad::Empty => (
                        slot_line,
                        locale.t("slot.empty"),
                        locale.t("slot.create"),
                        UiAction::SlotChosen(slot),
                    ),
                    SlotLoad::Loaded(data) => (
                        format!("{slot_line} - {}", data.name),
                        locale.t_params(
                            "slot.summary",
                            &[("day", data.day.to_string()), ("xp", data.xp.to_string())],
                        ),
                        locale.t("slot.play"),
                        UiAction::SlotChosen(slot),
                    ),
                    SlotLoad::Broken { message, backup } => {
                        let backup_line = backup
                            .map(|path| {
                                locale.t_params(
                                    "slot.backup",
                                    &[("path", path.display().to_string())],
                                )
                            })
                            .unwrap_or_default();
                        (
                            slot_line,
                            format!(
                                "{} {}",
                                locale.t_params("slot.load_error", &[("error", message)]),
                                backup_line
                            ),
                            locale.t("slot.create"),
                            UiAction::SlotChosen(slot),
                        )
                    }
                };
                root.spawn((
                    Node {
                        width: percent(86),
                        max_width: px(760),
                        min_height: px(54),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: px(12),
                        padding: UiRect::axes(px(14), px(6)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(theme::PANEL),
                    BorderColor::all(theme::BUTTON_BORDER),
                ))
                .with_children(|row| {
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2),
                        flex_grow: 1.0,
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn((Text::new(line1), theme::font(18.0), TextColor(theme::TEXT)));
                        col.spawn((
                            Text::new(line2),
                            theme::font(12.0),
                            TextColor(theme::TEXT_DIM),
                        ));
                    });
                    row.spawn(theme::button_text(action, button_label, 150.0));
                });
            }
            root.spawn(theme::button_i18n(
                UiAction::GoMainMenu,
                "common.back",
                160.0,
            ));
        });
}

/// Layar buat karakter baru.
pub fn spawn_character_create(mut commands: Commands) {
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
                row_gap: px(6),
                padding: UiRect::all(px(12)),
                ..default()
            },
            BackgroundColor(theme::BG),
            ScreenUi,
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            theme::spawn_grid_backdrop(root);
            theme::spawn_console_header(root, "create.title", "menu.hero.status");
            root.spawn((
                Text::new(""),
                I18nText::new("create.title"),
                theme::font(26.0),
                TextColor(theme::TEXT),
            ));
            root.spawn((
                Text::new(""),
                I18nText::new("create.name_label"),
                theme::font(12.0),
                TextColor(theme::TEXT_DIM),
            ));

            // Kotak nama.
            root.spawn((
                Node {
                    width: px(360),
                    min_height: px(46),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(theme::RADIUS)),
                    ..default()
                },
                BackgroundColor(theme::PANEL_LIGHT),
                BorderColor::all(theme::ACCENT),
            ))
            .with_children(|box_| {
                box_.spawn((
                    Text::new(""),
                    CharNameText,
                    theme::font(24.0),
                    TextColor(theme::TEXT),
                ));
            });
            root.spawn((
                Text::new(""),
                CharErrorText,
                theme::font(12.0),
                TextColor(theme::DANGER),
            ));
            root.spawn((
                Text::new(""),
                I18nText::new("create.keyboard_hint"),
                theme::font(12.0),
                TextColor(theme::TEXT_DIM),
            ));

            // Keyboard layar A–Z.
            for row in KEY_ROWS {
                root.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(4),
                    ..default()
                })
                .with_children(|r| {
                    for ch in row.chars() {
                        let action = UiAction::CharKey(ch);
                        r.spawn((
                            Button,
                            bevy::picking::hover::Hovered::default(),
                            theme::UiButton { action },
                            Node {
                                width: px(40),
                                min_height: px(36),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(theme::RADIUS)),
                                ..default()
                            },
                            BackgroundColor(theme::BUTTON_BG),
                            BorderColor::all(theme::BUTTON_BORDER),
                            children![(
                                Text::new(ch.to_string()),
                                theme::font(16.0),
                                TextColor(theme::TEXT),
                            )],
                        ));
                    }
                });
            }
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(6),
                ..default()
            })
            .with_children(|row| {
                row.spawn(theme::button_i18n(
                    UiAction::CharKey(' '),
                    "create.space",
                    100.0,
                ));
                row.spawn(theme::button_i18n(
                    UiAction::CharBackspace,
                    "create.backspace",
                    130.0,
                ));
                row.spawn(theme::button_i18n(
                    UiAction::CharRandom,
                    "create.random",
                    130.0,
                ));
                row.spawn(theme::button_i18n(
                    UiAction::CharClear,
                    "config.clear",
                    110.0,
                ));
            });

            // Jalur karier (M6): dua kartu tombol dalam container flex,
            // target sentuh besar, pilihan ditandai border + label teks.
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(8),
                ..default()
            })
            .with_children(|row| {
                for (office, title_key, desc_key) in [
                    (false, "create.path.noc.title", "create.path.noc.desc"),
                    (true, "create.path.office.title", "create.path.office.desc"),
                ] {
                    row.spawn((
                        Button,
                        bevy::picking::hover::Hovered::default(),
                        theme::UiButton {
                            action: UiAction::CharSelectPath(office),
                        },
                        PathCard(office),
                        Node {
                            width: px(300),
                            min_height: px(64),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(2),
                            padding: UiRect::all(px(10)),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(theme::RADIUS)),
                            ..default()
                        },
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::BUTTON_BORDER),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new(""),
                            I18nText::new(title_key),
                            theme::font(17.0),
                            TextColor(theme::TEXT),
                        ));
                        card.spawn((
                            Text::new(""),
                            I18nText::new(desc_key),
                            theme::font(12.0),
                            TextColor(theme::TEXT_DIM),
                        ));
                        card.spawn((
                            Text::new(""),
                            PathSelectedLabel(office),
                            theme::font(12.0),
                            TextColor(theme::ACCENT),
                        ));
                    });
                }
            });

            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(8),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Button,
                    bevy::picking::hover::Hovered::default(),
                    theme::UiButton {
                        action: UiAction::CharToggleLang,
                    },
                    Node {
                        width: px(230),
                        min_height: px(44),
                        padding: UiRect::axes(px(12), px(6)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                        ..default()
                    },
                    BackgroundColor(theme::BUTTON_BG),
                    BorderColor::all(theme::BUTTON_BORDER),
                ))
                .with_children(|b| {
                    b.spawn(label_bundle(ValueLabel::Language));
                });
                row.spawn(theme::button_primary(
                    UiAction::CharConfirm,
                    "create.confirm",
                    190.0,
                ));
                row.spawn(theme::button_i18n(
                    UiAction::GoSlotSelect,
                    "common.back",
                    110.0,
                ));
            });
        });
}

/// Layar pengaturan lengkap.
pub fn spawn_settings(mut commands: Commands) {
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
                row_gap: px(8),
                padding: UiRect::all(px(16)),
                ..default()
            },
            BackgroundColor(theme::BG),
            ScreenUi,
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            theme::spawn_grid_backdrop(root);
            theme::spawn_console_header(root, "settings.title", "menu.hero.status");
            root.spawn((
                Text::new(""),
                I18nText::new("settings.title"),
                theme::font(30.0),
                TextColor(theme::TEXT),
            ));
            root.spawn((
                Text::new(""),
                I18nText::new("settings.note"),
                theme::font(12.0),
                TextColor(theme::TEXT_DIM),
            ));

            // Bahasa.
            spawn_settings_row(
                root,
                "settings.language",
                ValueLabel::Language,
                &[(UiAction::SettingsLang, None)],
            );
            // Preset grafik.
            spawn_settings_row(
                root,
                "settings.graphics",
                ValueLabel::Graphics,
                &[(UiAction::SettingsGraphics, None)],
            );
            // Sensitivitas.
            spawn_settings_row(
                root,
                "settings.sensitivity",
                ValueLabel::Sensitivity,
                &[
                    (UiAction::SettingsSensDown, Some("-")),
                    (UiAction::SettingsSensUp, Some("+")),
                ],
            );
            // Volume.
            spawn_settings_row(
                root,
                "settings.volume",
                ValueLabel::Volume,
                &[
                    (UiAction::SettingsVolDown, Some("-")),
                    (UiAction::SettingsVolUp, Some("+")),
                ],
            );
            // Mute efek.
            spawn_settings_row(
                root,
                "settings.mute",
                ValueLabel::Mute,
                &[(UiAction::SettingsMuteToggle, None)],
            );
            // Auto downgrade.
            spawn_settings_row(
                root,
                "settings.auto_downgrade",
                ValueLabel::Auto,
                &[(UiAction::SettingsAutoToggle, None)],
            );
            // Tampilan FPS di HUD shift.
            spawn_settings_row(
                root,
                "settings.show_fps",
                ValueLabel::Fps,
                &[(UiAction::SettingsFpsToggle, None)],
            );
            root.spawn(theme::i18n_label(
                "settings.graphics_note",
                13.0,
                theme::TEXT_DIM,
            ));
            root.spawn(theme::i18n_label(
                "settings.auto_note",
                13.0,
                theme::TEXT_DIM,
            ));
            root.spawn(theme::button_primary(
                UiAction::SettingsBack,
                "settings.back",
                220.0,
            ));
        });
}

/// Satu baris pengaturan: label di kiri, nilai/tombol di kanan.
fn spawn_settings_row(
    parent: &mut bevy::ecs::hierarchy::ChildSpawnerCommands,
    label_key: &'static str,
    kind: ValueLabel,
    controls: &[(UiAction, Option<&'static str>)],
) {
    parent
        .spawn((
            Node {
                width: percent(86),
                max_width: px(700),
                min_height: px(48),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(10),
                padding: UiRect::axes(px(12), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(theme::RADIUS)),
                ..default()
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::BUTTON_BORDER),
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(""),
                I18nText::new(label_key),
                theme::font(17.0),
                TextColor(theme::TEXT),
            ));
            row.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(6),
                ..default()
            })
            .with_children(|right| {
                for (action, label) in controls {
                    match label {
                        None => {
                            right
                                .spawn((
                                    Button,
                                    bevy::picking::hover::Hovered::default(),
                                    theme::UiButton {
                                        action: action.clone(),
                                    },
                                    Node {
                                        min_width: px(210),
                                        min_height: px(40),
                                        padding: UiRect::axes(px(12), px(4)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1)),
                                        border_radius: BorderRadius::all(px(theme::RADIUS)),
                                        ..default()
                                    },
                                    BackgroundColor(theme::BUTTON_BG),
                                    BorderColor::all(theme::BUTTON_BORDER),
                                ))
                                .with_children(|b| {
                                    b.spawn(label_bundle(kind));
                                });
                        }
                        Some(symbol) => {
                            right.spawn(theme::button_keypad(action.clone(), *symbol));
                        }
                    }
                }
            });
        });
}

/// Sistem: perbarui semua label nilai dinamis (pengaturan, jeda, buat karakter).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn refresh_value_labels(
    locale: Res<Locale>,
    settings: Res<Settings>,
    new_char: Res<NewCharacter>,
    mut values: Query<
        (&ValueLabel, &mut Text),
        (
            Without<CharNameText>,
            Without<CharErrorText>,
            Without<PathSelectedLabel>,
        ),
    >,
    mut char_name: Query<
        &mut Text,
        (
            With<CharNameText>,
            Without<ValueLabel>,
            Without<PathSelectedLabel>,
        ),
    >,
    mut char_error: Query<
        &mut Text,
        (
            With<CharErrorText>,
            Without<ValueLabel>,
            Without<CharNameText>,
            Without<PathSelectedLabel>,
        ),
    >,
    error: Res<NewCharacterError>,
    mut path_cards: Query<(&PathCard, &mut BorderColor)>,
    mut path_labels: Query<
        (&PathSelectedLabel, &mut Text),
        (
            Without<ValueLabel>,
            Without<CharNameText>,
            Without<CharErrorText>,
        ),
    >,
) {
    for (kind, mut text) in &mut values {
        let next = value_label_text(&locale, &settings, *kind);
        if text.as_str() != next {
            **text = next;
        }
    }
    for mut text in &mut char_name {
        let next = if new_char.name.is_empty() {
            "_".to_string()
        } else {
            new_char.name.clone()
        };
        if text.as_str() != next {
            **text = next;
        }
    }
    // Kartu jalur aktif: border aksen + label teks (game-ui-ux: jangan
    // mengandalkan warna saja sebagai penanda).
    for (card, mut border) in &mut path_cards {
        let selected = (new_char.path == CareerPath::OfficeIt) == card.0;
        *border = BorderColor::all(if selected {
            theme::ACCENT
        } else {
            theme::BUTTON_BORDER
        });
    }
    for (label, mut text) in &mut path_labels {
        let selected = (new_char.path == CareerPath::OfficeIt) == label.0;
        let next = if selected {
            locale.t("create.path.selected")
        } else {
            String::new()
        };
        if text.as_str() != next {
            **text = next;
        }
    }
    for mut text in &mut char_error {
        let next = if error.0 {
            locale.t("create.error_name")
        } else {
            String::new()
        };
        if text.as_str() != next {
            **text = next;
        }
    }
}

/// Sistem: ketikan keyboard fisik di layar buat karakter (desktop).
pub fn character_keyboard_input(
    state: Res<State<GameState>>,
    mut events: MessageReader<KeyboardInput>,
    mut pending: ResMut<PendingAction>,
) {
    if *state.get() != GameState::CharacterCreate {
        return;
    }
    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        match event.key_code {
            KeyCode::Backspace => pending.push(UiAction::CharBackspace),
            KeyCode::Enter => pending.push(UiAction::CharConfirm),
            _ => {
                if let Some(text) = &event.text {
                    for ch in text.chars() {
                        if ch.is_ascii_alphabetic() {
                            pending.push(UiAction::CharKey(ch.to_ascii_uppercase()));
                        } else if ch == ' ' {
                            pending.push(UiAction::CharKey(' '));
                        }
                    }
                }
            }
        }
    }
}

const RANDOM_NAMES: [&str; 10] = [
    "Raka", "Sinta", "Bima", "Nadia", "Dewi", "Arif", "Tari", "Yoga", "Laras", "Fajar",
];

/// Sistem: proses aksi menu, pemilihan slot, buat karakter, dan pengaturan.
#[allow(clippy::too_many_arguments, clippy::collapsible_match)]
pub fn handle_menu_actions(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut next_phase: ResMut<NextState<ShiftPhase>>,
    mut settings: ResMut<Settings>,
    mut locale: ResMut<Locale>,
    dir: Res<DataDir>,
    mut active: ResMut<ActiveGame>,
    mut new_char: ResMut<NewCharacter>,
    mut new_error: ResMut<NewCharacterError>,
    mut settings_return: ResMut<SettingsReturn>,
    mut tutorial: ResMut<TutorialState>,
    mut exit: MessageWriter<AppExit>,
) {
    // GoMainMenu saat Shift milik handler dialog (briefing Menu
    // Utama): jangan diambil di sini lalu dibuang karena state
    // Shift tidak ada di daftar layar menu, tombolnya jadi mati.
    let in_shift = *state.get() == GameState::Shift;
    let actions = pending.take_where(|action| {
        matches!(
            action,
            UiAction::GoSlotSelect | UiAction::GoSettings | UiAction::GoAbout
        ) || (!in_shift && matches!(action, UiAction::GoMainMenu))
            || matches!(action, |UiAction::QuitApp| UiAction::SlotChosen(_)
                | UiAction::BackToSlotSelect
                | UiAction::CharKey(_)
                | UiAction::CharBackspace
                | UiAction::CharClear
                | UiAction::CharRandom
                | UiAction::CharToggleLang
                | UiAction::CharSelectPath(_)
                | UiAction::CharConfirm
                | UiAction::SettingsLang
                | UiAction::SettingsGraphics
                | UiAction::SettingsSensUp
                | UiAction::SettingsSensDown
                | UiAction::SettingsVolUp
                | UiAction::SettingsVolDown
                | UiAction::SettingsMuteToggle
                | UiAction::SettingsAutoToggle
                | UiAction::SettingsFpsToggle
                | UiAction::SettingsBack)
    });
    if actions.is_empty() {
        return;
    }
    let current = *state.get();
    for action in actions {
        match action {
            UiAction::GoSlotSelect => {
                if current == GameState::MainMenu
                    || current == GameState::SlotSelect
                    || current == GameState::CharacterCreate
                {
                    next_state.set(GameState::SlotSelect);
                }
            }
            UiAction::GoSettings => {
                if current == GameState::MainMenu {
                    settings_return.0 = GameState::MainMenu;
                    next_state.set(GameState::Settings);
                }
            }
            UiAction::GoAbout => {
                if current == GameState::MainMenu {
                    next_state.set(GameState::About);
                }
            }
            UiAction::GoMainMenu => {
                if matches!(
                    current,
                    GameState::SlotSelect | GameState::About | GameState::CharacterCreate
                ) {
                    next_state.set(GameState::MainMenu);
                }
            }
            UiAction::QuitApp => {
                if current == GameState::MainMenu {
                    exit.write(AppExit::Success);
                }
            }
            UiAction::SlotChosen(slot) => {
                if current != GameState::SlotSelect {
                    continue;
                }
                match read_slot(&dir.0, slot) {
                    SlotLoad::Loaded(data) => {
                        let data = *data;
                        settings.lang = data.language;
                        locale.set_lang(data.language);
                        persist_settings(&settings, &dir);
                        let tutorial_done = data.tutorial_done;
                        active.set(slot, data);
                        if tutorial_done {
                            next_phase.set(ShiftPhase::Briefing);
                            next_state.set(GameState::Shift);
                        } else {
                            tutorial.page = 0;
                            tutorial.from_pause = false;
                            new_char.slot = slot;
                            next_state.set(GameState::Tutorial);
                        }
                    }
                    SlotLoad::Empty | SlotLoad::Broken { .. } => {
                        new_char.slot = slot;
                        new_char.name = "Raka".to_string();
                        new_char.lang = settings.lang;
                        new_char.path = CareerPath::Noc;
                        new_error.0 = false;
                        next_state.set(GameState::CharacterCreate);
                    }
                }
            }
            UiAction::BackToSlotSelect => {
                if current == GameState::CharacterCreate {
                    next_state.set(GameState::SlotSelect);
                }
            }
            UiAction::CharKey(ch) => {
                if current == GameState::CharacterCreate && new_char.name.len() < 16 {
                    new_char.name.push(ch);
                    new_error.0 = false;
                }
            }
            UiAction::CharBackspace => {
                if current == GameState::CharacterCreate {
                    new_char.name.pop();
                }
            }
            UiAction::CharClear => {
                if current == GameState::CharacterCreate {
                    new_char.name.clear();
                }
            }
            UiAction::CharRandom => {
                if current == GameState::CharacterCreate {
                    let idx = (new_char.name.len()
                        + new_char.slot
                        + (crate::save::model::unix_now() % 10) as usize)
                        % RANDOM_NAMES.len();
                    new_char.name = RANDOM_NAMES[idx].to_string();
                    new_error.0 = false;
                }
            }
            UiAction::CharToggleLang => {
                if current == GameState::CharacterCreate {
                    let next = settings.lang.toggled();
                    settings.lang = next;
                    new_char.lang = next;
                    locale.set_lang(next);
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::CharSelectPath(office) => {
                if current == GameState::CharacterCreate {
                    new_char.path = if office {
                        CareerPath::OfficeIt
                    } else {
                        CareerPath::Noc
                    };
                }
            }
            UiAction::CharConfirm => {
                if current != GameState::CharacterCreate {
                    continue;
                }
                let name = new_char.name.trim().to_string();
                if name.is_empty() || name.chars().count() > 16 {
                    new_error.0 = true;
                    continue;
                }
                let data = SaveData::new_character(&name, new_char.path, new_char.lang);
                active.set(new_char.slot, data);
                settings.lang = new_char.lang;
                locale.set_lang(new_char.lang);
                persist_settings(&settings, &dir);
                if let Err(err) = active.save(&dir) {
                    warn!("gagal menyimpan karakter baru: {err}");
                }
                tutorial.page = 0;
                tutorial.from_pause = false;
                next_state.set(GameState::Tutorial);
            }
            UiAction::SettingsLang => {
                if current == GameState::Settings {
                    let next = settings.lang.toggled();
                    settings.lang = next;
                    locale.set_lang(next);
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsGraphics => {
                if current == GameState::Settings {
                    settings.cycle_graphics();
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsSensDown => {
                if current == GameState::Settings {
                    settings.bump_sensitivity(-0.15);
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsSensUp => {
                if current == GameState::Settings {
                    settings.bump_sensitivity(0.15);
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsVolDown => {
                if current == GameState::Settings {
                    settings.bump_volume(-0.1);
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsVolUp => {
                if current == GameState::Settings {
                    settings.bump_volume(0.1);
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsMuteToggle => {
                if current == GameState::Settings {
                    settings.muted = !settings.muted;
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsAutoToggle => {
                if current == GameState::Settings {
                    settings.auto_downgrade = !settings.auto_downgrade;
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsFpsToggle => {
                if current == GameState::Settings {
                    settings.show_fps = !settings.show_fps;
                    persist_settings(&settings, &dir);
                }
            }
            UiAction::SettingsBack => {
                if current == GameState::Settings {
                    next_state.set(settings_return.0);
                }
            }
            _ => {}
        }
    }
}
