//! Rekap pulang: task, XP, gaji (termasuk lembur malam), reputasi.

use bevy::prelude::Resource;

use crate::career::{promotion, salary};
use crate::save::model::SaveData;

/// Ringkasan satu shift yang baru selesai untuk layar rekap.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct LastRecap {
    pub day: u32,
    pub night: bool,
    pub resolved: u32,
    pub failed: u32,
    pub total_tasks: u32,
    pub xp: u32,
    pub salary: u32,
    pub rep_delta: i32,
    pub promotion_ready: bool,
}

impl LastRecap {
    /// Kunci catatan mentor sesuai hasil shift.
    pub fn mentor_key(&self) -> &'static str {
        if self.resolved > 0 && self.failed == 0 {
            "recap.mentor_success"
        } else if self.failed > self.resolved {
            "recap.mentor_fail"
        } else if self.resolved > 0 {
            "recap.mentor_success"
        } else {
            "recap.mentor_neutral"
        }
    }
}

/// Tutup shift siang: hitung rekap dan tambahkan gaji ke uang karakter.
pub fn finish_shift(
    data: &mut SaveData,
    resolved: u32,
    failed: u32,
    xp_gained: u32,
    rep_delta: i32,
) -> LastRecap {
    finish_shift_for(
        data,
        resolved,
        failed,
        resolved + failed,
        xp_gained,
        rep_delta,
        false,
    )
}

/// Tutup shift dengan info malam dan total task terencana.
pub fn finish_shift_for(
    data: &mut SaveData,
    resolved: u32,
    failed: u32,
    total_tasks: u32,
    xp_gained: u32,
    rep_delta: i32,
    night: bool,
) -> LastRecap {
    let salary = salary::shift_pay_for(&data.rank, night);
    data.money = data.money.saturating_add(salary);
    data.shifts_worked = data.shifts_worked.saturating_add(1);
    LastRecap {
        day: data.day,
        night,
        resolved,
        failed,
        total_tasks,
        xp: xp_gained,
        salary,
        rep_delta,
        promotion_ready: promotion::xp_ready_for_exam(&data.rank, data.xp),
    }
}
