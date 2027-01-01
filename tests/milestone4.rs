//! Uji Milestone 4: kurikulum 10 modul/30 task + kuis, glosarium,
//! sandbox tanpa hukuman, ujian promosi lulus/gagal, pool Senior/Kepala,
//! 4 mini-game tangan, dan migrasi save v3 -> v4.

use std::net::Ipv4Addr;

use it_sims::career::promotion::next_rank;
use it_sims::education::curriculum::{
    CompleteError, MODULES, QUIZ, TASKS, TaskKind, complete_task, module_career_unlocked,
    module_completed, module_progress, module_tasks, module_unlocked, pass_quiz, quiz_questions,
    task,
};
use it_sims::education::exam::{ExamError, exam_eligible, finish_exam, start_exam};
use it_sims::education::glossary::{TERMS, search, search_ids};
use it_sims::education::sandbox::{SANDBOX_XP_PER_DAY, SandboxSession};
use it_sims::incidents::{definition, definitions, pool_for_rank};
use it_sims::minigames::cable::{CableGame, T568B};
use it_sims::minigames::fiber::{FIBER_STEPS, FiberGame, PON_BUDGET_DB, splitter_loss_db};
use it_sims::minigames::psu::{PSU_STEPS, PsuGame};
use it_sims::minigames::record_minigame;
use it_sims::minigames::sfp::{SFP_STEPS, SfpGame};
use it_sims::network::model::{LOCAL_DNS, PUBLIC_DNS};
use it_sims::network::validate::ValidationCode;
use it_sims::save::migrate::migrate_value;
use it_sims::save::model::{SAVE_VERSION, SaveData};

fn save(rank: &str, xp: u32) -> SaveData {
    SaveData {
        rank: rank.to_string(),
        xp,
        ..Default::default()
    }
}

/// Tandai modul syarat promosi jabatan ini tuntas (task + kuis),
/// tanpa mengubah XP save.
fn complete_required_modules(data: &mut SaveData) {
    use it_sims::education::curriculum::required_modules_for_promotion;
    for module in required_modules_for_promotion(&data.rank) {
        for task in module_tasks(*module) {
            if !data
                .completed_curriculum_tasks
                .iter()
                .any(|id| id == task.id)
            {
                data.completed_curriculum_tasks.push(task.id.to_string());
            }
        }
        if !data.completed_quizzes.contains(module) {
            data.completed_quizzes.push(*module);
        }
    }
}

#[test]
fn curriculum_has_10_modules_30_tasks_and_quiz() {
    assert_eq!(MODULES.len(), 10);
    assert_eq!(TASKS.len(), 30);
    assert_eq!(QUIZ.len(), 30);
    // XP persis NOC-TASK-KURIKULUM.md, urut m01t1..m10t3.
    let xp: Vec<u32> = TASKS.iter().map(|t| t.xp).collect();
    assert_eq!(
        xp,
        vec![
            25, 35, 50, 40, 60, 80, 70, 100, 120, 70, 110, 150, 70, 80, 120, 80, 100, 120, 80, 110,
            70, 150, 220, 180, 150, 220, 250, 250, 250, 400
        ]
    );
    for module in 1..=10u8 {
        let tasks = module_tasks(module);
        assert_eq!(tasks.len(), 3, "modul {module} harus 3 task");
        assert_eq!(tasks[0].kind, TaskKind::Guided);
        assert_eq!(tasks[1].kind, TaskKind::ShiftIncident);
        assert_eq!(tasks[2].kind, TaskKind::ExamSandbox);
        assert_eq!(quiz_questions(module).len(), 3, "kuis modul {module}");
        for (i, t) in tasks.iter().enumerate() {
            assert_eq!(t.id, format!("m{module:02}t{}", i + 1));
            assert_eq!(t.title_key, format!("edu.task.{}.title", t.id));
            assert!(!t.assets.is_empty(), "{} harus menyebut aset", t.id);
            assert!(!t.zone.is_empty());
            for code in t.validations {
                assert!(
                    ValidationCode::ALL.iter().any(|c| c.code() == *code),
                    "kode validasi {code} di {} harus kode asli",
                    t.id
                );
            }
        }
    }
    // Kunci jabatan modul: 1-2 junior, 3-7 engineer, 8-10 senior.
    assert!(module_career_unlocked("junior_noc", 2));
    assert!(!module_career_unlocked("junior_noc", 3));
    assert!(module_career_unlocked("engineer_noc", 7));
    assert!(!module_career_unlocked("engineer_noc", 8));
    assert!(module_career_unlocked("senior_noc", 10));
    assert!(module_career_unlocked("kepala_noc", 10));
    // Teori boleh dibaca lebih awal walau task-nya terkunci.
    assert!(module_unlocked("junior_noc", 10));
    assert_eq!(task("m10t3").unwrap().xp, 400);
    assert!(task("tidak_ada").is_none());
}

#[test]
fn complete_one_full_module_with_quiz() {
    let mut data = save("junior_noc", 0);
    // Task modul terkunci jabatan ditolak tanpa XP.
    assert_eq!(
        complete_task(&mut data, "m03t1"),
        Err(CompleteError::Locked)
    );
    assert_eq!(
        complete_task(&mut data, "m99t9"),
        Err(CompleteError::UnknownTask)
    );
    assert_eq!(data.xp, 0);

    let mut total = 0;
    for id in ["m01t1", "m01t2", "m01t3"] {
        let done = complete_task(&mut data, id).unwrap();
        assert!(done.first_time);
        assert!(!done.module_completed, "kuis belum lulus");
        total += done.xp;
    }
    assert_eq!(total, 25 + 35 + 50);
    assert_eq!(data.xp, total);
    assert_eq!(module_progress(&data, 1), (3, 3));
    assert!(!module_completed(&data, 1));

    // Kuis gagal (<2 benar) tidak mencatat; lulus >=2 benar mencatat.
    assert!(!pass_quiz(&mut data, 1, &[1, 2, 0]));
    assert!(data.completed_quizzes.is_empty());
    let answers: Vec<usize> = quiz_questions(1).iter().map(|q| q.correct).collect();
    assert!(pass_quiz(&mut data, 1, &answers));
    assert!(module_completed(&data, 1));

    // Pengulangan task: latihan tanpa XP (anti farming), tanpa hukuman.
    let xp_before = data.xp;
    let repeat = complete_task(&mut data, "m01t1").unwrap();
    assert!(!repeat.first_time);
    assert_eq!(repeat.xp, 0);
    assert_eq!(data.xp, xp_before);
    assert!(repeat.module_completed);
}

#[test]
fn sandbox_without_punishment_and_daily_xp_capped() {
    let mut data = save("junior_noc", 100);
    data.reputation = 70;
    data.money = 500_000;
    let mut sandbox = SandboxSession::new();

    // Topologi awal sehat dan pelanggan online.
    let report = sandbox.run_checks();
    assert!(report.is_clean(), "awal harus bersih: {report:?}");

    // Rusak DNS: ping IP tetap bisa, DNS dan online gagal, ada kode asli.
    sandbox.break_dns();
    let report = sandbox.run_checks();
    assert!(report.ping_ok);
    assert!(!report.dns_ok);
    assert!(!report.customer_online);
    assert!(report.issue_codes.iter().any(|c| c == "DNS_REACHABLE"));
    assert_eq!(
        sandbox.claim_daily_xp(&mut data),
        0,
        "belum bersih, tanpa XP"
    );

    // Config bebas: DNS publik yang terjangkau diterima simulasi,
    // bukan hanya DNS lokal template.
    sandbox.fix_dns(PUBLIC_DNS);
    assert!(sandbox.run_checks().is_clean());
    sandbox.fix_dns(LOCAL_DNS);
    assert!(sandbox.run_checks().is_clean());
    // DNS bebas yang tidak ada servernya tetap ditolak simulasi.
    sandbox.fix_dns(Ipv4Addr::new(8, 8, 8, 8));
    assert!(!sandbox.run_checks().dns_ok);
    sandbox.fix_dns(PUBLIC_DNS);
    assert!(sandbox.run_checks().is_clean());

    // VLAN salah dan link putus membuat pelanggan offline, lalu pulih.
    sandbox.set_customer_vlan(999);
    assert!(!sandbox.run_checks().customer_online);
    sandbox.set_customer_vlan(100);
    assert!(sandbox.run_checks().is_clean());
    assert!(sandbox.toggle_first_link());
    assert!(!sandbox.run_checks().customer_online);
    assert!(sandbox.toggle_link("link-olt-client"));
    assert!(sandbox.run_checks().is_clean());
    assert!(!sandbox.toggle_link("link-tidak-ada"));

    // XP edukasi dibatasi 15/hari; reputasi/uang/jabatan tidak berubah.
    assert_eq!(sandbox.claim_daily_xp(&mut data), SANDBOX_XP_PER_DAY);
    assert_eq!(sandbox.claim_daily_xp(&mut data), 0, "jatah hari ini habis");
    assert_eq!(data.xp, 100 + SANDBOX_XP_PER_DAY);
    assert_eq!(data.reputation, 70);
    assert_eq!(data.money, 500_000);
    assert_eq!(data.rank, "junior_noc");

    // Hari berikutnya jatah XP sandbox kembali.
    data.day += 1;
    assert_eq!(sandbox.claim_daily_xp(&mut data), SANDBOX_XP_PER_DAY);

    // Reset mengembalikan topologi sehat.
    sandbox.break_dns();
    sandbox.reset();
    assert_eq!(sandbox.edits, 0);
    assert!(sandbox.run_checks().is_clean());
}

#[test]
fn exam_pass_promotes_and_fail_punishes_with_cooldown() {
    // Syarat: XP kurang dan jabatan tertinggi ditolak.
    assert_eq!(
        exam_eligible(&save("junior_noc", 4_999)),
        Err(ExamError::NotEnoughXp)
    );
    assert_eq!(
        exam_eligible(&save("kepala_noc", 99_999)),
        Err(ExamError::TopRank)
    );
    assert_eq!(next_rank("senior_noc"), Some("kepala_noc"));
    assert_eq!(next_rank("kepala_noc"), None);

    // XP cukup tetapi kurikulum belum tuntas: ujian tetap terkunci.
    assert_eq!(
        exam_eligible(&save("junior_noc", 5_000)),
        Err(ExamError::CurriculumIncomplete)
    );

    // Lulus: 6 tantangan pool Engineer, tanpa panduan, nilai 100.
    let mut data = save("junior_noc", 5_000);
    complete_required_modules(&mut data);
    let mut session = start_exam(&data, 42).unwrap();
    assert!(!session.guidance, "ujian tanpa panduan");
    assert_eq!(session.challenges.len(), 6);
    assert_eq!(session.to_rank, "engineer_noc");
    for challenge in &session.challenges {
        let def = definition(&challenge.definition_id).unwrap();
        assert_eq!(def.min_rank, "engineer_noc");
        assert_eq!(challenge.choices[challenge.correct], challenge.action);
    }
    // Deterministik: seed sama, tantangan dan pilihan sama persis.
    assert_eq!(start_exam(&data, 42).unwrap(), session);
    while let Some(challenge) = session.current().cloned() {
        assert!(session.answer(challenge.correct));
    }
    assert!(session.is_done());
    assert_eq!(session.score(), 100);
    let outcome = finish_exam(&mut data, &session);
    assert!(outcome.passed);
    assert_eq!(outcome.new_rank, "engineer_noc");
    assert_eq!(data.rank, "engineer_noc");
    assert_eq!(data.exam_attempts, 1);
    assert_eq!(data.exam_cooldown_until_xp, 0);

    // 4 dari 6 benar = 66, tetap lulus (>= 65).
    let mut data = save("engineer_noc", 16_000);
    complete_required_modules(&mut data);
    let mut session = start_exam(&data, 7).unwrap();
    for i in 0..6 {
        let correct = session.current().unwrap().correct;
        session.answer(if i < 2 { (correct + 1) % 3 } else { correct });
    }
    assert_eq!(session.score(), 66);
    assert!(finish_exam(&mut data, &session).passed);
    assert_eq!(data.rank, "senior_noc");

    // Gagal: reputasi -2, jabatan tetap, cooldown +600 XP.
    let mut data = save("junior_noc", 5_000);
    complete_required_modules(&mut data);
    data.reputation = 70;
    let mut session = start_exam(&data, 99).unwrap();
    while let Some(challenge) = session.current().cloned() {
        assert!(!session.answer((challenge.correct + 1) % 3));
    }
    assert_eq!(session.score(), 0);
    let outcome = finish_exam(&mut data, &session);
    assert!(!outcome.passed);
    assert_eq!(data.rank, "junior_noc");
    assert_eq!(data.reputation, 68);
    assert_eq!(data.exam_cooldown_until_xp, 5_600);
    assert_eq!(exam_eligible(&data), Err(ExamError::Cooldown));
    data.xp = 5_600;
    assert_eq!(exam_eligible(&data), Ok(()));

    // Gagal ujian tidak pernah langsung memecat: lantai reputasi 1.
    let mut data = save("senior_noc", 38_000);
    complete_required_modules(&mut data);
    data.reputation = 1;
    let mut session = start_exam(&data, 5).unwrap();
    assert_eq!(session.to_rank, "kepala_noc");
    while let Some(challenge) = session.current().cloned() {
        session.answer((challenge.correct + 1) % 3);
    }
    assert!(!finish_exam(&mut data, &session).passed);
    assert_eq!(data.reputation, 1);
}

#[test]
fn senior_and_kepala_pools_open_by_rank() {
    assert_eq!(definitions().len(), 145, "80 pool NOC + 65 pool kantor");
    let senior_ids = [
        "backbone_failover",
        "routing_loop_major",
        "ddos_attack",
        "power_outage_ups",
        "storm_links",
        "olt_capacity_full",
        "new_route_corporate",
    ];
    let kepala_ids = [
        "major_multi_tower",
        "config_audit_all",
        "upgrade_budget",
        "shift_schedule_plan",
        "company_negotiation",
    ];
    for id in senior_ids {
        let def = definition(id).unwrap_or_else(|| panic!("{id} harus ada"));
        assert_eq!(def.min_rank, "senior_noc");
        assert!((150..=300).contains(&def.base_xp), "{id} XP senior 150-300");
    }
    for id in kepala_ids {
        let def = definition(id).unwrap_or_else(|| panic!("{id} harus ada"));
        assert_eq!(def.min_rank, "kepala_noc");
    }
    assert_eq!(definition("major_multi_tower").unwrap().base_xp, 400);
    // Semua kode validasi pool baru adalah kode asli.
    for def in definitions() {
        for code in &def.validations {
            assert!(
                ValidationCode::ALL.iter().any(|c| c.code() == code),
                "kode {code} di {} harus asli",
                def.id
            );
        }
    }
    // Pool terbuka sesuai jabatan, tidak bocor ke jabatan bawah.
    let engineer = pool_for_rank("engineer_noc");
    assert!(
        engineer
            .iter()
            .all(|d| d.min_rank != "senior_noc" && d.min_rank != "kepala_noc")
    );
    let senior = pool_for_rank("senior_noc");
    assert!(
        senior_ids
            .iter()
            .all(|id| senior.iter().any(|d| &d.id == id))
    );
    assert!(senior.iter().all(|d| d.min_rank != "kepala_noc"));
    let kepala = pool_for_rank("kepala_noc");
    assert_eq!(
        kepala.len(),
        definitions().iter().filter(|d| d.path == "noc").count(),
        "pool Kepala NOC = seluruh pool NOC, tanpa kantor"
    );
    assert!(
        kepala_ids
            .iter()
            .all(|id| kepala.iter().any(|d| &d.id == id))
    );
}

#[test]
fn four_minigames_right_and_wrong_order() {
    // Fiber: redaman awal di atas anggaran PON, turun sehat setelah
    // bersih + colok; splitter loss nominal datasheet.
    assert_eq!(splitter_loss_db(4), Some(7.2));
    assert_eq!(splitter_loss_db(8), Some(10.5));
    assert_eq!(splitter_loss_db(16), Some(13.8));
    assert_eq!(splitter_loss_db(2), None);
    let mut fiber = FiberGame::new();
    assert!(fiber.attenuation_db > PON_BUDGET_DB);
    assert!(!fiber.do_step(2), "colok sebelum bersih = salah urutan");
    assert_eq!(fiber.mistakes, 1);
    assert!(
        fiber.attenuation_db > PON_BUDGET_DB,
        "salah urutan redaman tetap tinggi"
    );
    for step in 0..FIBER_STEPS.len() {
        assert!(fiber.do_step(step));
    }
    assert!(fiber.done);
    assert!(fiber.attenuation_db <= PON_BUDGET_DB);
    fiber.reset();
    assert_eq!(fiber.step, 0);
    assert!(!fiber.done);

    // SFP: 6 langkah urut; salah urutan bisa diulang.
    assert_eq!(SFP_STEPS.len(), 6);
    let mut sfp = SfpGame::new();
    assert!(!sfp.do_step(3));
    assert_eq!(sfp.mistakes, 1);
    for step in 0..SFP_STEPS.len() {
        assert!(sfp.do_step(step));
    }
    assert!(sfp.done);

    // Kabel: urutan warna standar T568B persis.
    assert_eq!(
        T568B,
        [
            "white_orange",
            "orange",
            "white_green",
            "blue",
            "white_blue",
            "green",
            "white_brown",
            "brown"
        ]
    );
    let mut cable = CableGame::new();
    assert!(!cable.place(1), "orange dulu = salah, pin 1 putih-oranye");
    assert_eq!(cable.mistakes, 1);
    assert!(
        cable.placed.is_empty(),
        "warna salah tidak terkunci/terpasang"
    );
    for color in 0..T568B.len() {
        assert!(cable.place(color));
    }
    assert!(cable.done);
    cable.reset();
    assert!(cable.placed.is_empty() && !cable.done);

    // PSU: core -> distribusi -> akses -> AP/ONT remote.
    assert_eq!(PSU_STEPS.len(), 4);
    let mut psu = PsuGame::new();
    assert!(!psu.do_step(3), "akses/AP sebelum core = salah urutan");
    for step in 0..PSU_STEPS.len() {
        assert!(psu.do_step(step));
    }
    assert!(psu.done);

    // Pencatatan mini-game selesai unik di save.
    let mut data = save("junior_noc", 0);
    assert!(record_minigame(&mut data, "fiber"));
    assert!(!record_minigame(&mut data, "fiber"));
    assert!(record_minigame(&mut data, "cable"));
    assert_eq!(data.minigames_done, vec!["fiber", "cable"]);
}

#[test]
fn glossary_at_least_24_terms_and_searchable() {
    assert!(TERMS.len() >= 24, "glosarium {} istilah", TERMS.len());
    for id in [
        "subnet",
        "gateway",
        "vlan",
        "trunk",
        "pon",
        "redaman",
        "sla",
        "failover",
        "qos",
        "dns",
        "dhcp",
        "nat",
        "routing",
        "olt",
        "ont",
        "splitter",
        "sfp",
        "poe",
        "latency",
        "packet_loss",
        "ddos",
        "backup",
        "escalation",
        "attenuation",
    ] {
        let found = search_ids(id);
        assert!(found.iter().any(|t| t.id == id), "istilah {id} harus ada");
    }
    for term in TERMS {
        assert_eq!(term.term_key, format!("edu.glossary.{}.term", term.id));
        assert_eq!(term.def_key, format!("edu.glossary.{}.def", term.id));
    }
    assert_eq!(search_ids("").len(), TERMS.len());
    assert!(
        search_ids("packet loss")
            .iter()
            .any(|t| t.id == "packet_loss")
    );
    // Pencarian teks locale lewat pemetaan kunci -> teks.
    let texts = |key: &str| match key {
        "edu.glossary.redaman.term" => "Redaman".to_string(),
        "edu.glossary.redaman.def" => "Penurunan daya optik fiber".to_string(),
        _ => key.to_string(),
    };
    assert!(search("optik", &texts).iter().any(|t| t.id == "redaman"));
    assert!(search("vlan", &texts).iter().any(|t| t.id == "vlan"));
}

#[test]
fn save_v3_migrates_to_v4_with_education_defaults() {
    assert_eq!(SAVE_VERSION, 7);
    let mut value = serde_json::to_value(SaveData::default()).unwrap();
    value["save_version"] = serde_json::json!(3);
    let obj = value.as_object_mut().unwrap();
    for field in [
        "completed_curriculum_tasks",
        "completed_quizzes",
        "sandbox_xp_day",
        "sandbox_xp_today",
        "exam_cooldown_until_xp",
        "exam_attempts",
        "minigames_done",
    ] {
        obj.remove(field);
    }
    let migrated = migrate_value(value).expect("save v3 harus termigrasi ke v4");
    assert_eq!(migrated.save_version, SAVE_VERSION);
    assert!(migrated.completed_curriculum_tasks.is_empty());
    assert!(migrated.completed_quizzes.is_empty());
    assert_eq!(migrated.sandbox_xp_day, 0);
    assert_eq!(migrated.sandbox_xp_today, 0);
    assert_eq!(migrated.exam_cooldown_until_xp, 0);
    assert_eq!(migrated.exam_attempts, 0);
    assert!(migrated.minigames_done.is_empty());
}
