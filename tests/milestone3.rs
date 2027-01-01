//! Uji Milestone 3: generator ter-seed, pool Junior+Engineer, kurva XP
//! simulasi 20 shift, reputasi/dipecat, gaji malam, upgrade alat, save v3.

use it_sims::career::reputation::{self, REHIRE_REPUTATION};
use it_sims::career::salary::{
    BuyToolResult, buy_tool, shift_pay, shift_pay_for, tool_xp_multiplier,
};
use it_sims::career::xp::PROMOTION_XP;
use it_sims::incidents::{
    TaskAction, definition, definitions, generate_plan, pool_for_rank, seed_for, simulate_shifts,
};
use it_sims::save::migrate::migrate_value;
use it_sims::save::model::{SAVE_VERSION, SaveData};
use it_sims::shift::clock::ShiftClock;
use it_sims::shift::recap::finish_shift_for;

#[test]
fn definitions_cover_junior_and_engineer_pools() {
    // 64 pool NOC + 49 pool kantor (termasuk variasi progresi panjang).
    assert_eq!(definitions().len(), 145);
    let junior = pool_for_rank("junior_noc");
    let engineer = pool_for_rank("engineer_noc");
    assert!(junior.iter().all(|d| d.min_rank == "junior_noc"));
    assert!(engineer.len() > junior.len());
    for id in [
        "dns_misconfig",
        "ont_los_remote",
        "vlan_mismatch",
        "ip_conflict",
        "dhcp_exhausted",
        "ap_channel_overlap",
        "check_dashboard",
    ] {
        assert!(definition(id).is_some(), "definisi {id} harus ada");
    }
    // XP dasar sesuai rentang PRD Bagian 9.
    for def in definitions() {
        match def.category.as_str() {
            "routine" => assert!((5..=15).contains(&def.base_xp), "{}", def.id),
            _ if def.min_rank.starts_with("junior_") => {
                assert!((20..=50).contains(&def.base_xp), "{}", def.id)
            }
            _ if def.min_rank.starts_with("engineer_") => {
                assert!((60..=120).contains(&def.base_xp), "{}", def.id)
            }
            // Senior 150-300, Kepala sampai mayor 400 (M4).
            _ => assert!((150..=400).contains(&def.base_xp), "{}", def.id),
        }
    }
}

#[test]
fn generator_is_deterministic_and_variables_change() {
    let a = generate_plan(1, 7, "local_isp", "junior_noc", &[]);
    let b = generate_plan(1, 7, "local_isp", "junior_noc", &[]);
    assert_eq!(a, b, "hari+slot sama harus menghasilkan rencana sama");
    assert_eq!(a.seed, seed_for(1, 7, "local_isp"));

    let c = generate_plan(1, 8, "local_isp", "junior_noc", &[]);
    assert_ne!(a.seed, c.seed);
    let vars_a: Vec<_> = a.tasks.iter().map(|t| &t.variables).collect();
    let vars_c: Vec<_> = c.tasks.iter().map(|t| &t.variables).collect();
    assert_ne!(vars_a, vars_c, "variabel task harus berubah antar hari");

    // Slot berbeda menghasilkan rencana berbeda (anti save-scumming).
    let d = generate_plan(2, 7, "local_isp", "junior_noc", &[]);
    assert_ne!(a.seed, d.seed);
}

#[test]
fn day_one_starts_with_dashboard_then_dns() {
    let plan = generate_plan(1, 1, "local_isp", "junior_noc", &[]);
    assert!(!plan.night);
    assert_eq!(plan.tasks[0].definition_id, "check_dashboard");
    assert_eq!(plan.tasks[0].spawn_at_secs, 0.0);
    assert_eq!(plan.tasks[1].definition_id, "dns_misconfig");
    assert_eq!(plan.tasks[1].definition().action, TaskAction::Config);
    // 2 rutin + 6 insiden untuk Junior siang.
    assert_eq!(plan.total(), 8);
    // Spawn bertahap dan terurut.
    assert!(
        plan.tasks
            .windows(2)
            .all(|w| w[0].spawn_at_secs <= w[1].spawn_at_secs)
    );
}

#[test]
fn engineer_pool_and_night_shift_shape() {
    let plan = generate_plan(1, 3, "local_isp", "engineer_noc", &[]);
    assert_eq!(plan.total(), if plan.night { 5 } else { 9 });
    // Cari hari malam dalam rentang wajar dan periksa bentuknya.
    let night = (3..60)
        .map(|day| generate_plan(1, day, "local_isp", "engineer_noc", &[]))
        .find(|p| p.night)
        .expect("shift malam harus muncul dalam 60 hari");
    assert_eq!(night.total(), 5, "malam: 1 rutin + 4 insiden");
    let clock = ShiftClock {
        elapsed: 0.0,
        night: true,
    };
    assert_eq!(clock.game_minute(), 22 * 60);
}

#[test]
fn simulation_20_shifts_xp_curve_is_slow() {
    let sim = simulate_shifts(1, 1, "local_isp", "junior_noc", 20);
    assert_eq!(sim.len(), 20);
    for shift in &sim {
        println!(
            "hari {:>2} {} task={} xp=+{} total={} rep={}",
            shift.day,
            if shift.night { "malam" } else { "siang" },
            shift.tasks,
            shift.xp_gained,
            shift.total_xp,
            shift.reputation
        );
        assert!(shift.xp_gained > 0);
        assert!((0..=100).contains(&shift.reputation));
    }
    // Promosi tidak boleh tercapai dalam 1-2 shift.
    assert!(sim[0].total_xp < PROMOTION_XP[0]);
    assert!(sim[1].total_xp < PROMOTION_XP[0]);
    // Setelah 20 shift sempurna, XP masuk akal: mendekati tapi tidak
    // melonjak jauh melewati ambang Junior->Engineer (5000).
    let total = sim.last().unwrap().total_xp;
    assert!(
        (1_200..=4_500).contains(&total),
        "total XP 20 shift di luar rentang masuk akal: {total}"
    );
}

#[test]
fn reputation_zero_means_fired_and_rehire_is_lower() {
    assert!(reputation::is_fired(0));
    assert!(!reputation::is_fired(1));
    assert_eq!(reputation::clamp(-8), 0);
    const { assert!(REHIRE_REPUTATION < reputation::START_REPUTATION) };
}

#[test]
fn night_pay_is_overtime_and_recap_records_it() {
    assert_eq!(shift_pay("junior_noc"), 150_000);
    assert_eq!(shift_pay_for("junior_noc", true), 225_000);
    assert_eq!(shift_pay_for("engineer_noc", true), 450_000);

    let mut data = SaveData::default();
    let recap = finish_shift_for(&mut data, 5, 0, 5, 200, 8, true);
    assert!(recap.night);
    assert_eq!(recap.salary, 225_000);
    assert_eq!(data.money, 225_000);
    assert_eq!(recap.total_tasks, 5);
}

#[test]
fn tool_upgrades_cost_money_and_give_bonus() {
    let mut money = 800_000;
    let mut owned: Vec<String> = Vec::new();
    assert_eq!(
        buy_tool(&mut money, &mut owned, "opm_pro"),
        BuyToolResult::Bought
    );
    assert_eq!(money, 100_000);
    assert_eq!(
        buy_tool(&mut money, &mut owned, "opm_pro"),
        BuyToolResult::AlreadyOwned
    );
    assert_eq!(
        buy_tool(&mut money, &mut owned, "splicer_fast"),
        BuyToolResult::NotEnoughMoney
    );
    assert_eq!(
        buy_tool(&mut money, &mut owned, "tidak_ada"),
        BuyToolResult::UnknownTool
    );
    assert!((tool_xp_multiplier(&owned, "physical") - 1.10).abs() < f32::EPSILON);
    assert!((tool_xp_multiplier(&owned, "config") - 1.0).abs() < f32::EPSILON);
}

#[test]
fn save_v2_migrates_to_v3_with_defaults() {
    let mut value = serde_json::to_value(SaveData::default()).unwrap();
    value["save_version"] = serde_json::json!(2);
    let obj = value.as_object_mut().unwrap();
    obj.remove("task_history");
    obj.remove("owned_tools");
    obj.remove("fired_count");
    let migrated = migrate_value(value).expect("save v2 harus termigrasi");
    assert_eq!(migrated.save_version, SAVE_VERSION);
    assert_eq!(SAVE_VERSION, 7);
    assert!(migrated.task_history.is_empty());
    assert!(migrated.owned_tools.is_empty());
}

#[test]
fn task_history_repeat_count_uses_7_day_window() {
    let mut data = SaveData {
        day: 10,
        ..Default::default()
    };
    data.record_task("dns_misconfig", true);
    data.day = 12;
    data.record_task("dns_misconfig", true);
    data.day = 20;
    // Hari ke-10 sudah di luar jendela 7 hari dari hari ke-20.
    assert_eq!(data.repeat_count("dns_misconfig"), 0);
    data.day = 18;
    assert_eq!(data.repeat_count("dns_misconfig"), 1);
    assert!(data.has_done_task("dns_misconfig"));
}
