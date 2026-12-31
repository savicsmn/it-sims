//! Glosarium istilah jaringan dua bahasa (PRD Bagian 12).
//!
//! Teks istilah dan definisi hidup di i18n (`edu.glossary.{id}.term`/`.def`)
//! agar paritas id/en terjaga; di sini hanya ID stabilnya.

/// Satu istilah glosarium.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlossaryTerm {
    pub id: &'static str,
    pub term_key: &'static str,
    pub def_key: &'static str,
}

macro_rules! term {
    ($id:literal) => {
        GlossaryTerm {
            id: $id,
            term_key: concat!("edu.glossary.", $id, ".term"),
            def_key: concat!("edu.glossary.", $id, ".def"),
        }
    };
}

/// Istilah glosarium (28 istilah, minimal 24 sesuai kontrak M4).
pub const TERMS: &[GlossaryTerm] = &[
    term!("subnet"),
    term!("gateway"),
    term!("vlan"),
    term!("trunk"),
    term!("pon"),
    term!("redaman"),
    term!("attenuation"),
    term!("sla"),
    term!("failover"),
    term!("qos"),
    term!("dns"),
    term!("dhcp"),
    term!("nat"),
    term!("routing"),
    term!("olt"),
    term!("ont"),
    term!("splitter"),
    term!("sfp"),
    term!("poe"),
    term!("latency"),
    term!("packet_loss"),
    term!("ddos"),
    term!("backup"),
    term!("escalation"),
    term!("fiber"),
    term!("ups"),
    term!("backbone"),
    term!("jitter"),
];

fn normalize(text: &str) -> String {
    text.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

/// Cari istilah berdasarkan ID saja (cocok sebagian, tanpa peduli huruf
/// besar/kecil; spasi dan `-` dianggap `_`). Kueri kosong = semua istilah.
pub fn search_ids(query: &str) -> Vec<&'static GlossaryTerm> {
    let needle = normalize(query);
    TERMS
        .iter()
        .filter(|t| needle.is_empty() || t.id.contains(&needle))
        .collect()
}

/// Cari istilah berdasarkan ID dan teks locale: `texts` memetakan kunci
/// i18n ke teks bahasa aktif (dipakai UI). Cocok sebagian pada ID,
/// istilah, atau definisi.
pub fn search(query: &str, texts: &dyn Fn(&str) -> String) -> Vec<&'static GlossaryTerm> {
    let needle = normalize(query);
    let needle_text = query.trim().to_ascii_lowercase();
    TERMS
        .iter()
        .filter(|t| {
            needle.is_empty()
                || t.id.contains(&needle)
                || texts(t.term_key)
                    .to_ascii_lowercase()
                    .contains(&needle_text)
                || texts(t.def_key).to_ascii_lowercase().contains(&needle_text)
        })
        .collect()
}
