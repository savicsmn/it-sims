//! Rekap pulang: insiden, XP, gaji, reputasi.

use bevy::prelude::Resource;

use crate::career::salary;
use crate::save::model::SaveData;

/// Ringkasan satu shift yang baru selesai untuk layar rekap.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct LastRecap {
    pub day: u32,
    pub resolved: u32,
    pub failed: u32,
    pub xp: u32,
    pub salary: u32,
    pub rep_delta: i32,
}

impl LastRecap {
    /// Kunci catatan mentor sesuai hasil shift.
    pub fn mentor_key(&self) -> &'static str {
        if self.resolved > 0 {
            "recap.mentor_success"
        } else if self.failed > 0 {
            "recap.mentor_fail"
        } else {
            "recap.mentor_neutral"
        }
    }
}

/// Tutup shift: hitung rekap dan tambahkan gaji ke uang karakter.
pub fn finish_shift(
    data: &mut SaveData,
    resolved: u32,
    failed: u32,
    xp_gained: u32,
    rep_delta: i32,
) -> LastRecap {
    let salary = salary::shift_pay(&data.rank);
    data.money = data.money.saturating_add(salary);
    data.shifts_worked = data.shifts_worked.saturating_add(1);
    LastRecap {
        day: data.day,
        resolved,
        failed,
        xp: xp_gained,
        salary,
        rep_delta,
    }
}
