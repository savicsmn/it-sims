//! Gaji per shift, lembur shift malam, dan upgrade alat pribadi.
//!
//! Angka gaji adalah mata uang game, bukan klaim dunia nyata. Default Junior
//! Rp150.000/shift mengikuti contoh PRD Bagian 9. Shift malam dibayar
//! lembur 1,5x dan XP task malam dikali 1,25 (alert lebih sedikit, lebih
//! berat, SLA lebih ketat).

/// Pengali gaji shift malam.
pub const NIGHT_PAY_MULTIPLIER: f32 = 1.5;
/// Pengali XP task shift malam.
pub const NIGHT_XP_MULTIPLIER: f32 = 1.25;

/// Gaji satu shift siang per ID jabatan.
pub fn shift_pay(rank: &str) -> u32 {
    // Gaji dasar jalur kantor sejajar NOC per tingkat (mata uang game).
    match rank {
        "junior_noc" | "junior_office" => 150_000,
        "engineer_noc" | "engineer_office" => 300_000,
        "senior_noc" | "senior_office" => 550_000,
        "kepala_noc" | "kepala_office" => 900_000,
        _ => 150_000,
    }
}

/// Gaji satu shift termasuk lembur malam.
pub fn shift_pay_for(rank: &str, night: bool) -> u32 {
    let base = shift_pay(rank);
    if night {
        (base as f32 * NIGHT_PAY_MULTIPLIER).round() as u32
    } else {
        base
    }
}

/// Satu alat pribadi yang bisa dibeli dari gaji (PRD Bagian 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolUpgrade {
    pub id: &'static str,
    pub price: u32,
    /// Kategori task yang mendapat bonus XP 10% bila alat dimiliki.
    pub bonus_category: &'static str,
}

pub const TOOL_UPGRADES: [ToolUpgrade; 4] = [
    ToolUpgrade {
        id: "cable_tester_pro",
        price: 500_000,
        bonus_category: "physical",
    },
    ToolUpgrade {
        id: "opm_pro",
        price: 700_000,
        bonus_category: "physical",
    },
    ToolUpgrade {
        id: "laptop_terminal",
        price: 1_000_000,
        bonus_category: "config",
    },
    ToolUpgrade {
        id: "splicer_fast",
        price: 2_000_000,
        bonus_category: "physical",
    },
];

pub fn tool_by_id(id: &str) -> Option<&'static ToolUpgrade> {
    TOOL_UPGRADES.iter().find(|t| t.id == id)
}

/// Hasil percobaan membeli alat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyToolResult {
    Bought,
    AlreadyOwned,
    NotEnoughMoney,
    UnknownTool,
}

/// Beli alat: kurangi uang dan catat kepemilikan. Alat perusahaan dasar
/// selalu tersedia, jadi membeli alat tidak pernah mengunci pemain.
pub fn buy_tool(money: &mut u32, owned: &mut Vec<String>, tool_id: &str) -> BuyToolResult {
    let Some(tool) = tool_by_id(tool_id) else {
        return BuyToolResult::UnknownTool;
    };
    if owned.iter().any(|id| id == tool_id) {
        return BuyToolResult::AlreadyOwned;
    }
    if *money < tool.price {
        return BuyToolResult::NotEnoughMoney;
    }
    *money -= tool.price;
    owned.push(tool_id.to_string());
    BuyToolResult::Bought
}

/// Bonus XP dari alat pribadi untuk kategori task (1.0 bila tidak ada).
pub fn tool_xp_multiplier(owned: &[String], category: &str) -> f32 {
    let mut multiplier = 1.0f32;
    for id in owned {
        if let Some(tool) = tool_by_id(id)
            && tool.bonus_category == category
        {
            multiplier += 0.10;
        }
    }
    multiplier.min(1.30)
}
