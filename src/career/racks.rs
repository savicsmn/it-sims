//! Progresi rack ruang server: awal karier 1 rack network, rack lain
//! dibeli bertahap di Store memakai uang game, syarat jabatan, dan
//! bisa digeser antar slot. Susunan tersimpan di save.

use crate::save::model::SaveData;

/// Satu rack yang bisa dimiliki/dibeli di Store kategori Rack/Perangkat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RackProduct {
    pub id: &'static str,
    pub label: &'static str,
    pub price: u32,
    /// Tingkat jabatan minimum: 0 Junior, 1 Engineer, 2 Senior, 3 Kepala.
    pub min_rank_level: usize,
}

pub const RACK_PRODUCTS: [RackProduct; 6] = [
    RackProduct {
        id: "network",
        label: "Rack Network",
        price: 0,
        min_rank_level: 0,
    },
    RackProduct {
        id: "olt",
        label: "Rack OLT GPON",
        price: 4_000_000,
        min_rank_level: 1,
    },
    RackProduct {
        id: "patch",
        label: "Rack Patch Fiber",
        price: 2_500_000,
        min_rank_level: 1,
    },
    RackProduct {
        id: "server",
        label: "Rack Server",
        price: 6_500_000,
        min_rank_level: 2,
    },
    RackProduct {
        id: "power",
        label: "Rack Power UPS/PDU",
        price: 5_000_000,
        min_rank_level: 2,
    },
    RackProduct {
        id: "spare",
        label: "Rack Cadangan",
        price: 1_500_000,
        min_rank_level: 0,
    },
];

pub const RACK_SLOTS: usize = 6;

pub fn rack_product(id: &str) -> Option<&'static RackProduct> {
    RACK_PRODUCTS.iter().find(|r| r.id == id)
}

/// Rack awal sesuai skala perusahaan: kecil 1, menengah 2, besar 3.
pub fn starting_racks(company: &str) -> &'static [&'static str] {
    match company {
        "city_isp" | "kantor_menengah" => &["network", "patch"],
        "carrier_big" | "kantor_besar" => &["network", "olt", "patch"],
        _ => &["network"],
    }
}

fn rank_level(rank: &str) -> usize {
    crate::career::promotion::rank_level(rank) as usize
}

/// Pastikan save punya rack awal perusahaan dan slot valid 6.
/// Dipanggil saat migrasi, buat karakter, dan pindah perusahaan.
pub fn ensure_starting_racks(data: &mut SaveData) {
    for id in starting_racks(&data.company) {
        if !data.owned_racks.iter().any(|r| r == id) {
            data.owned_racks.push((*id).to_string());
        }
    }
    // Slot: tepat 6, hanya rack terbeli, tanpa duplikat.
    let mut slots: Vec<String> = Vec::new();
    for slot in data.rack_slots.iter().take(RACK_SLOTS) {
        if data.owned_racks.iter().any(|r| r == slot) && !slots.contains(slot) {
            slots.push(slot.clone());
        } else {
            slots.push(String::new());
        }
    }
    while slots.len() < RACK_SLOTS {
        slots.push(String::new());
    }
    // Rack terbeli yang belum punya slot masuk slot kosong pertama.
    for id in data.owned_racks.clone() {
        if !slots.contains(&id)
            && let Some(empty) = slots.iter_mut().find(|s| s.is_empty())
        {
            *empty = id;
        }
    }
    data.rack_slots = slots;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyRackResult {
    Bought,
    AlreadyOwned,
    RankTooLow,
    NotEnoughMoney,
    UnknownRack,
}

/// Beli rack di Store: uang game berkurang, rack terpasang di slot
/// kosong pertama dan tersimpan.
pub fn buy_rack(data: &mut SaveData, rack_id: &str) -> BuyRackResult {
    let Some(product) = rack_product(rack_id) else {
        return BuyRackResult::UnknownRack;
    };
    ensure_starting_racks(data);
    if data.owned_racks.iter().any(|r| r == rack_id) {
        return BuyRackResult::AlreadyOwned;
    }
    if rank_level(&data.rank) < product.min_rank_level {
        return BuyRackResult::RankTooLow;
    }
    if data.money < product.price {
        return BuyRackResult::NotEnoughMoney;
    }
    data.money -= product.price;
    data.owned_racks.push(rack_id.to_string());
    ensure_starting_racks(data);
    BuyRackResult::Bought
}

/// Geser rack di slot `from` ke slot `to`; bila terisi, tukar posisi.
pub fn move_rack(data: &mut SaveData, from: usize, to: usize) -> bool {
    ensure_starting_racks(data);
    if from >= RACK_SLOTS || to >= RACK_SLOTS || from == to {
        return false;
    }
    if data.rack_slots.get(from).is_none_or(|slot| slot.is_empty())
        || data.rack_slots.get(to).is_none()
    {
        return false;
    }
    data.rack_slots.swap(from, to);
    true
}

/// Slot rack tertentu, bila terpasang.
pub fn rack_slot(data: &SaveData, rack_id: &str) -> Option<usize> {
    data.rack_slots.iter().position(|s| s == rack_id)
}

/// Penempatan bebas satu rack di lantai ruang server.
#[derive(Debug, Clone, PartialEq)]
pub struct RackPlacement {
    pub id: String,
    pub x: f32,
    pub z: f32,
    pub yaw_deg: f32,
}

/// Posisi awal rack per tipe (penanda pembelian/slot awal).
pub fn default_placement(id: &str) -> RackPlacement {
    let (x, z, yaw_deg) = match id {
        "olt" => (2.42, -2.92, 0.0),
        "server" => (3.34, -2.92, 0.0),
        "patch" => (4.26, -2.92, 0.0),
        "power" => (4.58, -1.35, -90.0),
        "spare" => (4.58, -0.15, -90.0),
        _ => (1.50, -2.92, 0.0),
    };
    RackPlacement {
        id: id.to_string(),
        x,
        z,
        yaw_deg,
    }
}

pub fn placements(data: &SaveData) -> Vec<RackPlacement> {
    data.owned_racks
        .iter()
        .map(|id| {
            data.rack_placements
                .iter()
                .find_map(|raw| {
                    let mut parts = raw.split(':');
                    let pid = parts.next()?;
                    if pid != id {
                        return None;
                    }
                    let x: f32 = parts.next()?.parse().ok()?;
                    let z: f32 = parts.next()?.parse().ok()?;
                    let yaw_deg: f32 = parts.next()?.parse().ok()?;
                    // Save rusak/suntingan tidak boleh menaruh rack
                    // di NaN/inf: transform NaN meracuni culling,
                    // collider, dan bisa membuat driver Mali crash.
                    if !(1.55..=4.55).contains(&x)
                        || !(-3.0..=2.85).contains(&z)
                        || !yaw_deg.is_finite()
                    {
                        return None;
                    }
                    Some(RackPlacement {
                        id: id.clone(),
                        x,
                        z,
                        yaw_deg: yaw_deg.rem_euclid(360.0),
                    })
                })
                .unwrap_or_else(|| default_placement(id))
        })
        .collect()
}

pub fn placement_of(data: &SaveData, id: &str) -> Option<RackPlacement> {
    placements(data).into_iter().find(|p| p.id == id)
}

/// Validasi penempatan bebas: di dalam ruang server, tidak menutup
/// pintu/lorong, tidak tabrakan rack lain, genset, dan meja router.
pub fn placement_valid(data: &SaveData, candidate: &RackPlacement) -> bool {
    if !(1.55..=4.55).contains(&candidate.x) || !(-3.0..=2.85).contains(&candidate.z) {
        return false;
    }
    // Lorong pintu partisi harus bebas.
    if candidate.x < 2.0 && (0.0..=1.6).contains(&candidate.z) {
        return false;
    }
    // Genset dan meja router tetap.
    for (x, z, r) in [(4.25, 2.55, 1.05), (2.92, -2.10, 0.95)] {
        if (candidate.x - x).hypot(candidate.z - z) < r {
            return false;
        }
    }
    placements(data).iter().all(|other| {
        other.id == candidate.id || (candidate.x - other.x).hypot(candidate.z - other.z) >= 0.95
    })
}

/// Pindah/putar rack bebas; tersimpan bila valid.
pub fn set_placement(data: &mut SaveData, candidate: RackPlacement) -> bool {
    if !data.owned_racks.contains(&candidate.id) || !placement_valid(data, &candidate) {
        return false;
    }
    data.rack_placements
        .retain(|raw| !raw.starts_with(&format!("{}:", candidate.id)));
    data.rack_placements.push(format!(
        "{}:{:.2}:{:.2}:{:.0}",
        candidate.id, candidate.x, candidate.z, candidate.yaw_deg
    ));
    true
}
