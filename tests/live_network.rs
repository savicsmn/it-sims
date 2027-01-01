//! Pelanggan/tower/cuaca/listrik hidup: populasi peta, efek lingkungan
//! nyata ke NetworkState, perbaikan jarak jauh dashboard, kaitan
//! insiden/reputasi, dan migrasi save v6 -> v7.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use it_sims::career::company::topology_for_company;
use it_sims::i18n::{I18nPlugin, Lang, Locale};
use it_sims::incidents::{ActiveIncident, DailyPlan, IncidentStatus, TaskVariables, definition};
use it_sims::live_network::{
    CustomerStatus, EmployeeActivity, FaultCause, LiveNetwork, LiveNetworkPlugin, OfficeAction,
    PowerAction, PowerSource, RepairStart, SecurityAction, SecurityStage, ServiceStatus,
    TicketKind, TowerStatus, WeatherKind,
};
use it_sims::network::NetworkPlugin;
use it_sims::network::model::{LinkStatus, NetworkState};
use it_sims::save::migrate::migrate_value;
use it_sims::save::model::{CareerPath, SAVE_VERSION, SaveData};
use it_sims::save::storage::DataDir;
use it_sims::save::{ActiveGame, SavePlugin};
use it_sims::shift::ShiftPlugin;
use it_sims::states::{ActiveOverlay, GameState, ShiftPhase};
use it_sims::ui::actions::{PendingAction, UiAction};
use it_sims::ui::hud::Toast;

fn live_for(
    company: &str,
    rank: &str,
    weather_key: &'static str,
    event_key: &'static str,
    day: u32,
) -> (LiveNetwork, NetworkState, SaveData) {
    let data = SaveData {
        company: company.to_string(),
        rank: rank.to_string(),
        day,
        path: if company.starts_with("kantor") {
            CareerPath::OfficeIt
        } else {
            CareerPath::Noc
        },
        ..SaveData::default()
    };
    let plan = DailyPlan {
        seed: 0x1234_5678_9abc_def0,
        day,
        weather_key,
        event_key,
        company_id: company.to_string(),
        ..DailyPlan::default()
    };
    let network = topology_for_company(company, &data.company_upgrades);
    let mut live = LiveNetwork::default();
    live.reset_for_plan(&plan, &data, &network);
    (live, network, data)
}

fn tick_seconds(
    live: &mut LiveNetwork,
    network: &mut NetworkState,
    incident: &ActiveIncident,
    seconds: u32,
) -> it_sims::live_network::LiveOutcome {
    let mut total = it_sims::live_network::LiveOutcome::default();
    for _ in 0..seconds {
        let outcome = live.tick(1.0, incident, network);
        total.rep_delta += outcome.rep_delta;
        total.customers_repaired += outcome.customers_repaired;
        total.complaints += outcome.complaints;
        total.towers_restored += outcome.towers_restored;
        total.outages_handled += outcome.outages_handled;
        if outcome.completed_linked_incident.is_some() {
            total.completed_linked_incident = outcome.completed_linked_incident;
        }
        total.messages.extend(outcome.messages);
    }
    total
}

fn incident(id: &str, customer: &str, tower: &str) -> ActiveIncident {
    let def = definition(id).expect("definisi insiden ada");
    ActiveIncident::begin_task(
        def,
        def.sla_secs,
        TaskVariables {
            subnet: "10.77.3.0/24".to_string(),
            vlan: 100,
            tower: tower.to_string(),
            customer: customer.to_string(),
            device_id: "ont-zetia-f663".to_string(),
        },
    )
}

#[test]
fn populasi_pelanggan_dan_tower_mengikuti_skala_perusahaan() {
    let (small, _, _) = live_for("local_isp", "junior_noc", "weather.clear", "event.none", 1);
    assert_eq!(small.customers.len(), 12);
    assert_eq!(small.towers.len(), 3);
    assert!(
        small
            .customers
            .iter()
            .all(|c| c.name.starts_with("Pelanggan-"))
    );
    assert_eq!(small.towers[0].name, "Tower A");

    let (large, _, _) = live_for(
        "carrier_big",
        "kepala_noc",
        "weather.clear",
        "event.none",
        1,
    );
    assert_eq!(large.customers.len(), 24);
    assert_eq!(large.towers.len(), 10);

    let (office, _, _) = live_for(
        "kantor_besar",
        "kepala_office",
        "weather.clear",
        "event.none",
        1,
    );
    assert!(office.office);
    assert_eq!(office.customers.len(), 16);
    assert_eq!(office.towers.len(), 4);
    assert!(office.customers[0].name.starts_with("Karyawan-"));
}

#[test]
fn tick_hanya_sekali_per_detik_bukan_per_frame() {
    let (mut live, mut network, _) =
        live_for("local_isp", "junior_noc", "weather.clear", "event.none", 1);
    let incident = ActiveIncident::default();
    let revision = live.revision;
    for _ in 0..59 {
        live.tick(1.0 / 60.0, &incident, &mut network);
    }
    assert_eq!(live.elapsed_secs, 0);
    assert_eq!(live.revision, revision);
    live.tick(1.0 / 60.0, &incident, &mut network);
    assert_eq!(live.elapsed_secs, 1);
    assert_eq!(live.revision, revision + 1);
}

#[test]
fn badai_menaikkan_redaman_menurunkan_sinyal_dan_memicu_komplain() {
    let (mut live, mut network, _) = live_for(
        "city_isp",
        "senior_noc",
        "weather.storm",
        "event.weather",
        8,
    );
    let base_attenuation = network.link("link-olt-client").unwrap().attenuation_db;
    let base_signal = live.towers[0].signal_dbm;
    let outcome = tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 240);

    assert_eq!(live.env.weather, WeatherKind::Storm);
    assert!(live.env.fiber_attenuation_bonus_db > 2.0);
    assert!(live.towers[0].signal_dbm < base_signal - 8.0);
    assert!(network.link("link-olt-client").unwrap().attenuation_db > base_attenuation + 2.0);
    assert_ne!(
        network.link("link-ap-tower").unwrap().status,
        LinkStatus::Up,
        "link tower harus ikut terganggu badai"
    );
    assert!(
        live.customers.iter().any(|c| c.fault.is_some())
            || live.towers.iter().any(|t| t.fault.is_some()),
        "badai harus menciptakan fault nyata"
    );
    assert!(outcome.complaints > 0 || live.customers_complaint() > 0);
    assert!(network.logs.iter().any(|log| log.node_id == "live-network"));
}

#[test]
fn hujan_dan_panas_punya_efek_berbeda() {
    let (mut rain, mut rain_network, _) =
        live_for("local_isp", "junior_noc", "weather.rain", "event.none", 5);
    tick_seconds(
        &mut rain,
        &mut rain_network,
        &ActiveIncident::default(),
        200,
    );
    assert_eq!(rain.env.weather, WeatherKind::Rain);
    assert!(rain.env.fiber_attenuation_bonus_db > 0.0);
    assert!(rain.towers.iter().any(|t| t.packet_loss_pct > 0.0));

    let (mut hot, mut hot_network, _) =
        live_for("local_isp", "junior_noc", "weather.hot", "event.none", 5);
    tick_seconds(&mut hot, &mut hot_network, &ActiveIncident::default(), 300);
    assert_eq!(hot.env.weather, WeatherKind::Hot);
    assert!(hot.env.device_temp_c > 50.0);
}

#[test]
fn listrik_padam_menguras_ups_genset_mengambil_alih_dan_pemain_bisa_menyalakan_lebih_awal() {
    let (mut live, mut network, _) = live_for(
        "local_isp",
        "engineer_noc",
        "weather.clear",
        "event.power",
        9,
    );
    // Tegangan turun sebelum padam me-reboot sebagian ONT.
    tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 100);
    assert_eq!(live.env.grid_voltage, 178);
    assert!(!live.env.grid_online);

    tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 55);
    assert_eq!(live.env.grid_voltage, 0);
    assert_eq!(live.env.power_source(), PowerSource::Ups);
    assert!(live.env.ups_battery_pct < 100.0);
    assert!(
        live.towers
            .iter()
            .all(|t| t.power_source == PowerSource::Ups)
    );

    assert_eq!(live.power_action(), PowerAction::GensetStarted);
    assert_eq!(live.env.power_source(), PowerSource::Genset);
    assert_eq!(live.power_action(), PowerAction::LoadShed);
    let fuel = live.env.genset_fuel_pct;
    tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 30);
    assert!(live.env.genset_fuel_pct < fuel);
    assert!(
        live.towers
            .iter()
            .all(|t| t.power_source == PowerSource::Genset)
    );
}

#[test]
fn ups_habis_tanpa_genset_menjatuhkan_tower_dan_pelanggan() {
    let (mut live, mut network, _) = live_for(
        "local_isp",
        "engineer_noc",
        "weather.clear",
        "event.power",
        9,
    );
    live.env.genset_fuel_pct = 0.0;
    live.env.ups_battery_pct = 2.0;
    for tower in &mut live.towers {
        tower.battery_pct = 1.0;
    }
    tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 170);
    assert_eq!(live.env.power_source(), PowerSource::Down);
    assert!(live.towers_down() > 0);
    assert!(live.customers_offline() > 0);
    assert_eq!(
        network.link("link-bb-router").unwrap().status,
        LinkStatus::Down
    );
}

#[test]
fn perbaikan_jarak_jauh_pelanggan_selesai_bertahap_dan_memberi_reputasi() {
    let (mut live, mut network, _) =
        live_for("local_isp", "junior_noc", "weather.clear", "event.none", 3);
    live.customers[0].fault = Some(FaultCause::OntHang);
    live.customers[0].status = CustomerStatus::Complaint;

    assert_eq!(
        live.start_customer_repair(&ActiveIncident::default()),
        RepairStart::Started
    );
    assert_eq!(live.customers[0].status, CustomerStatus::Repairing);
    let outcome = tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 7);
    assert_eq!(live.customers[0].status, CustomerStatus::Online);
    assert_eq!(outcome.customers_repaired, 1);
    assert_eq!(outcome.rep_delta, 1);
    assert_eq!(live.stats.customers_repaired, 1);
}

#[test]
fn perbaikan_tower_dan_komplain_lama_mempengaruhi_reputasi() {
    let (mut live, mut network, _) =
        live_for("local_isp", "junior_noc", "weather.clear", "event.none", 3);
    live.towers[0].fault = Some(FaultCause::TowerLink);
    live.towers[0].status = TowerStatus::Degraded;
    assert_eq!(
        live.start_tower_repair(&ActiveIncident::default()),
        RepairStart::Started
    );
    let outcome = tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 16);
    assert_eq!(outcome.towers_restored, 1);
    assert_eq!(live.towers[0].status, TowerStatus::Online);

    live.customers[1].fault = Some(FaultCause::FiberCut);
    live.customers[1].status = CustomerStatus::Offline;
    let outcome = tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 120);
    assert!(live.customers_complaint() > 0);
    assert!(outcome.complaints > 0);
    assert!(
        outcome.rep_delta < 0,
        "komplain lama harus menurunkan reputasi"
    );
}

#[test]
fn insiden_menempel_ke_pelanggan_tower_dan_tidak_bisa_dibypass_dashboard() {
    let (mut live, mut network, _) =
        live_for("local_isp", "junior_noc", "weather.clear", "event.none", 3);
    let mut task = incident("ping_customer_down", "Pelanggan-03", "Tower B");
    for customer in &mut live.customers {
        customer.fault = None;
        customer.status = CustomerStatus::Online;
    }
    live.apply_incident(&task);
    let customer = live
        .customers
        .iter()
        .find(|c| c.name == "Pelanggan-03")
        .unwrap();
    assert_eq!(customer.status, CustomerStatus::Offline);
    assert_eq!(
        customer.linked_incident.as_deref(),
        Some("ping_customer_down")
    );
    assert_eq!(
        live.start_customer_repair(&task),
        RepairStart::BlockedByIncident,
        "task Terminal tidak boleh dilewati klik dashboard"
    );

    task.status = IncidentStatus::Resolved;
    tick_seconds(&mut live, &mut network, &task, 1);
    let customer = live
        .customers
        .iter()
        .find(|c| c.name == "Pelanggan-03")
        .unwrap();
    assert_eq!(customer.status, CustomerStatus::Online);
    assert!(customer.linked_incident.is_none());
}

#[test]
fn insiden_dashboard_selesai_lewat_perbaikan_jarak_jauh() {
    let (mut live, mut network, _) = live_for(
        "carrier_big",
        "kepala_noc",
        "weather.clear",
        "event.none",
        12,
    );
    let task = incident("major_multi_tower", "Pelanggan-01", "Tower A");
    live.apply_incident(&task);
    assert!(live.towers[0].linked_incident.is_some());
    assert_eq!(live.start_tower_repair(&task), RepairStart::Started);
    let outcome = tick_seconds(&mut live, &mut network, &task, 16);
    assert_eq!(
        outcome.completed_linked_incident.as_deref(),
        Some("major_multi_tower")
    );
}

#[test]
fn dashboard_dan_hud_menampilkan_keadaan_live_id_en() {
    let (live, _, _) = live_for(
        "local_isp",
        "junior_noc",
        "weather.storm",
        "event.weather",
        8,
    );
    let id = Locale::new(Lang::Id);
    let en = Locale::new(Lang::En);
    assert!(live.dashboard_text(&id).contains("Pelanggan online"));
    assert!(live.dashboard_text(&en).contains("Customers online"));
    assert!(live.hud_summary(&id).contains("pelanggan"));
    assert!(live.hud_summary(&en).contains("customers"));
}

#[test]
fn save_v6_migrasi_ke_v7_statistik_live_mulai_nol() {
    let mut value = serde_json::to_value(SaveData::default()).unwrap();
    value["save_version"] = serde_json::json!(6);
    let object = value.as_object_mut().unwrap();
    object.remove("live_customers_repaired");
    object.remove("live_complaints");
    object.remove("live_towers_restored");
    object.remove("live_outages_handled");
    object.remove("office_tickets_resolved");
    object.remove("meetings_protected");
    object.remove("meeting_drops");
    object.remove("pages_printed");
    object.remove("security_contained");
    let migrated = migrate_value(value).expect("save v6 harus termigrasi");
    assert_eq!(SAVE_VERSION, 7);
    assert_eq!(migrated.save_version, 7);
    assert_eq!(migrated.live_customers_repaired, 0);
    assert_eq!(migrated.live_complaints, 0);
    assert_eq!(migrated.live_towers_restored, 0);
    assert_eq!(migrated.live_outages_handled, 0);
    assert_eq!(migrated.office_tickets_resolved, 0);
    assert_eq!(migrated.meetings_protected, 0);
    assert_eq!(migrated.meeting_drops, 0);
    assert_eq!(migrated.pages_printed, 0);
    assert_eq!(migrated.security_contained, 0);
}

#[test]
fn sistem_bevy_tick_dan_aksi_dashboard_terhubung() {
    let dir = std::env::temp_dir().join(format!("it-sims-live-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        I18nPlugin,
        SavePlugin,
        NetworkPlugin,
        ShiftPlugin,
        LiveNetworkPlugin,
    ));
    app.insert_resource(DataDir(dir.clone()));
    app.init_state::<GameState>();
    app.init_state::<ShiftPhase>();
    app.init_resource::<ActiveOverlay>();
    app.init_resource::<PendingAction>();
    app.init_resource::<Toast>();
    app.init_resource::<ActiveIncident>();
    app.insert_resource(Time::<()>::default());

    let mut data = SaveData::new_character("Raka", CareerPath::Noc, Lang::Id);
    data.day = 3;
    app.world_mut().resource_mut::<ActiveGame>().set(1, data);
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Shift);
    app.world_mut()
        .resource_mut::<NextState<ShiftPhase>>()
        .set(ShiftPhase::Working);
    app.update();
    app.update();

    {
        let live = app.world().resource::<LiveNetwork>();
        assert_eq!(live.customers.len(), 12);
        assert_eq!(live.towers.len(), 3);
    }
    // Buat satu komplain, buka dashboard, klik perbaikan jarak jauh.
    {
        let mut live = app.world_mut().resource_mut::<LiveNetwork>();
        live.customers[0].fault = Some(FaultCause::OntHang);
        live.customers[0].status = CustomerStatus::Complaint;
    }
    *app.world_mut().resource_mut::<ActiveOverlay>() = ActiveOverlay::Map;
    app.world_mut()
        .resource_mut::<PendingAction>()
        .push(UiAction::LiveRepairCustomer);
    app.update();
    assert_eq!(
        app.world().resource::<LiveNetwork>().customers[0].status,
        CustomerStatus::Repairing
    );

    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f32(0.25),
    ));
    for _ in 0..40 {
        app.update();
    }
    let live = app.world().resource::<LiveNetwork>();
    assert_eq!(live.customers[0].status, CustomerStatus::Online);
    assert_eq!(live.stats.customers_repaired, 1);
    assert_eq!(
        app.world()
            .resource::<ActiveGame>()
            .data
            .live_customers_repaired,
        1
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn kantor_bertingkat_karyawan_hidup_tiket_rapat_printer_wifi_dan_layanan() {
    let (mut live, mut network, _) = live_for(
        "kantor_besar",
        "kepala_office",
        "weather.clear",
        "event.none",
        3,
    );
    assert_eq!(live.office_state.floors.len(), 4);
    assert_eq!(live.office_state.current_floor, 1);
    assert!(
        live.customers.iter().all(|employee| {
            (1..=4).contains(&employee.floor) && !employee.department.is_empty()
        })
    );
    assert_eq!(live.cycle_office_floor(), 2);
    assert_eq!(live.cycle_office_floor(), 3);

    let outcome = tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 240);
    assert!(
        live.stats.complaints > 0,
        "karyawan hidup harus mengirim tiket/komplain teks"
    );
    assert!(live.office_state.tickets.len() <= 8);
    assert!(
        live.stats.pages_printed > 0,
        "printer harus benar-benar dipakai"
    );
    assert!(
        live.office_state
            .floors
            .iter()
            .all(|floor| floor.wifi_clients >= floor.employees as u32 && floor.wifi_load_pct > 0.0),
        "WiFi tiap lantai harus punya klien dan beban"
    );
    assert!(
        live.office_state
            .floors
            .iter()
            .any(|floor| floor.meeting_active || floor.meeting_drops > 0)
            || outcome.meeting_drops > 0,
        "rapat lantai harus berjalan selama shift"
    );
    assert!(live.office_state.file_server.load_pct > 0.0);
    assert!(live.office_state.email_server.load_pct > 0.0);
    assert!(
        live.customers
            .iter()
            .any(|employee| employee.activity != EmployeeActivity::Working),
        "aktivitas karyawan harus berubah (rapat/cetak/menunggu bantuan)"
    );
    let id = Locale::new(Lang::Id);
    let text = live.dashboard_text(&id);
    assert!(text.contains("L1 WiFi"));
    assert!(text.contains("Server file"));
    assert!(text.contains("tiket:"));
    assert!(live.hud_summary(&id).contains("Lantai 3/4"));
    assert!(network.link("link-switch-printer").is_some());
    assert!(network.link("link-switch-server").is_some());
}

#[test]
fn rapat_terlindungi_qos_tidak_putus_dan_aksi_kantor_berprioritas() {
    let (mut live, mut network, _) = live_for(
        "kantor_menengah",
        "engineer_office",
        "weather.clear",
        "event.none",
        3,
    );
    live.office_state.floors[0].meeting_active = true;
    live.office_state.floors[0].meeting_quality_pct = 52.0;
    live.office_state.floors[0].meeting_protected_secs = 0;
    assert_eq!(live.office_action(), OfficeAction::MeetingProtected);
    assert_eq!(live.stats.meetings_protected, 1);
    let drops = live.stats.meeting_drops;
    tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 30);
    assert!(live.office_state.floors[0].meeting_quality_pct >= 96.0);
    assert_eq!(live.stats.meeting_drops, drops);

    // Printer macet ditangani berikutnya, antrean tidak hilang.
    live.office_state.floors[0].meeting_protected_secs = 120;
    live.office_state.floors[1].meeting_active = false;
    live.office_state.floors[0].printer_status = ServiceStatus::Degraded;
    live.office_state.floors[0].printer_queue = 7;
    assert_eq!(live.office_action(), OfficeAction::PrinterCleared);
    assert_eq!(
        live.office_state.floors[0].printer_status,
        ServiceStatus::Online
    );
    assert!(live.office_state.floors[0].printer_queue <= 7);

    // Email terganggu pulih bertahap, bukan instan.
    live.office_state.email_server.status = ServiceStatus::Degraded;
    live.office_state.email_server.queue = 20;
    assert_eq!(live.office_action(), OfficeAction::ServiceRecovering);
    tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 11);
    assert_eq!(live.office_state.email_server.status, ServiceStatus::Online);
    assert_eq!(live.office_state.email_server.queue, 0);

    // WiFi padat dioptimasi, lalu tiket umum tertua ditutup.
    live.office_state.floors[0].wifi_load_pct = 96.0;
    assert_eq!(live.office_action(), OfficeAction::WifiOptimized);
    assert!(live.office_state.floors[0].wifi_load_pct < 82.0);
}

#[test]
fn phishing_ditahan_awal_atau_ransomware_diisolasi_dan_restore_backup() {
    // Jalur benar: laporan phishing ditahan sebelum diklik.
    let (mut live, mut network, _) = live_for(
        "kantor_menengah",
        "engineer_office",
        "weather.clear",
        "event.none",
        3,
    );
    tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 90);
    assert_eq!(
        live.office_state.security_stage,
        SecurityStage::PhishingReported
    );
    assert!(
        live.office_state
            .tickets
            .iter()
            .any(|ticket| ticket.kind == TicketKind::Phishing)
    );
    assert_eq!(live.security_action(), SecurityAction::PhishingContained);
    assert_eq!(live.office_state.security_stage, SecurityStage::Contained);
    assert_eq!(live.stats.security_contained, 1);

    // Jalur diabaikan: klik -> ransomware -> isolasi -> restore.
    let (mut live, mut network, _) = live_for(
        "kantor_menengah",
        "engineer_office",
        "weather.clear",
        "event.none",
        3,
    );
    let outcome = tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 215);
    assert_eq!(live.office_state.security_stage, SecurityStage::Ransomware);
    assert_eq!(live.office_state.file_server.status, ServiceStatus::Offline);
    assert!(outcome.rep_delta < 0);
    assert_eq!(live.security_action(), SecurityAction::EndpointIsolated);
    assert_eq!(live.office_state.security_stage, SecurityStage::Isolated);
    assert_eq!(live.security_action(), SecurityAction::RestoreStarted);
    tick_seconds(&mut live, &mut network, &ActiveIncident::default(), 21);
    assert_eq!(live.office_state.security_stage, SecurityStage::Contained);
    assert_eq!(live.office_state.file_server.status, ServiceStatus::Online);
    assert_eq!(live.stats.security_contained, 1);
}

#[test]
fn insiden_kantor_menempel_ke_printer_rapat_email_dan_keamanan() {
    let (mut live, mut network, _) = live_for(
        "kantor_besar",
        "kepala_office",
        "weather.clear",
        "event.none",
        6,
    );
    let mut printer = incident("office_printer_offline", "Karyawan-03", "Ruang Kerja 2");
    live.apply_incident(&printer);
    assert_eq!(
        live.office_state.floors[1].printer_status,
        ServiceStatus::Degraded
    );
    printer.status = IncidentStatus::Resolved;
    tick_seconds(&mut live, &mut network, &printer, 1);
    assert_eq!(
        live.office_state.floors[1].printer_status,
        ServiceStatus::Online
    );

    let mut meeting = incident("office_qos_meeting", "Karyawan-01", "Ruang Kerja 1");
    live.apply_incident(&meeting);
    assert!(live.office_state.floors[0].meeting_active);
    assert!(live.office_state.floors[0].meeting_quality_pct < 70.0);
    meeting.status = IncidentStatus::Resolved;
    tick_seconds(&mut live, &mut network, &meeting, 1);
    assert!(live.office_state.floors[0].meeting_protected_secs > 0);

    let mut email = incident("office_email_client_sync", "Karyawan-02", "Ruang Kerja 1");
    live.apply_incident(&email);
    assert_eq!(
        live.office_state.email_server.status,
        ServiceStatus::Degraded
    );
    email.status = IncidentStatus::Resolved;
    tick_seconds(&mut live, &mut network, &email, 1);
    assert_eq!(live.office_state.email_server.status, ServiceStatus::Online);
}
