//! Rekap pulang: task, XP, gaji (termasuk lembur malam), reputasi.

use bevy::prelude::Resource;

use crate::career::company;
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
    /// Anggaran upgrade yang diberikan shift ini (Kepala NOC, M5).
    pub budget_granted: u32,
    /// Pelanggan hidup diperbaiki jarak jauh shift ini.
    pub live_customers_repaired: u32,
    /// Komplain pelanggan/endpoint yang muncul shift ini.
    pub live_complaints: u32,
    /// Tower/AP dipulihkan shift ini.
    pub live_towers_restored: u32,
    /// Delta reputasi dari simulasi live (bagian dari rep_delta total).
    pub live_rep_delta: i32,
    pub office_tickets_resolved: u32,
    pub meetings_protected: u32,
    pub meeting_drops: u32,
    pub pages_printed: u32,
    pub security_contained: u32,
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
    // Gaji mengikuti pengali tawaran perusahaan (M5) + lembur malam.
    let salary = company::shift_pay_with_company(data, night);
    data.money = data.money.saturating_add(salary);
    let budget_granted = company::grant_shift_budget(data);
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
        promotion_ready: crate::education::exam::exam_eligible(data).is_ok(),
        budget_granted,
        live_customers_repaired: 0,
        live_complaints: 0,
        live_towers_restored: 0,
        live_rep_delta: 0,
        office_tickets_resolved: 0,
        meetings_protected: 0,
        meeting_drops: 0,
        pages_printed: 0,
        security_contained: 0,
    }
}
