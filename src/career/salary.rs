//! Gaji per shift dan upgrade alat.
//!
//! Angka gaji adalah mata uang game, bukan klaim dunia nyata. Default Junior
//! Rp150.000/shift mengikuti contoh SPESIFIKASI-AI.md Bagian 9.

/// Gaji satu shift per ID jabatan.
pub fn shift_pay(rank: &str) -> u32 {
    match rank {
        "junior_noc" => 150_000,
        "engineer_noc" => 300_000,
        "senior_noc" => 550_000,
        "kepala_noc" => 900_000,
        _ => 150_000,
    }
}
