//! Uji Milestone 6: jalur IT kantor lengkap memakai mesin yang sama.
//! Buat karakter kantor, 2 shift kantor penuh, lanjut shift sah sampai XP
//! promosi pertama cukup (lama-sulit, tanpa pintas), 1 ujian, promosi
//! pertama tercapai. Plus pool kantor terpisah, tiket karyawan teks,
//! topologi kantor sehat, pindah perusahaan kantor, save/load + migrasi.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

use it_sims::career::company::{
    TransferError, accept_offer, companies_for_path, compute_offer, start_interview,
    topology_for_company,
};
use it_sims::career::office::{employee_ticket, is_office_company, office_companies};
use it_sims::career::promotion::{next_rank, rank_level};
use it_sims::career::salary::shift_pay;
use it_sims::career::xp::next_promotion_xp;
use it_sims::devices::led::NetworkStatus;
use it_sims::education::exam::{ExamError, exam_eligible, finish_exam, start_exam};
use it_sims::i18n::{Lang, Locale};
use it_sims::incidents::{ActiveIncident, DailyPlan, definitions, pool_for_company, pool_for_rank};
use it_sims::network::model::{NetworkState, NodeKind, RouterConfig};
use it_sims::network::simulate::{ping, resolve_dns};
use it_sims::network::validate::validate_network;
use it_sims::save::ActiveGame;
use it_sims::save::migrate::migrate_value;
use it_sims::save::model::{CareerPath, SaveData};
use it_sims::save::storage::{DataDir, SlotLoad, read_slot, save_slot};
use it_sims::shift::clock::ShiftClock;
use it_sims::shift::recap::finish_shift_for;
use it_sims::shift::{ShiftTally, activate_due_task, apply_incident_resolved, begin_working_day};

fn office_character() -> SaveData {
    SaveData::new_character("Sinta", CareerPath::OfficeIt, Lang::Id)
}

/// Mainkan satu shift kantor penuh lewat fungsi shift asli: semua task
/// rencana ter-seed diselesaikan sebelum SLA, lalu rekap + gaji.
fn play_full_shift(game: &mut ActiveGame, dir: &DataDir) -> (u32, u32) {
    let mut clock = ShiftClock::default();
    let mut plan = DailyPlan::default();
    let mut incident = ActiveIncident::default();
    let mut router = RouterConfig::default();
    let mut status = NetworkStatus::default();
    let mut tally = ShiftTally::default();
    let mut network = NetworkState::empty();
    let slot = game.slot.unwrap_or(1);
    begin_working_day(
        slot,
        &mut game.data,
        &mut clock,
        &mut plan,
        &mut incident,
        &mut router,
        &mut status,
        &mut tally,
        &mut network,
    );
    assert!(!plan.night, "kantor tidak ada shift malam");
    assert!(
        plan.total() >= 7,
        "shift penuh minimal 7 task hari {} rank {} dapat {}: {:?}",
        game.data.day,
        game.data.rank,
        plan.total(),
        plan.tasks
            .iter()
            .map(|t| &t.definition_id)
            .collect::<Vec<_>>()
    );
    // Topologi hari ini topologi kantor, bukan NOC/ONT.
    assert!(network.node("printer-kantor").is_some());
    assert!(network.node("olt-1").is_none());

    let total = plan.total();
    let mut guard = 0;
    loop {
        if !incident.is_active() && !activate_due_task(&mut plan, &mut incident, 10_000.0) {
            break;
        }
        let def = incident.definition().expect("definisi task aktif");
        assert_eq!(def.path, "office", "task shift kantor harus pool kantor");
        let vars = incident.variables.clone().expect("variabel task");
        assert!(
            vars.customer.starts_with("Karyawan-"),
            "tiket dari karyawan: {}",
            vars.customer
        );
        let ticket = employee_ticket(def, &vars);
        assert_eq!(ticket.sender, vars.customer);
        assert!(ticket.room.starts_with("Ruang "));
        let gained =
            apply_incident_resolved(game, &mut incident, &mut status, &mut tally, &mut plan, dir);
        assert!(gained > 0, "task selesai memberi XP");
        incident.clear();
        guard += 1;
        assert!(guard <= 20, "shift tidak boleh macet");
    }
    assert_eq!(tally.resolved, total, "semua task shift selesai");
    assert_eq!(tally.failed, 0);
    let recap = finish_shift_for(
        &mut game.data,
        tally.resolved,
        tally.failed,
        total,
        tally.xp_gained,
        tally.rep_delta,
        plan.night,
    );
    assert_eq!(recap.salary, shift_pay(&game.data.rank));
    game.data.day += 1;
    (total, tally.xp_gained)
}

#[test]
fn office_character_starts_as_junior_office() {
    let data = office_character();
    assert_eq!(data.path, CareerPath::OfficeIt);
    assert_eq!(data.rank, "junior_office");
    assert_eq!(data.company, "kantor_kecil");
    assert_eq!(next_rank(&data.rank), Some("engineer_office"));
    assert_eq!(next_promotion_xp(&data.rank), Some(5_000));
    assert_eq!(shift_pay(&data.rank), 150_000);
    // Karakter NOC tidak berubah.
    let noc = SaveData::new_character("Raka", CareerPath::Noc, Lang::Id);
    assert_eq!(noc.rank, "junior_noc");
    assert_eq!(noc.company, "local_isp");
}

#[test]
fn office_pool_is_separate_and_covers_pc_printer_ap_switch_server() {
    for rank in [
        "junior_office",
        "engineer_office",
        "senior_office",
        "kepala_office",
    ] {
        let pool = pool_for_rank(rank);
        assert!(!pool.is_empty(), "pool {rank} kosong");
        assert!(pool.iter().all(|d| d.path == "office"));
        assert!(
            pool.iter()
                .all(|d| rank_level(&d.min_rank) <= rank_level(rank)),
            "pool {rank} bocor jabatan atas"
        );
    }
    for rank in ["junior_noc", "engineer_noc", "senior_noc", "kepala_noc"] {
        assert!(pool_for_rank(rank).iter().all(|d| d.path == "noc"));
    }
    let office_ids: BTreeSet<_> = definitions()
        .iter()
        .filter(|d| d.path == "office")
        .map(|d| d.id.as_str())
        .collect();
    for needle in ["pc", "printer", "ap", "switch", "server"] {
        assert!(
            office_ids.iter().any(|id| id.contains(needle)),
            "insiden kantor {needle} harus ada"
        );
    }
    // Tiap jabatan kantor punya minimal 6 insiden non-rutin untuk ujian.
    for rank in ["engineer_office", "senior_office", "kepala_office"] {
        let count = definitions()
            .iter()
            .filter(|d| d.min_rank == rank && !d.is_routine())
            .count();
        assert!(count >= 6, "pool ujian {rank} hanya {count}");
    }
    // XP kantor rentang PRD Bagian 9 per tingkat.
    for def in definitions().iter().filter(|d| d.path == "office") {
        let (lo, hi) = match (def.min_rank.as_str(), def.is_routine()) {
            (_, true) => (5, 15),
            ("junior_office", _) => (20, 50),
            ("engineer_office", _) => (60, 120),
            ("senior_office", _) => (150, 300),
            _ => (150, 400),
        };
        assert!(
            (lo..=hi).contains(&def.base_xp),
            "{} XP {} di luar {lo}-{hi}",
            def.id,
            def.base_xp
        );
    }
}

#[test]
fn office_topologies_are_healthy_without_noc_devices() {
    let mut node_counts = BTreeSet::new();
    for company in office_companies() {
        let topology = topology_for_company(company.id, &[]);
        let issues = validate_network(&topology);
        assert!(
            issues.is_empty(),
            "topologi {} sehat: {issues:?}",
            company.id
        );
        node_counts.insert(topology.nodes.len());
        assert!(topology.node("printer-kantor").is_some());
        assert!(topology.node("client-1").is_some());
        assert!(
            topology
                .nodes
                .iter()
                .all(|n| n.kind != NodeKind::Olt && !n.device_model.contains("ONT")),
            "kantor tanpa OLT/ONT pelanggan"
        );
        let router = topology.node("router-core").unwrap();
        assert_eq!(router.device_model, company.router_model);
        assert_eq!(
            router.interface("ether2-lan").unwrap().vlan,
            company.vlan_base
        );
        // PC karyawan bisa ping server dan resolve intranet (mesin sama).
        assert!(ping(&topology, "client-1", Ipv4Addr::new(10, 77, 3, 53)).ok);
        assert!(resolve_dns(&topology, "client-1", "intranet.sims").ok);
    }
    assert_eq!(node_counts.len(), 3, "skala kantor beda jumlah node");
}

#[test]
fn two_full_office_shifts_then_lawful_first_promotion() {
    let dir_path = std::env::temp_dir().join(format!("it-sims-m6-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir_path);
    std::fs::create_dir_all(&dir_path).unwrap();
    let dir = DataDir(dir_path.clone());
    let mut game = ActiveGame::default();
    game.set(1, office_character());

    // Ujian terkunci sebelum XP cukup.
    assert_eq!(exam_eligible(&game.data), Err(ExamError::NotEnoughXp));

    // 2 shift kantor penuh (kriteria tes PRD Bagian 18 M6).
    let (tasks1, xp1) = play_full_shift(&mut game, &dir);
    let (tasks2, xp2) = play_full_shift(&mut game, &dir);
    assert!(tasks1 >= 7 && tasks2 >= 7);
    assert!(xp1 > 0 && xp2 > 0);
    assert_eq!(game.data.shifts_worked, 2);
    assert!(game.data.money >= 300_000, "gaji 2 shift masuk");
    // XP lama-sulit: 2 shift jauh dari promosi, tidak ada pintas.
    assert!(
        game.data.xp < 1_000,
        "XP 2 shift kantor {} terlalu cepat",
        game.data.xp
    );
    assert_eq!(exam_eligible(&game.data), Err(ExamError::NotEnoughXp));

    // Lanjut shift sah sampai ambang ujian; harus belasan shift, bukan 1-2.
    let mut shifts = 2;
    while game.data.xp < 5_000 {
        play_full_shift(&mut game, &dir);
        shifts += 1;
        assert!(shifts <= 50, "promosi pertama kelamaan: {shifts} shift");
    }
    assert!(
        shifts >= 20,
        "promosi pertama terlalu cepat: {shifts} shift"
    );
    // Syarat kurikulum: modul 1-2 tuntas sebelum ujian terbuka.
    assert_eq!(
        exam_eligible(&game.data),
        Err(ExamError::CurriculumIncomplete)
    );
    for module in [1u8, 2] {
        for task in it_sims::education::curriculum::module_tasks(module) {
            game.data
                .completed_curriculum_tasks
                .push(task.id.to_string());
        }
        game.data.completed_quizzes.push(module);
    }
    assert_eq!(
        game.data.rank, "junior_office",
        "belum promosi sebelum ujian"
    );

    // 1 ujian promosi tanpa panduan dari pool Engineer kantor.
    let mut session = start_exam(&game.data, 42).expect("ujian kantor bisa mulai");
    assert!(!session.guidance);
    assert_eq!(session.to_rank, "engineer_office");
    assert_eq!(session.challenges.len(), 6);
    for challenge in &session.challenges {
        let def = definitions()
            .iter()
            .find(|d| d.id == challenge.definition_id)
            .unwrap();
        assert_eq!(def.path, "office");
        assert_eq!(def.min_rank, "engineer_office");
    }
    while let Some(challenge) = session.current().cloned() {
        assert!(session.answer(challenge.correct));
    }
    let outcome = finish_exam(&mut game.data, &session);
    assert!(outcome.passed);
    assert_eq!(
        game.data.rank, "engineer_office",
        "promosi pertama tercapai"
    );
    assert_eq!(
        shift_pay(&game.data.rank),
        300_000,
        "gaji naik setelah promosi"
    );

    // Save/load slot mempertahankan jalur, jabatan, XP.
    save_slot(&dir_path, 1, &game.data).unwrap();
    match read_slot(&dir_path, 1) {
        SlotLoad::Loaded(loaded) => {
            assert_eq!(loaded.path, CareerPath::OfficeIt);
            assert_eq!(loaded.rank, "engineer_office");
            assert_eq!(loaded.xp, game.data.xp);
            assert_eq!(loaded.company, "kantor_kecil");
        }
        _ => panic!("slot kantor harus terbaca"),
    }
    let _ = std::fs::remove_dir_all(&dir_path);
}

#[test]
fn office_company_transfer_stays_on_office_path() {
    assert_eq!(companies_for_path(CareerPath::OfficeIt).len(), 3);
    assert!(
        companies_for_path(CareerPath::OfficeIt)
            .iter()
            .all(|c| is_office_company(c.id))
    );
    let mut data = office_character();
    data.rank = "engineer_office".to_string();
    data.xp = 4_000;
    // Tujuan ISP ditolak beda jalur.
    assert_eq!(
        start_interview(&data, "city_isp"),
        Err(TransferError::WrongPath)
    );
    // Pindah ke kantor besar lewat wawancara yang sama.
    let mut session = start_interview(&data, "kantor_besar").expect("wawancara kantor");
    assert_eq!(session.challenges.len(), 3);
    while let Some(challenge) = session.current().cloned() {
        assert!(session.answer(challenge.correct));
    }
    let offer = compute_offer(&data, &session);
    let outcome = accept_offer(&mut data, &offer).expect("tawaran kantor diterima");
    assert_eq!(outcome.to_company, "kantor_besar");
    assert_eq!(data.company, "kantor_besar");
    assert_eq!(data.rank, "engineer_office");
    assert_eq!(data.xp, 4_000, "XP ikut pindah");
    let pool = pool_for_company(&data.rank, &data.company);
    assert!(pool.iter().all(|d| d.path == "office"));
}

#[test]
fn office_save_migration_normalizes_path_fields() {
    // Save v5 jalur kantor tetapi jabatan/perusahaan NOC (tidak selaras)
    // dinormalisasi tanpa mengubah progres.
    let mut value = serde_json::to_value(office_character()).unwrap();
    value["rank"] = serde_json::json!("engineer_noc");
    value["company"] = serde_json::json!("city_isp");
    value["xp"] = serde_json::json!(4_200);
    let migrated = migrate_value(value).expect("migrasi kantor");
    assert_eq!(migrated.path, CareerPath::OfficeIt);
    assert_eq!(migrated.rank, "engineer_office");
    assert_eq!(migrated.company, "kantor_kecil");
    assert_eq!(migrated.xp, 4_200);

    // Save NOC lama tetap persis.
    let noc = SaveData::new_character("Raka", CareerPath::Noc, Lang::Id);
    let back = migrate_value(serde_json::to_value(&noc).unwrap()).unwrap();
    assert_eq!(back, noc);
}

#[test]
fn office_i18n_keys_exist_in_both_languages() {
    let id = Locale::new(Lang::Id);
    let en = Locale::new(Lang::En);
    for key in [
        "rank.junior_office",
        "rank.engineer_office",
        "rank.senior_office",
        "rank.kepala_office",
        "company.kantor_kecil",
        "company.kantor_menengah",
        "company.kantor_besar",
        "create.path.selected",
        "hud.ticket_from",
    ] {
        assert!(id.has_key_both(key), "kunci {key} harus ada id+en");
        assert_ne!(id.t(key), key);
        assert_ne!(en.t(key), key);
    }
    for def in definitions().iter().filter(|d| d.path == "office") {
        assert!(id.has_key_both(&def.title_key()), "judul {}", def.id);
        assert!(id.has_key_both(&def.summary_key()), "ringkasan {}", def.id);
    }
}
