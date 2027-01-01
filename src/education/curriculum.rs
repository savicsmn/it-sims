//! Kurikulum edukasi NOC: 10 modul, 30 task, kuis 3 soal per modul.
//!
//! Data task (XP, aset, zona, kode validasi) mengikuti
//! `docs/NOC-TASK-KURIKULUM.md` persis; judul/teori/kuis ditampilkan lewat i18n.
//! Teori modul berikutnya boleh dibaca lebih awal, tetapi task karier
//! terkunci jabatan: Junior modul 1-2, Engineer 3-7, Senior 8-10,
//! Kepala semua. Config bebas dinilai logika simulasi, bukan template.

use crate::incidents::definitions::{TaskAction, rank_level};
use crate::save::model::SaveData;

/// Satu modul kurikulum (teori satu layar + 3 task + kuis).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleDef {
    pub id: u8,
    pub min_rank: &'static str,
    pub title_key: &'static str,
    pub theory_key: &'static str,
}

/// Jenis task dalam satu modul, urut sesuai dokumen kurikulum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskKind {
    /// Latihan terbimbing.
    Guided,
    /// Insiden shift.
    ShiftIncident,
    /// Ujian/sandbox variasi.
    ExamSandbox,
}

/// Satu task kurikulum. `validations` berisi kode asli
/// `network::validate::ValidationCode::code()` yang dinilai task ini
/// (kosong bila dokumen tidak menyebut kode validasi untuk task itu).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurriculumTask {
    pub id: &'static str,
    pub module: u8,
    pub kind: TaskKind,
    pub min_rank: &'static str,
    pub xp: u32,
    pub action: TaskAction,
    pub validations: &'static [&'static str],
    pub assets: &'static [&'static str],
    pub zone: &'static str,
    pub title_key: &'static str,
}

/// Sepuluh modul kurikulum NOC (PRD Bagian 12).
pub const MODULES: [ModuleDef; 10] = [
    ModuleDef {
        id: 1,
        min_rank: "junior_noc",
        title_key: "edu.module.1.title",
        theory_key: "edu.module.1.theory",
    },
    ModuleDef {
        id: 2,
        min_rank: "junior_noc",
        title_key: "edu.module.2.title",
        theory_key: "edu.module.2.theory",
    },
    ModuleDef {
        id: 3,
        min_rank: "engineer_noc",
        title_key: "edu.module.3.title",
        theory_key: "edu.module.3.theory",
    },
    ModuleDef {
        id: 4,
        min_rank: "engineer_noc",
        title_key: "edu.module.4.title",
        theory_key: "edu.module.4.theory",
    },
    ModuleDef {
        id: 5,
        min_rank: "engineer_noc",
        title_key: "edu.module.5.title",
        theory_key: "edu.module.5.theory",
    },
    ModuleDef {
        id: 6,
        min_rank: "engineer_noc",
        title_key: "edu.module.6.title",
        theory_key: "edu.module.6.theory",
    },
    ModuleDef {
        id: 7,
        min_rank: "engineer_noc",
        title_key: "edu.module.7.title",
        theory_key: "edu.module.7.theory",
    },
    ModuleDef {
        id: 8,
        min_rank: "senior_noc",
        title_key: "edu.module.8.title",
        theory_key: "edu.module.8.theory",
    },
    ModuleDef {
        id: 9,
        min_rank: "senior_noc",
        title_key: "edu.module.9.title",
        theory_key: "edu.module.9.theory",
    },
    ModuleDef {
        id: 10,
        min_rank: "senior_noc",
        title_key: "edu.module.10.title",
        theory_key: "edu.module.10.theory",
    },
];

/// Tiga puluh task kurikulum, XP persis `docs/NOC-TASK-KURIKULUM.md`.
pub const TASKS: [CurriculumTask; 30] = [
    CurriculumTask {
        id: "m01t1",
        module: 1,
        kind: TaskKind::Guided,
        min_rank: "junior_noc",
        xp: 25,
        action: TaskAction::Interact,
        validations: &[],
        assets: &[
            "ont-zetia-f663",
            "switch-rumahan",
            "patch-panel",
            "kabel-patch-terpisah",
            "cable-tester",
            "laptop-config",
            "layar-dashboard",
            "rack-42u",
        ],
        zone: "A/B",
        title_key: "edu.task.m01t1.title",
    },
    CurriculumTask {
        id: "m01t2",
        module: 1,
        kind: TaskKind::ShiftIncident,
        min_rank: "junior_noc",
        xp: 35,
        action: TaskAction::Interact,
        validations: &["IP_FORMAT", "GATEWAY_IN_SUBNET"],
        assets: &[
            "router-budget",
            "switch-budget",
            "cable-tester",
            "tang-crimping",
            "kabel-set",
            "laptop-config",
        ],
        zone: "E/B",
        title_key: "edu.task.m01t2.title",
    },
    CurriculumTask {
        id: "m01t3",
        module: 1,
        kind: TaskKind::ExamSandbox,
        min_rank: "junior_noc",
        xp: 50,
        action: TaskAction::Terminal,
        validations: &["DNS_REACHABLE", "GATEWAY_IN_SUBNET", "GATEWAY_REACHABLE"],
        assets: &[
            "router-kantor",
            "switch-kantor",
            "server-rackmount",
            "laptop-config",
            "cable-tester",
            "rack-42u",
        ],
        zone: "A/B/C",
        title_key: "edu.task.m01t3.title",
    },
    CurriculumTask {
        id: "m02t1",
        module: 2,
        kind: TaskKind::Guided,
        min_rank: "junior_noc",
        xp: 40,
        action: TaskAction::Config,
        validations: &[
            "IP_FORMAT",
            "IP_CONFLICT",
            "GATEWAY_IN_SUBNET",
            "GATEWAY_REACHABLE",
            "DHCP_POOL",
            "DNS_REACHABLE",
        ],
        assets: &[
            "ont-zetia-f663",
            "switch-rumahan",
            "laptop-config",
            "layar-dashboard",
            "kabel-patch-terpisah",
        ],
        zone: "A/B",
        title_key: "edu.task.m02t1.title",
    },
    CurriculumTask {
        id: "m02t2",
        module: 2,
        kind: TaskKind::ShiftIncident,
        min_rank: "junior_noc",
        xp: 60,
        action: TaskAction::Config,
        validations: &[
            "IP_CONFLICT",
            "GATEWAY_IN_SUBNET",
            "GATEWAY_REACHABLE",
            "SUBNET_OVERLAP",
        ],
        assets: &[
            "router-smb",
            "switch-smb",
            "server-rackmount",
            "laptop-config",
            "rack-42u",
        ],
        zone: "A/B/C",
        title_key: "edu.task.m02t2.title",
    },
    CurriculumTask {
        id: "m02t3",
        module: 2,
        kind: TaskKind::ExamSandbox,
        min_rank: "junior_noc",
        xp: 80,
        action: TaskAction::Config,
        validations: &[
            "SUBNET_OVERLAP",
            "IP_CONFLICT",
            "DHCP_POOL",
            "GATEWAY_IN_SUBNET",
            "DEVICE_CAPACITY",
        ],
        assets: &[
            "router-kantor",
            "switch-kantor",
            "ap-kantor",
            "server-rackmount",
            "laptop-config",
            "kabel-set",
        ],
        zone: "B/C/F",
        title_key: "edu.task.m02t3.title",
    },
    CurriculumTask {
        id: "m03t1",
        module: 3,
        kind: TaskKind::Guided,
        min_rank: "engineer_noc",
        xp: 70,
        action: TaskAction::Config,
        validations: &["VLAN_MATCH", "DHCP_POOL", "GATEWAY_REACHABLE"],
        assets: &[
            "router-kantor",
            "switch-kantor",
            "switch-rumahan",
            "laptop-config",
            "patch-panel",
            "kabel-set",
        ],
        zone: "B",
        title_key: "edu.task.m03t1.title",
    },
    CurriculumTask {
        id: "m03t2",
        module: 3,
        kind: TaskKind::ShiftIncident,
        min_rank: "engineer_noc",
        xp: 100,
        action: TaskAction::Config,
        validations: &["VLAN_MATCH", "SUBNET_OVERLAP", "IP_CONFLICT"],
        assets: &[
            "router-enterprise",
            "switch-enterprise",
            "switch-smb",
            "server-rackmount",
            "modul-sfp",
            "laptop-config",
            "rack-42u",
        ],
        zone: "C/B",
        title_key: "edu.task.m03t2.title",
    },
    CurriculumTask {
        id: "m03t3",
        module: 3,
        kind: TaskKind::ExamSandbox,
        min_rank: "engineer_noc",
        xp: 120,
        action: TaskAction::Interact,
        validations: &["VLAN_MATCH"],
        assets: &[
            "switch-carrier",
            "switch-enterprise",
            "patch-panel",
            "kabel-set",
            "cable-tester",
            "laptop-config",
            "rack-42u",
        ],
        zone: "B/C",
        title_key: "edu.task.m03t3.title",
    },
    CurriculumTask {
        id: "m04t1",
        module: 4,
        kind: TaskKind::Guided,
        min_rank: "engineer_noc",
        xp: 70,
        action: TaskAction::Config,
        validations: &[
            "ROUTE_NEXT_HOP",
            "NAT_REQUIRED",
            "DNS_REACHABLE",
            "GATEWAY_REACHABLE",
        ],
        assets: &[
            "router-kantor",
            "switch-kantor",
            "server-rackmount",
            "laptop-config",
            "kabel-set",
        ],
        zone: "B/C",
        title_key: "edu.task.m04t1.title",
    },
    CurriculumTask {
        id: "m04t2",
        module: 4,
        kind: TaskKind::ShiftIncident,
        min_rank: "engineer_noc",
        xp: 110,
        action: TaskAction::Config,
        validations: &["ROUTE_NEXT_HOP", "ROUTING_LOOP", "SUBNET_OVERLAP"],
        assets: &[
            "router-enterprise",
            "router-carrier",
            "switch-enterprise",
            "switch-carrier",
            "modul-sfp",
            "server-rackmount",
            "laptop-config",
        ],
        zone: "C",
        title_key: "edu.task.m04t2.title",
    },
    CurriculumTask {
        id: "m04t3",
        module: 4,
        kind: TaskKind::ExamSandbox,
        min_rank: "engineer_noc",
        xp: 150,
        action: TaskAction::Config,
        validations: &["ROUTING_LOOP", "ROUTE_NEXT_HOP"],
        assets: &[
            "router-carrier",
            "router-enterprise",
            "switch-carrier",
            "switch-enterprise",
            "modul-sfp",
            "laptop-config",
            "server-rackmount",
        ],
        zone: "C/A",
        title_key: "edu.task.m04t3.title",
    },
    CurriculumTask {
        id: "m05t1",
        module: 5,
        kind: TaskKind::Guided,
        min_rank: "engineer_noc",
        xp: 70,
        action: TaskAction::Interact,
        validations: &["AP_CHANNEL", "VLAN_MATCH"],
        assets: &[
            "switch-smb",
            "ap-smb",
            "cable-tester",
            "multimeter",
            "kabel-set",
            "laptop-config",
        ],
        zone: "B/F/E",
        title_key: "edu.task.m05t1.title",
    },
    CurriculumTask {
        id: "m05t2",
        module: 5,
        kind: TaskKind::ShiftIncident,
        min_rank: "engineer_noc",
        xp: 80,
        action: TaskAction::Config,
        validations: &["AP_CHANNEL"],
        assets: &[
            "ap-rumahan",
            "ap-kantor",
            "ap-smb",
            "switch-smb",
            "laptop-config",
            "kabel-set",
        ],
        zone: "F/A",
        title_key: "edu.task.m05t2.title",
    },
    CurriculumTask {
        id: "m05t3",
        module: 5,
        kind: TaskKind::ExamSandbox,
        min_rank: "engineer_noc",
        xp: 120,
        action: TaskAction::Config,
        validations: &["AP_CHANNEL", "VLAN_MATCH"],
        assets: &[
            "ap-enterprise",
            "ap-enterprise-aroeba",
            "ap-outdoor",
            "switch-enterprise",
            "laptop-config",
            "kabel-set",
        ],
        zone: "F",
        title_key: "edu.task.m05t3.title",
    },
    CurriculumTask {
        id: "m06t1",
        module: 6,
        kind: TaskKind::Guided,
        min_rank: "engineer_noc",
        xp: 80,
        action: TaskAction::Interact,
        validations: &["FIBER_ATTENUATION"],
        assets: &[
            "olt-fokushis",
            "optical-power-meter",
            "vfl-laser",
            "kabel-set",
            "laptop-config",
            "rack-42u",
        ],
        zone: "D/E",
        title_key: "edu.task.m06t1.title",
    },
    CurriculumTask {
        id: "m06t2",
        module: 6,
        kind: TaskKind::ShiftIncident,
        min_rank: "engineer_noc",
        xp: 100,
        action: TaskAction::Interact,
        validations: &["VLAN_MATCH"],
        assets: &[
            "olt-esgeku",
            "switch-kantor",
            "modul-sfp",
            "optical-power-meter",
            "obeng-set",
            "laptop-config",
            "rack-42u",
        ],
        zone: "D/C/B",
        title_key: "edu.task.m06t2.title",
    },
    CurriculumTask {
        id: "m06t3",
        module: 6,
        kind: TaskKind::ExamSandbox,
        min_rank: "engineer_noc",
        xp: 120,
        action: TaskAction::Interact,
        validations: &[
            "FIBER_ATTENUATION",
            "DEVICE_CAPACITY",
            "VLAN_MATCH",
            "DHCP_POOL",
            "DNS_REACHABLE",
            "QOS_LIMIT",
        ],
        assets: &[
            "olt-kantor",
            "splicer-fiber",
            "optical-power-meter",
            "vfl-laser",
            "kabel-set",
            "laptop-config",
            "rack-42u",
        ],
        zone: "E/D",
        title_key: "edu.task.m06t3.title",
    },
    CurriculumTask {
        id: "m07t1",
        module: 7,
        kind: TaskKind::Guided,
        min_rank: "engineer_noc",
        xp: 80,
        action: TaskAction::Dashboard,
        validations: &[],
        assets: &[
            "laptop-config",
            "server-rackmount",
            "ups-rackmount",
            "switch-enterprise",
            "olt-kantor",
            "rack-42u",
        ],
        zone: "A/C/D",
        title_key: "edu.task.m07t1.title",
    },
    CurriculumTask {
        id: "m07t2",
        module: 7,
        kind: TaskKind::ShiftIncident,
        min_rank: "engineer_noc",
        xp: 110,
        action: TaskAction::Terminal,
        validations: &["ROUTE_NEXT_HOP", "ROUTING_LOOP", "QOS_LIMIT"],
        assets: &[
            "router-carrier",
            "switch-enterprise",
            "server-rackmount",
            "modul-sfp",
            "laptop-config",
            "rack-42u",
        ],
        zone: "A/C",
        title_key: "edu.task.m07t2.title",
    },
    CurriculumTask {
        id: "m07t3",
        module: 7,
        kind: TaskKind::ExamSandbox,
        min_rank: "engineer_noc",
        xp: 70,
        action: TaskAction::Terminal,
        validations: &[],
        assets: &[
            "laptop-config",
            "server-rackmount",
            "patch-panel",
            "router-enterprise",
            "switch-enterprise",
            "olt-enterprise",
            "rack-42u",
        ],
        zone: "A/B/C/D",
        title_key: "edu.task.m07t3.title",
    },
    CurriculumTask {
        id: "m08t1",
        module: 8,
        kind: TaskKind::Guided,
        min_rank: "senior_noc",
        xp: 150,
        action: TaskAction::Config,
        validations: &[],
        assets: &[
            "router-enterprise",
            "switch-enterprise",
            "server-rackmount",
            "laptop-config",
            "rack-42u",
        ],
        zone: "A/C",
        title_key: "edu.task.m08t1.title",
    },
    CurriculumTask {
        id: "m08t2",
        module: 8,
        kind: TaskKind::ShiftIncident,
        min_rank: "senior_noc",
        xp: 220,
        action: TaskAction::Config,
        validations: &["QOS_LIMIT"],
        assets: &[
            "router-carrier",
            "switch-carrier",
            "server-rackmount",
            "modul-sfp",
            "laptop-config",
            "rack-42u",
        ],
        zone: "A/C",
        title_key: "edu.task.m08t2.title",
    },
    CurriculumTask {
        id: "m08t3",
        module: 8,
        kind: TaskKind::ExamSandbox,
        min_rank: "senior_noc",
        xp: 180,
        action: TaskAction::Terminal,
        validations: &["VLAN_MATCH", "NAT_REQUIRED", "DNS_REACHABLE"],
        assets: &[
            "switch-enterprise",
            "switch-smb",
            "router-enterprise",
            "cable-tester",
            "laptop-config",
            "patch-panel",
            "kabel-set",
        ],
        zone: "B/C",
        title_key: "edu.task.m08t3.title",
    },
    CurriculumTask {
        id: "m09t1",
        module: 9,
        kind: TaskKind::Guided,
        min_rank: "senior_noc",
        xp: 150,
        action: TaskAction::Config,
        validations: &["QOS_LIMIT"],
        assets: &[
            "router-smb",
            "switch-kantor",
            "ap-kantor",
            "server-rackmount",
            "laptop-config",
        ],
        zone: "A/B/C/F",
        title_key: "edu.task.m09t1.title",
    },
    CurriculumTask {
        id: "m09t2",
        module: 9,
        kind: TaskKind::ShiftIncident,
        min_rank: "senior_noc",
        xp: 220,
        action: TaskAction::Config,
        validations: &[
            "DEVICE_CAPACITY",
            "QOS_LIMIT",
            "FIBER_ATTENUATION",
            "VLAN_MATCH",
        ],
        assets: &[
            "olt-carrier",
            "olt-carrier-serat",
            "server-rackmount",
            "modul-sfp",
            "laptop-config",
            "rack-42u",
        ],
        zone: "D/A",
        title_key: "edu.task.m09t2.title",
    },
    CurriculumTask {
        id: "m09t3",
        module: 9,
        kind: TaskKind::ExamSandbox,
        min_rank: "senior_noc",
        xp: 250,
        action: TaskAction::Dashboard,
        validations: &["DEVICE_CAPACITY"],
        assets: &[
            "router-kantor",
            "router-enterprise",
            "router-carrier",
            "switch-smb",
            "switch-enterprise",
            "switch-carrier",
            "olt-sidata",
            "olt-fokushis",
            "olt-enterprise",
            "olt-nokiya",
            "olt-bedekom",
            "ont-zetia-f663",
        ],
        zone: "A/B/C/D",
        title_key: "edu.task.m09t3.title",
    },
    CurriculumTask {
        id: "m10t1",
        module: 10,
        kind: TaskKind::Guided,
        min_rank: "senior_noc",
        xp: 250,
        action: TaskAction::Config,
        validations: &["ROUTE_NEXT_HOP", "ROUTING_LOOP", "QOS_LIMIT"],
        assets: &[
            "router-carrier",
            "router-enterprise",
            "switch-carrier",
            "switch-enterprise",
            "modul-sfp",
            "server-rackmount",
            "laptop-config",
            "rack-42u",
        ],
        zone: "C/A",
        title_key: "edu.task.m10t1.title",
    },
    CurriculumTask {
        id: "m10t2",
        module: 10,
        kind: TaskKind::ShiftIncident,
        min_rank: "senior_noc",
        xp: 250,
        action: TaskAction::Interact,
        validations: &[],
        assets: &[
            "ups-rackmount",
            "rack-42u",
            "server-rackmount",
            "router-carrier",
            "switch-carrier",
            "olt-carrier-serat",
            "multimeter",
            "obeng-set",
            "laptop-config",
        ],
        zone: "C/D/A",
        title_key: "edu.task.m10t2.title",
    },
    CurriculumTask {
        id: "m10t3",
        module: 10,
        kind: TaskKind::ExamSandbox,
        min_rank: "senior_noc",
        xp: 400,
        action: TaskAction::Terminal,
        validations: &[
            "FIBER_ATTENUATION",
            "AP_CHANNEL",
            "VLAN_MATCH",
            "ROUTE_NEXT_HOP",
            "ROUTING_LOOP",
            "QOS_LIMIT",
            "DEVICE_CAPACITY",
        ],
        assets: &[
            "router-carrier",
            "switch-carrier",
            "olt-nokiya",
            "olt-bedekom",
            "ap-outdoor",
            "server-rackmount",
            "ups-rackmount",
            "modul-sfp",
            "optical-power-meter",
            "vfl-laser",
            "cable-tester",
            "multimeter",
        ],
        zone: "A-F",
        title_key: "edu.task.m10t3.title",
    },
];

/// Satu soal kuis modul; teks soal/opsi lewat kunci i18n.
/// Pola kunci jawaban tetap dan terdokumentasi agar teks i18n bisa
/// ditulis sejajar: soal 1 benar opsi 0, soal 2 opsi 1, soal 3 opsi 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuizQuestion {
    pub module: u8,
    pub question_key: &'static str,
    pub options: [&'static str; 3],
    pub correct: usize,
}

/// Kuis 3 soal per modul, total 30 soal.
pub const QUIZ: [QuizQuestion; 30] = [
    QuizQuestion {
        module: 1,
        question_key: "edu.quiz.m1q1.q",
        options: ["edu.quiz.m1q1.a", "edu.quiz.m1q1.b", "edu.quiz.m1q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 1,
        question_key: "edu.quiz.m1q2.q",
        options: ["edu.quiz.m1q2.a", "edu.quiz.m1q2.b", "edu.quiz.m1q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 1,
        question_key: "edu.quiz.m1q3.q",
        options: ["edu.quiz.m1q3.a", "edu.quiz.m1q3.b", "edu.quiz.m1q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 2,
        question_key: "edu.quiz.m2q1.q",
        options: ["edu.quiz.m2q1.a", "edu.quiz.m2q1.b", "edu.quiz.m2q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 2,
        question_key: "edu.quiz.m2q2.q",
        options: ["edu.quiz.m2q2.a", "edu.quiz.m2q2.b", "edu.quiz.m2q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 2,
        question_key: "edu.quiz.m2q3.q",
        options: ["edu.quiz.m2q3.a", "edu.quiz.m2q3.b", "edu.quiz.m2q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 3,
        question_key: "edu.quiz.m3q1.q",
        options: ["edu.quiz.m3q1.a", "edu.quiz.m3q1.b", "edu.quiz.m3q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 3,
        question_key: "edu.quiz.m3q2.q",
        options: ["edu.quiz.m3q2.a", "edu.quiz.m3q2.b", "edu.quiz.m3q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 3,
        question_key: "edu.quiz.m3q3.q",
        options: ["edu.quiz.m3q3.a", "edu.quiz.m3q3.b", "edu.quiz.m3q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 4,
        question_key: "edu.quiz.m4q1.q",
        options: ["edu.quiz.m4q1.a", "edu.quiz.m4q1.b", "edu.quiz.m4q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 4,
        question_key: "edu.quiz.m4q2.q",
        options: ["edu.quiz.m4q2.a", "edu.quiz.m4q2.b", "edu.quiz.m4q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 4,
        question_key: "edu.quiz.m4q3.q",
        options: ["edu.quiz.m4q3.a", "edu.quiz.m4q3.b", "edu.quiz.m4q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 5,
        question_key: "edu.quiz.m5q1.q",
        options: ["edu.quiz.m5q1.a", "edu.quiz.m5q1.b", "edu.quiz.m5q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 5,
        question_key: "edu.quiz.m5q2.q",
        options: ["edu.quiz.m5q2.a", "edu.quiz.m5q2.b", "edu.quiz.m5q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 5,
        question_key: "edu.quiz.m5q3.q",
        options: ["edu.quiz.m5q3.a", "edu.quiz.m5q3.b", "edu.quiz.m5q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 6,
        question_key: "edu.quiz.m6q1.q",
        options: ["edu.quiz.m6q1.a", "edu.quiz.m6q1.b", "edu.quiz.m6q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 6,
        question_key: "edu.quiz.m6q2.q",
        options: ["edu.quiz.m6q2.a", "edu.quiz.m6q2.b", "edu.quiz.m6q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 6,
        question_key: "edu.quiz.m6q3.q",
        options: ["edu.quiz.m6q3.a", "edu.quiz.m6q3.b", "edu.quiz.m6q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 7,
        question_key: "edu.quiz.m7q1.q",
        options: ["edu.quiz.m7q1.a", "edu.quiz.m7q1.b", "edu.quiz.m7q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 7,
        question_key: "edu.quiz.m7q2.q",
        options: ["edu.quiz.m7q2.a", "edu.quiz.m7q2.b", "edu.quiz.m7q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 7,
        question_key: "edu.quiz.m7q3.q",
        options: ["edu.quiz.m7q3.a", "edu.quiz.m7q3.b", "edu.quiz.m7q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 8,
        question_key: "edu.quiz.m8q1.q",
        options: ["edu.quiz.m8q1.a", "edu.quiz.m8q1.b", "edu.quiz.m8q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 8,
        question_key: "edu.quiz.m8q2.q",
        options: ["edu.quiz.m8q2.a", "edu.quiz.m8q2.b", "edu.quiz.m8q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 8,
        question_key: "edu.quiz.m8q3.q",
        options: ["edu.quiz.m8q3.a", "edu.quiz.m8q3.b", "edu.quiz.m8q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 9,
        question_key: "edu.quiz.m9q1.q",
        options: ["edu.quiz.m9q1.a", "edu.quiz.m9q1.b", "edu.quiz.m9q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 9,
        question_key: "edu.quiz.m9q2.q",
        options: ["edu.quiz.m9q2.a", "edu.quiz.m9q2.b", "edu.quiz.m9q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 9,
        question_key: "edu.quiz.m9q3.q",
        options: ["edu.quiz.m9q3.a", "edu.quiz.m9q3.b", "edu.quiz.m9q3.c"],
        correct: 2,
    },
    QuizQuestion {
        module: 10,
        question_key: "edu.quiz.m10q1.q",
        options: ["edu.quiz.m10q1.a", "edu.quiz.m10q1.b", "edu.quiz.m10q1.c"],
        correct: 0,
    },
    QuizQuestion {
        module: 10,
        question_key: "edu.quiz.m10q2.q",
        options: ["edu.quiz.m10q2.a", "edu.quiz.m10q2.b", "edu.quiz.m10q2.c"],
        correct: 1,
    },
    QuizQuestion {
        module: 10,
        question_key: "edu.quiz.m10q3.q",
        options: ["edu.quiz.m10q3.a", "edu.quiz.m10q3.b", "edu.quiz.m10q3.c"],
        correct: 2,
    },
];

/// Cari task berdasarkan ID (`m01t1`..`m10t3`).
pub fn task(id: &str) -> Option<&'static CurriculumTask> {
    TASKS.iter().find(|t| t.id == id)
}

/// Cari modul berdasarkan nomor 1..=10.
pub fn module(id: u8) -> Option<&'static ModuleDef> {
    MODULES.iter().find(|m| m.id == id)
}

/// Tiga task milik satu modul, urut terbimbing -> insiden -> ujian/sandbox.
pub fn module_tasks(module: u8) -> Vec<&'static CurriculumTask> {
    TASKS.iter().filter(|t| t.module == module).collect()
}

/// Teori modul selalu boleh dibaca lebih awal (PRD Bagian 12);
/// yang terkunci jabatan adalah task kariernya.
pub fn module_unlocked(_rank: &str, module: u8) -> bool {
    (1..=10).contains(&module)
}

/// Alias eksplisit untuk teori yang selalu terbuka.
pub fn theory_unlocked(module: u8) -> bool {
    (1..=10).contains(&module)
}

/// True bila jabatan cukup untuk mengerjakan task karier modul ini.
pub fn module_career_unlocked(rank: &str, module: u8) -> bool {
    self::module(module).is_some_and(|m| rank_level(rank) >= rank_level(m.min_rank))
}

/// Hasil menyelesaikan satu task kurikulum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskCompletion {
    pub xp: u32,
    pub first_time: bool,
    pub module_completed: bool,
}

/// Kegagalan menyelesaikan task kurikulum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompleteError {
    UnknownTask,
    Locked,
}

/// Modul yang wajib tuntas (3 task + kuis) sebelum ujian promosi dari
/// jabatan ini: Junior modul 1-2, Engineer modul 3-7, Senior modul
/// 8-10. Kepala tidak punya ujian lagi. Syarat ini membuat promosi
/// menuntut belajar bertahap, bukan hanya mengumpulkan XP shift.
pub fn required_modules_for_promotion(rank: &str) -> &'static [u8] {
    match rank_level(rank) {
        0 => &[1, 2],
        1 => &[3, 4, 5, 6, 7],
        2 => &[8, 9, 10],
        _ => &[],
    }
}

/// True bila semua modul syarat promosi jabatan saat ini sudah tuntas.
pub fn promotion_curriculum_complete(data: &SaveData) -> bool {
    required_modules_for_promotion(&data.rank)
        .iter()
        .all(|module| module_completed(data, *module))
}

/// Selesaikan task: XP penuh hanya pertama kali. Pengulangan adalah
/// latihan tanpa XP dan tanpa hukuman, agar XP tidak bisa di-farming
/// dengan mengklik task yang sama berulang-ulang. XP pertama langsung
/// ditambahkan ke save.
pub fn complete_task(data: &mut SaveData, task_id: &str) -> Result<TaskCompletion, CompleteError> {
    let def = task(task_id).ok_or(CompleteError::UnknownTask)?;
    if rank_level(&data.rank) < rank_level(def.min_rank) {
        return Err(CompleteError::Locked);
    }
    let first_time = !data
        .completed_curriculum_tasks
        .iter()
        .any(|id| id == def.id);
    let xp = if first_time { def.xp } else { 0 };
    if first_time {
        data.completed_curriculum_tasks.push(def.id.to_string());
    }
    data.xp = data.xp.saturating_add(xp);
    Ok(TaskCompletion {
        xp,
        first_time,
        module_completed: module_completed(data, def.module),
    })
}

/// Progres task satu modul: (selesai, total).
pub fn module_progress(data: &SaveData, module: u8) -> (usize, usize) {
    let tasks = module_tasks(module);
    let done = tasks
        .iter()
        .filter(|t| data.completed_curriculum_tasks.iter().any(|id| id == t.id))
        .count();
    (done, tasks.len())
}

/// Modul tuntas bila 3 task selesai dan kuisnya lulus.
pub fn module_completed(data: &SaveData, module: u8) -> bool {
    let (done, total) = module_progress(data, module);
    total == 3 && done == total && data.completed_quizzes.contains(&module)
}

/// Tiga soal kuis satu modul.
pub fn quiz_questions(module: u8) -> Vec<&'static QuizQuestion> {
    QUIZ.iter().filter(|q| q.module == module).collect()
}

/// Nilai kuis: lulus bila minimal 2 dari 3 jawaban benar.
/// Kelulusan dicatat sekali di `completed_quizzes`.
pub fn pass_quiz(data: &mut SaveData, module: u8, answers: &[usize]) -> bool {
    let questions = quiz_questions(module);
    if questions.len() != 3 || answers.len() < questions.len() {
        return false;
    }
    let correct = questions
        .iter()
        .zip(answers.iter())
        .filter(|(q, a)| q.correct == **a)
        .count();
    let passed = correct >= 2;
    if passed && !data.completed_quizzes.contains(&module) {
        data.completed_quizzes.push(module);
    }
    passed
}
