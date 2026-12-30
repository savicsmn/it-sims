//! Paritas kunci i18n id/en dan nilai tidak kosong.

use std::collections::BTreeMap;

use it_sims::i18n::{Lang, Locale, raw_bundles};

fn parse(raw: &str) -> BTreeMap<String, String> {
    serde_json::from_str(raw).expect("JSON i18n valid")
}

#[test]
fn id_and_en_have_identical_non_empty_keys() {
    let (id_raw, en_raw) = raw_bundles();
    let id = parse(id_raw);
    let en = parse(en_raw);
    let id_keys: Vec<&String> = id.keys().collect();
    let en_keys: Vec<&String> = en.keys().collect();
    assert_eq!(id_keys, en_keys, "kunci id/en harus sama persis");
    assert!(!id.is_empty());
    for (key, value) in &id {
        assert!(!value.trim().is_empty(), "nilai id kosong: {key}");
        assert!(!en[key].trim().is_empty(), "nilai en kosong: {key}");
    }
}

#[test]
fn locale_translates_and_substitutes_params() {
    let id = Locale::new(Lang::Id);
    let en = Locale::new(Lang::En);
    assert_ne!(id.t("menu.play"), en.t("menu.play"));
    let line = id.t_params("hud.day", &[("day", "2".to_string())]);
    assert!(line.contains('2'));
    assert!(!line.contains("{day}"));
    assert!(id.has_key_both("validate.dns_reachable.title"));
}
