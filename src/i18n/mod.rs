//! Lokalisasi id/en dari `assets/i18n/*.json`.
//!
//! Semua teks UI, tutorial, dan pesan mentor wajib lewat kunci di sini.
//! Berkas JSON ditanam saat kompilasi agar tetap terbaca di Android tanpa IO
//! tambahan; tes `tests/i18n.rs` memastikan kedua bahasa punya kunci sama.

use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

const ID_JSON: &str = include_str!("../../assets/i18n/id.json");
const EN_JSON: &str = include_str!("../../assets/i18n/en.json");

/// Bahasa yang didukung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    Id,
    En,
}

impl Lang {
    /// Bahasa lain untuk tombol ganti bahasa.
    pub const fn toggled(self) -> Self {
        match self {
            Self::Id => Self::En,
            Self::En => Self::Id,
        }
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::En => "en",
        }
    }
}

type Bundle = BTreeMap<String, String>;

fn parse_bundle(json: &str) -> Bundle {
    // Bundle rusak tidak boleh mem-panic startup; error dicatat
    // dan UI menampilkan kunci mentah (terlihat jelas saat tes).
    match serde_json::from_str(json) {
        Ok(bundle) => bundle,
        Err(err) => {
            eprintln!("[it-sims] ERROR bundle i18n rusak: {err}");
            Bundle::new()
        }
    }
}

/// Sumber teks dua bahasa. Ini resource Bevy sekaligus tabel terjemahan.
#[derive(Resource, Debug, Clone)]
pub struct Locale {
    pub lang: Lang,
    id: Bundle,
    en: Bundle,
}

impl Default for Locale {
    fn default() -> Self {
        Self::new(Lang::Id)
    }
}

impl Locale {
    pub fn new(lang: Lang) -> Self {
        Self {
            lang,
            id: parse_bundle(ID_JSON),
            en: parse_bundle(EN_JSON),
        }
    }

    pub fn set_lang(&mut self, lang: Lang) {
        if self.lang != lang {
            self.lang = lang;
        }
    }

    fn bundle(&self) -> &Bundle {
        match self.lang {
            Lang::Id => &self.id,
            Lang::En => &self.en,
        }
    }

    /// Ambil teks untuk kunci; bila kunci hilang, tampilkan kuncinya agar
    /// masalah cepat terlihat saat pengujian.
    pub fn t(&self, key: &str) -> String {
        self.t_params(key, &[])
    }

    /// Teks tanpa alokasi (pinjam dari tabel); kunci hilang -> kunci itu.
    pub fn t_ref<'a>(&'a self, key: &'a str) -> &'a str {
        self.bundle().get(key).map_or(key, String::as_str)
    }

    /// Ambil teks lalu ganti placeholder `{nama}` dengan nilai yang diberikan.
    /// Satu lintasan tanpa `replace` berulang: dashboard live memanggil
    /// ini sekali per detik dengan banyak parameter, cara lama membuat
    /// ratusan alokasi String per refresh.
    pub fn t_params(&self, key: &str, params: &[(&str, String)]) -> String {
        let template = self.bundle().get(key).map_or(key, String::as_str);
        if params.is_empty() {
            return template.to_string();
        }
        let capacity = template.len() + params.iter().map(|(_, value)| value.len()).sum::<usize>();
        let mut out = String::with_capacity(capacity);
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let after_open = &rest[open + 1..];
            let Some(close) = after_open.find('}') else {
                out.push_str(&rest[open..]);
                return out;
            };
            let name = &after_open[..close];
            if let Some((_, value)) = params.iter().find(|(param, _)| *param == name) {
                out.push_str(value);
            } else {
                out.push('{');
                out.push_str(name);
                out.push('}');
            }
            rest = &after_open[close + 1..];
        }
        out.push_str(rest);
        out
    }

    /// True bila kunci ada di kedua bahasa.
    pub fn has_key_both(&self, key: &str) -> bool {
        self.id.contains_key(key) && self.en.contains_key(key)
    }
}

/// Penanda komponen teks yang isinya diambil dari tabel i18n.
#[derive(Component, Debug, Clone, Copy)]
pub struct I18nText {
    pub key: &'static str,
}

impl I18nText {
    pub const fn new(key: &'static str) -> Self {
        Self { key }
    }
}

/// Perbarui teks berpenanda hanya saat bahasa berganti atau komponen
/// baru muncul. Sebelumnya semua teks di-lookup + di-clone String tiap
/// frame (ratusan alokasi/frame di layar aplikasi perangkat).
#[allow(clippy::type_complexity)]
pub fn refresh_i18n_texts(
    locale: Res<Locale>,
    mut texts: ParamSet<(
        Query<(&I18nText, &mut Text)>,
        Query<(&I18nText, &mut Text), Added<I18nText>>,
    )>,
) {
    if locale.is_changed() {
        for (marker, mut text) in &mut texts.p0() {
            let next = locale.t_ref(marker.key);
            if text.as_str() != next {
                **text = next.to_string();
            }
        }
    } else {
        for (marker, mut text) in &mut texts.p1() {
            let next = locale.t_ref(marker.key);
            if text.as_str() != next {
                **text = next.to_string();
            }
        }
    }
}

pub struct I18nPlugin;

impl Plugin for I18nPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Locale>()
            .add_systems(Update, refresh_i18n_texts);
    }
}

/// Data mentah untuk tes paritas kunci (tidak dipakai gameplay).
pub fn raw_bundles() -> (&'static str, &'static str) {
    (ID_JSON, EN_JSON)
}
