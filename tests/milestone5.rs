//! Uji Milestone 5: 3 perusahaan beda skala/topologi/merek, resign/lamar/
//! wawancara/tawaran, pindah 1x lalu main 1 shift di perusahaan baru,
//! XP/reputasi terbawa, perusahaan lama jadi kompetitor, event cuaca/
//! listrik/DDoS/VIP/audit/penarikan jalur baru, anggaran Kepala NOC,
//! dan migrasi save v4 -> v5.

use std::collections::BTreeSet;

use it_sims::career::company::{
    BudgetError, TransferError, accept_offer, budget_upgrade_level, companies, company_by_id,
    compute_offer, grant_shift_budget, reject_offer, spend_budget, start_interview,
    topology_for_company, transfer_eligible,
};
use it_sims::incidents::{generate_plan, generate_plan_full, pool_for_company, simulate_shifts};
use it_sims::network::validate::validate_network;
use it_sims::save::migrate::migrate_value;
use it_sims::save::model::{SAVE_VERSION, SaveData};
use it_sims::shift::prepare_plan;
use it_sims::shift::recap::finish_shift_for;

fn engineer() -> SaveData {
    SaveData {
        name: "Penguji".to_string(),
        rank: "engineer_noc".to_string(),
        xp: 4_200,
        reputation: 82,
        money: 1_750_000,
        day: 30,
        owned_tools: vec!["opm_pro".to_string()],
        completed_curriculum_tasks: vec!["m01t1".to_string()],
        ..Default::default()
    }
}

fn answer_all_correct(data: &SaveData, target: &str) -> it_sims::career::company::JobOffer {
    let mut session = start_interview(data, target).expect("wawancara harus bisa mulai");
    assert_eq!(session.challenges.len(), 3, "wawancara tepat 3 skenario");
    while let Some(challenge) = session.current().cloned() {
        assert!(session.answer(challenge.correct));
    }
    assert!(session.is_done());
    assert_eq!(session.score(), 100);
    compute_offer(data, &session)
}

#[test]
fn three_companies_differ_in_scale_topology_and_brand() {
    assert_eq!(companies().len(), 3);
    let scales: BTreeSet<_> = companies().iter().map(|c| c.scale).collect();
    let brands: BTreeSet<_> = companies().iter().map(|c| c.dominant_brand).collect();
    let splitters: BTreeSet<_> = companies().iter().map(|c| c.splitter_ratio).collect();
    assert_eq!(scales.len(), 3, "skala harus beda semua");
    assert_eq!(brands.len(), 3, "merek dominan harus beda semua");
    assert_eq!(splitters, BTreeSet::from([4, 8, 16]));

    let mut node_counts = BTreeSet::new();
    for company in companies() {
        let topology = topology_for_company(company.id, &[]);
        let issues = validate_network(&topology);
        assert!(
            issues.is_empty(),
            "topologi {} harus sehat: {issues:?}",
            company.id
        );
        node_counts.insert(topology.nodes.len());
        // Router hanya core ruang NOC, pelanggan ONT remote F663.
        assert_eq!(
            topology.node("router-core").unwrap().device_model,
            company.router_model
        );
        assert_eq!(
            topology.node("client-1").unwrap().device_model,
            "Zetia ZX-ONT F663"
        );
        let olt = topology.node("olt-1").unwrap();
        assert_eq!(olt.device_model, company.olt_model);
        let pon = olt.interface("pon0").unwrap().pon_profile.as_ref().unwrap();
        assert!(pon.name.contains(&format!("1:{}", company.splitter_ratio)));
        // VLAN manajemen perusahaan dipakai interface LAN router.
        let lan = topology
            .node("router-core")
            .unwrap()
            .interface("ether2-lan")
            .unwrap();
        assert_eq!(lan.vlan, company.vlan_base);
    }
    assert_eq!(node_counts.len(), 3, "jumlah node topologi harus beda");
    let carrier = topology_for_company("carrier_big", &[]);
    assert!(carrier.link("link-bb-router-backup").is_some());
    assert!(
        topology_for_company("local_isp", &[])
            .link("link-bb-router-backup")
            .is_none()
    );
}

#[test]
fn transfer_locked_for_junior_and_reject_changes_nothing() {
    let junior = SaveData::default();
    assert_eq!(transfer_eligible(&junior), Err(TransferError::LockedRank));
    assert_eq!(
        start_interview(&junior, "city_isp"),
        Err(TransferError::LockedRank)
    );

    let data = engineer();
    assert_eq!(
        start_interview(&data, "local_isp"),
        Err(TransferError::SameCompany)
    );
    assert_eq!(
        start_interview(&data, "tidak_ada"),
        Err(TransferError::UnknownCompany)
    );

    // Wawancara deterministik hari yang sama (anti farming reload).
    let a = start_interview(&data, "carrier_big").unwrap();
    let b = start_interview(&data, "carrier_big").unwrap();
    assert_eq!(a, b);

    // Menolak tawaran tidak dihukum: save persis sama.
    let offer = answer_all_correct(&data, "carrier_big");
    let before = data.clone();
    reject_offer(&data, &offer);
    assert_eq!(data, before);
}

#[test]
fn move_once_then_play_one_shift_in_new_company() {
    let mut data = engineer();
    let xp_before = data.xp;
    let rep_before = data.reputation;
    let money_before = data.money;
    let old_topology = topology_for_company(&data.company, &data.company_upgrades);
    let old_pool: BTreeSet<_> = pool_for_company(&data.rank, &data.company)
        .iter()
        .map(|d| d.id.clone())
        .collect();

    let offer = answer_all_correct(&data, "carrier_big");
    assert!(
        offer.shift_pay > 300_000,
        "tawaran carrier harus di atas gaji dasar Engineer: {}",
        offer.shift_pay
    );
    let outcome = accept_offer(&mut data, &offer).expect("tawaran harus bisa diterima");
    assert_eq!(outcome.from_company, "local_isp");
    assert_eq!(outcome.to_company, "carrier_big");
    assert_eq!(outcome.competitor_company, "local_isp");

    // XP/reputasi/jabatan/uang/alat/kurikulum ikut persis.
    assert_eq!(data.xp, xp_before);
    assert_eq!(data.reputation, rep_before);
    assert_eq!(data.money, money_before);
    assert_eq!(data.rank, "engineer_noc");
    assert_eq!(data.owned_tools, vec!["opm_pro".to_string()]);
    assert_eq!(data.completed_curriculum_tasks, vec!["m01t1".to_string()]);
    assert_eq!(data.company, "carrier_big");
    assert_eq!(data.previous_company, "local_isp");
    assert_eq!(data.competitor_company, "local_isp");
    assert_eq!(data.company_transfers, 1);
    assert_eq!(data.salary_permille, offer.salary_permille);

    // Topologi dan pool insiden berubah nyata.
    let new_topology = topology_for_company(&data.company, &data.company_upgrades);
    assert_ne!(old_topology.nodes.len(), new_topology.nodes.len());
    assert_ne!(
        old_topology.node("router-core").unwrap().device_model,
        new_topology.node("router-core").unwrap().device_model
    );
    let new_pool: BTreeSet<_> = pool_for_company(&data.rank, &data.company)
        .iter()
        .map(|d| d.id.clone())
        .collect();
    assert_ne!(old_pool, new_pool);
    assert!(new_pool.contains("anycast_dns_capacity"));
    assert!(!new_pool.contains("genset_fuel_low"));

    // Main 1 shift di perusahaan baru: rencana milik carrier, semua task
    // dari pool carrier, gaji rekap mengikuti tawaran.
    data.day += 1;
    let plan = prepare_plan(1, &data);
    assert_eq!(plan.company_id, "carrier_big");
    assert!(!plan.tasks.is_empty());
    for task in &plan.tasks {
        assert!(
            new_pool.contains(&task.definition_id),
            "task {} harus dari pool carrier",
            task.definition_id
        );
        assert!(
            company_by_id("carrier_big")
                .unwrap()
                .device_ids
                .contains(&task.variables.device_id.as_str()),
            "perangkat variabel {} harus dominan carrier",
            task.variables.device_id
        );
    }
    let sim = simulate_shifts(1, data.day, &data.company, &data.rank, 1);
    assert_eq!(sim.len(), 1);
    assert!(sim[0].xp_gained > 0);

    let recap = finish_shift_for(&mut data, plan.total(), 0, plan.total(), 200, 5, false);
    assert_eq!(recap.salary, offer.shift_pay);
    assert_eq!(data.money, money_before + offer.shift_pay);
    assert_eq!(data.xp, xp_before, "rekap tidak mengubah XP task");
}

#[test]
fn fired_character_can_apply_elsewhere_with_rehire_reputation() {
    let mut data = SaveData {
        reputation: 0,
        fired_count: 1,
        ..Default::default()
    };
    assert_eq!(transfer_eligible(&data), Ok(()));
    let offer = answer_all_correct(&data, "city_isp");
    accept_offer(&mut data, &offer).unwrap();
    assert_eq!(data.company, "city_isp");
    assert_eq!(data.reputation, 40);
    assert_eq!(data.competitor_company, "local_isp");
}

#[test]
fn old_company_appears_as_competitor_event() {
    let mut competitor_days = 0;
    for day in 3..=120 {
        let plan = generate_plan_full(
            1,
            day,
            "carrier_big",
            "engineer_noc",
            &[],
            Some("local_isp"),
        );
        if plan.event_key == "event.competitor" {
            competitor_days += 1;
            assert_eq!(plan.competitor_id.as_deref(), Some("local_isp"));
            let task_id = plan.event_task_id.clone().expect("event punya task");
            assert!(plan.tasks.iter().any(|t| t.definition_id == task_id));
        } else {
            assert!(plan.competitor_id.is_none());
        }
    }
    assert!(competitor_days > 0, "event kompetitor harus pernah muncul");

    // Tanpa perusahaan lama, event kompetitor tidak pernah muncul.
    for day in 3..=60 {
        let plan = generate_plan(1, day, "carrier_big", "engineer_noc", &[]);
        assert_ne!(plan.event_key, "event.competitor");
    }
}

#[test]
fn all_event_kinds_occur_and_guarantee_their_task() {
    let mut seen = BTreeSet::new();
    for (company, rank) in [
        ("local_isp", "senior_noc"),
        ("city_isp", "senior_noc"),
        ("carrier_big", "senior_noc"),
        ("carrier_big", "kepala_noc"),
    ] {
        for day in 3..=240 {
            let plan = generate_plan(2, day, company, rank, &[]);
            seen.insert(plan.event_key);
            if plan.event_key != "event.none" {
                let task_id = plan
                    .event_task_id
                    .clone()
                    .unwrap_or_else(|| panic!("event {} harus punya task", plan.event_key));
                assert!(
                    plan.tasks.iter().any(|t| t.definition_id == task_id),
                    "task event {task_id} harus ada di rencana {} hari {day}",
                    plan.event_key
                );
                assert!(
                    pool_for_company(rank, company)
                        .iter()
                        .any(|d| d.id == task_id),
                    "task event {task_id} tidak boleh bocor pool/jabatan"
                );
            }
            if matches!(
                plan.event_key,
                "event.weather" | "event.power" | "event.ddos"
            ) {
                assert_eq!(plan.event_sla_permille, 900);
            }
            if plan.event_key == "event.weather" {
                assert_eq!(plan.weather_key, "weather.storm");
            }
        }
    }
    for expected in [
        "event.weather",
        "event.power",
        "event.ddos",
        "event.vip",
        "event.audit",
        "event.new_route",
    ] {
        assert!(
            seen.contains(expected),
            "event {expected} harus pernah muncul"
        );
    }
}

#[test]
fn kepala_budget_grant_spend_and_effects() {
    // Bukan Kepala: tidak ada anggaran, belanja ditolak.
    let mut engineer_data = engineer();
    assert_eq!(grant_shift_budget(&mut engineer_data), 0);
    assert_eq!(engineer_data.budget_balance, 0);
    assert_eq!(
        spend_budget(&mut engineer_data, "backbone_capacity"),
        Err(BudgetError::NotKepala)
    );

    let mut kepala = SaveData {
        rank: "kepala_noc".to_string(),
        company: "city_isp".to_string(),
        xp: 25_000,
        day: 90,
        ..Default::default()
    };
    // Anggaran per shift perusahaan kota, lalu belanja backbone + UPS + SFP.
    assert_eq!(grant_shift_budget(&mut kepala), 5_000_000);
    assert_eq!(
        spend_budget(&mut kepala, "backbone_capacity"),
        Ok(4_000_000)
    );
    assert_eq!(kepala.budget_balance, 1_000_000);
    assert_eq!(
        spend_budget(&mut kepala, "olt_capacity"),
        Err(BudgetError::NotEnoughBudget)
    );
    assert_eq!(
        spend_budget(&mut kepala, "tidak_ada"),
        Err(BudgetError::UnknownUpgrade)
    );

    // Efek topologi: kapasitas backbone naik persis 1 Gbps per level.
    let before = topology_for_company("city_isp", &[]);
    let after = topology_for_company("city_isp", &kepala.company_upgrades);
    assert_eq!(
        after.link("link-bb-router").unwrap().capacity_mbps,
        before.link("link-bb-router").unwrap().capacity_mbps + 1_000
    );

    grant_shift_budget(&mut kepala);
    grant_shift_budget(&mut kepala);
    assert_eq!(spend_budget(&mut kepala, "ups_capacity"), Ok(2_500_000));
    assert_eq!(spend_budget(&mut kepala, "sfp_stock"), Ok(1_000_000));
    assert_eq!(budget_upgrade_level(&kepala, "ups_capacity"), 1);

    // Mitigasi: event listrik tidak lagi menekan SLA, task fisik longgar.
    let mut power_day = None;
    for day in 3..=240 {
        let mut probe = kepala.clone();
        probe.day = day;
        let plan = prepare_plan(1, &probe);
        assert_eq!(plan.physical_sla_permille, 1100);
        if plan.event_key == "event.power" {
            power_day = Some(plan);
            break;
        }
    }
    let power_plan = power_day.expect("event listrik harus muncul dalam rentang");
    assert_eq!(
        power_plan.event_sla_permille, 1000,
        "UPS meniadakan tekanan SLA"
    );

    // Harga naik per level dan level maksimum 5 dibatasi.
    kepala.budget_balance = 100_000_000;
    assert_eq!(spend_budget(&mut kepala, "sfp_stock"), Ok(2_000_000));
    assert_eq!(spend_budget(&mut kepala, "sfp_stock"), Ok(3_000_000));
    assert_eq!(spend_budget(&mut kepala, "sfp_stock"), Ok(4_000_000));
    assert_eq!(spend_budget(&mut kepala, "sfp_stock"), Ok(5_000_000));
    assert_eq!(
        spend_budget(&mut kepala, "sfp_stock"),
        Err(BudgetError::MaxLevel)
    );

    // Rekap Kepala memberi anggaran shift berikutnya.
    let balance_before = kepala.budget_balance;
    let recap = finish_shift_for(&mut kepala, 5, 0, 5, 300, 4, false);
    assert_eq!(recap.budget_granted, 5_000_000);
    assert_eq!(kepala.budget_balance, balance_before + 5_000_000);
}

#[test]
fn save_v4_migrates_to_v5_with_company_defaults() {
    assert_eq!(SAVE_VERSION, 7);
    let mut value = serde_json::to_value(SaveData::default()).unwrap();
    value["save_version"] = serde_json::json!(4);
    let obj = value.as_object_mut().unwrap();
    for field in [
        "previous_company",
        "competitor_company",
        "company_transfers",
        "salary_permille",
        "budget_balance",
        "company_upgrades",
        "budget_spent",
    ] {
        obj.remove(field);
    }
    let migrated = migrate_value(value).expect("save v4 harus termigrasi ke v5");
    assert_eq!(migrated.save_version, SAVE_VERSION);
    assert_eq!(migrated.salary_permille, 1000);
    assert!(migrated.competitor_company.is_empty());
    assert_eq!(migrated.company_transfers, 0);
    assert_eq!(migrated.budget_balance, 0);

    // Roundtrip field M5 utuh.
    let mut data = engineer();
    let offer = answer_all_correct(&data, "city_isp");
    accept_offer(&mut data, &offer).unwrap();
    data.budget_balance = 123_000;
    let json = serde_json::to_value(&data).unwrap();
    let back = migrate_value(json).unwrap();
    assert_eq!(back, data);
}

#[test]
fn company_i18n_keys_exist_in_both_languages() {
    let id: serde_json::Value =
        serde_json::from_str(include_str!("../assets/i18n/id.json")).unwrap();
    let en: serde_json::Value =
        serde_json::from_str(include_str!("../assets/i18n/en.json")).unwrap();
    let mut keys: Vec<String> = companies()
        .iter()
        .map(|c| format!("company.{}", c.id))
        .collect();
    for key in [
        "company.title",
        "company.resign",
        "company.interview_title",
        "company.offer_title",
        "company.budget_title",
        "event.weather",
        "event.power",
        "event.ddos",
        "event.vip",
        "event.audit",
        "event.new_route",
        "event.competitor",
        "incident.genset_fuel_low.title",
        "incident.tower_storm_chain.title",
        "incident.corporate_vlan_expansion.title",
        "incident.olt_pon_saturation.title",
        "incident.anycast_dns_capacity.title",
        "incident.bgp_peer_flap.title",
    ] {
        keys.push(key.to_string());
    }
    for key in keys {
        assert!(id.get(&key).is_some(), "kunci id {key} harus ada");
        assert!(en.get(&key).is_some(), "kunci en {key} harus ada");
    }
}
