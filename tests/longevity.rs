//! Uji progresi panjang: game tidak cepat tamat, tetapi juga tidak
//! grind membosankan. Simulasi karier sempurna hanya dari shift
//! (tanpa XP kurikulum/sandbox/bonus alat, tanpa kegagalan SLA):
//! sebelum perubahan Kepala NOC mulai shift 58 dan Kepala kantor
//! shift 79; sesudah perubahan keduanya di kisaran 90-120 shift,
//! dengan tiap jabatan belasan sampai puluhan shift dan pool insiden
//! yang cukup bervariasi di tiap jabatan/perusahaan.

use std::collections::BTreeSet;

use it_sims::career::company::{BUDGET_UPGRADE_MAX_LEVEL, budget_upgrade_price, spend_budget};
use it_sims::career::xp::{PROMOTION_XP, kepala_tier, next_kepala_tier_xp};
use it_sims::education::curriculum::{
    complete_task, promotion_curriculum_complete, required_modules_for_promotion,
};
use it_sims::education::exam::{EXAM_CHALLENGES, ExamError, exam_eligible};
use it_sims::incidents::{definitions, pool_for_company, simulate_career};
use it_sims::save::model::SaveData;

fn rank_start_days(sim: &[it_sims::incidents::CareerSimShift]) -> Vec<(String, u32)> {
    let mut out: Vec<(String, u32)> = Vec::new();
    for shift in sim {
        if out.last().map(|(rank, _)| rank.as_str()) != Some(shift.rank.as_str()) {
            out.push((shift.rank.clone(), shift.day));
        }
    }
    out
}

#[test]
fn perfect_career_takes_about_a_hundred_shifts_not_fifty() {
    for (rank, company) in [
        ("junior_noc", "local_isp"),
        ("junior_noc", "carrier_big"),
        ("junior_office", "kantor_kecil"),
        ("junior_office", "kantor_besar"),
    ] {
        let sim = simulate_career(1, company, rank, 220);
        let starts = rank_start_days(&sim);
        assert_eq!(starts.len(), 4, "{rank}@{company}: {starts:?}");
        // Tiap jabatan dimainkan belasan-puluhan shift: tidak cepat
        // naik, tetapi promosi berikutnya selalu terlihat.
        for window in starts.windows(2) {
            let segment = window[1].1 - window[0].1;
            assert!(
                (20..=50).contains(&segment),
                "{rank}@{company} segmen {} hanya {segment} shift",
                window[0].0
            );
        }
        let kepala_start = starts[3].1;
        assert!(
            (90..=125).contains(&kepala_start),
            "{rank}@{company} Kepala mulai shift {kepala_start}, di luar 90-125"
        );
        // Sesudah Kepala, XP tetap bertambah untuk tingkat penguasaan.
        assert!(sim.last().unwrap().total_xp > PROMOTION_XP[2] + 30_000);
    }
}

#[test]
fn exam_requires_curriculum_modules_of_current_rank() {
    assert_eq!(required_modules_for_promotion("junior_noc"), &[1, 2]);
    assert_eq!(
        required_modules_for_promotion("engineer_office"),
        &[3, 4, 5, 6, 7]
    );
    assert_eq!(required_modules_for_promotion("senior_noc"), &[8, 9, 10]);
    assert!(required_modules_for_promotion("kepala_noc").is_empty());

    let mut data = SaveData {
        rank: "engineer_noc".to_string(),
        xp: PROMOTION_XP[1],
        ..Default::default()
    };
    assert!(!promotion_curriculum_complete(&data));
    assert_eq!(exam_eligible(&data), Err(ExamError::CurriculumIncomplete));
    // Save lama yang sudah melewati ambang tidak rusak: cukup tuntaskan
    // modulnya, XP/jabatan tidak berubah.
    for module in required_modules_for_promotion(&data.rank) {
        for task in it_sims::education::curriculum::module_tasks(*module) {
            data.completed_curriculum_tasks.push(task.id.to_string());
        }
        data.completed_quizzes.push(*module);
    }
    assert!(promotion_curriculum_complete(&data));
    assert_eq!(exam_eligible(&data), Ok(()));
    assert_eq!(data.xp, PROMOTION_XP[1]);
}

#[test]
fn curriculum_repeat_gives_no_xp_so_it_cannot_be_farmed() {
    let mut data = SaveData::default();
    let first = complete_task(&mut data, "m01t1").unwrap();
    assert!(first.xp > 0);
    for _ in 0..20 {
        let repeat = complete_task(&mut data, "m01t1").unwrap();
        assert_eq!(repeat.xp, 0);
    }
    assert_eq!(data.xp, first.xp);
}

#[test]
fn incident_pools_are_varied_per_rank_and_company() {
    assert_eq!(definitions().len(), 145);
    // 4 insiden baru per jabatan per jalur (1 Jan 2027): jumlah definisi
    // per min_rank persis, tidak ada ID duplikat.
    let ids: BTreeSet<_> = definitions().iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids.len(), definitions().len());
    for (rank, count) in [
        ("junior_noc", 31),
        ("engineer_noc", 20),
        ("senior_noc", 16),
        ("kepala_noc", 13),
        ("junior_office", 26),
        ("engineer_office", 15),
        ("senior_office", 12),
        ("kepala_office", 12),
    ] {
        assert_eq!(
            definitions().iter().filter(|d| d.min_rank == rank).count(),
            count,
            "pool {rank}"
        );
    }
    // Pool ujian tiap jabatan tujuan cukup untuk 6 tantangan unik.
    for rank in [
        "engineer_noc",
        "senior_noc",
        "kepala_noc",
        "engineer_office",
        "senior_office",
        "kepala_office",
    ] {
        let count = definitions()
            .iter()
            .filter(|d| d.min_rank == rank && !d.is_routine())
            .count();
        assert!(count >= EXAM_CHALLENGES, "pool ujian {rank} hanya {count}");
    }
    // Pindah perusahaan membuka insiden eksklusif yang berbeda.
    let local: BTreeSet<_> = pool_for_company("kepala_noc", "local_isp")
        .iter()
        .map(|d| d.id.as_str())
        .collect();
    let city: BTreeSet<_> = pool_for_company("kepala_noc", "city_isp")
        .iter()
        .map(|d| d.id.as_str())
        .collect();
    let carrier: BTreeSet<_> = pool_for_company("kepala_noc", "carrier_big")
        .iter()
        .map(|d| d.id.as_str())
        .collect();
    assert!(local.contains("village_fiber_cut"));
    assert!(!city.contains("village_fiber_cut"));
    assert!(city.contains("city_metro_ring_upgrade"));
    assert!(carrier.contains("carrier_mpls_label_mismatch"));
    assert_ne!(local, city);
    assert_ne!(city, carrier);
}

#[test]
fn kepala_endgame_tiers_and_budget_levels_continue() {
    assert_eq!(kepala_tier("senior_noc", 99_999), None);
    assert_eq!(kepala_tier("kepala_noc", PROMOTION_XP[2]), Some(1));
    assert_eq!(
        next_kepala_tier_xp("kepala_noc", PROMOTION_XP[2]),
        Some(PROMOTION_XP[2] + 15_000)
    );
    assert_eq!(
        kepala_tier("kepala_office", PROMOTION_XP[2] + 45_000),
        Some(4)
    );

    // Anggaran Kepala: 5 level, harga naik 1x..5x harga dasar.
    let mut kepala = SaveData {
        rank: "kepala_noc".to_string(),
        budget_balance: 100_000_000,
        ..Default::default()
    };
    let mut prices = Vec::new();
    for _ in 0..BUDGET_UPGRADE_MAX_LEVEL {
        prices.push(budget_upgrade_price(&kepala, "backbone_capacity").unwrap());
        spend_budget(&mut kepala, "backbone_capacity").unwrap();
    }
    assert_eq!(
        prices,
        vec![4_000_000, 8_000_000, 12_000_000, 16_000_000, 20_000_000]
    );
    assert_eq!(budget_upgrade_price(&kepala, "backbone_capacity"), None);
}
