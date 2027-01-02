//! Pelanggan, tower, cuaca, dan listrik hidup selama shift.
//!
//! Simulasi ini sengaja kecil dan deterministik: maksimal 24 pelanggan dan
//! 10 tower, dihitung sekali per detik nyata (bukan per frame), lalu
//! hasilnya disinkronkan ke `NetworkState` agar dashboard, terminal,
//! validasi, trafik, dan LED melihat keadaan yang sama. Cuaca/listrik
//! bukan label briefing: badai menaikkan redaman fiber dan menurunkan
//! sinyal tower, hujan menaikkan latency/loss, tegangan turun me-reboot
//! ONT, dan listrik padam menguras UPS sampai genset mengambil alih.
//! Jalur kantor memakai mesin yang sama: karyawan hidup mengirim tiket
//! teks (tanpa NPC 3D), lantai/AP/printer/rapat/server file-email dan
//! insiden phishing/ransomware disimulasikan sebagai data kecil.

use bevy::prelude::*;

use crate::career::company::{budget_upgrade_level, company_by_id};
use crate::devices::led::NetworkStatus;
use crate::i18n::Locale;
use crate::incidents::{ActiveIncident, DailyPlan, IncidentStatus, TaskAction};
use crate::network::model::{LinkStatus, LogLevel, NetworkState};
use crate::save::storage::DataDir;
use crate::save::{ActiveGame, model::SaveData};
use crate::shift::{ShiftTally, try_resolve_with_action};
use crate::states::{ActiveOverlay, GameState, ShiftPhase};
use crate::ui::actions::{PendingAction, UiAction};
use crate::ui::hud::Toast;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WeatherKind {
    #[default]
    Clear,
    Rain,
    Storm,
    Hot,
}

impl WeatherKind {
    pub fn from_key(key: &str) -> Self {
        match key {
            "weather.rain" => Self::Rain,
            "weather.storm" => Self::Storm,
            "weather.hot" => Self::Hot,
            _ => Self::Clear,
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Clear => "weather.clear",
            Self::Rain => "weather.rain",
            Self::Storm => "weather.storm",
            Self::Hot => "weather.hot",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PowerSource {
    #[default]
    Grid,
    Ups,
    Genset,
    Down,
}

impl PowerSource {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Grid => "live.power.grid",
            Self::Ups => "live.power.ups",
            Self::Genset => "live.power.genset",
            Self::Down => "live.power.down",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultCause {
    OntHang,
    Provisioning,
    FiberAttenuation,
    FiberCut,
    TowerLink,
    TowerPower,
    Congestion,
    Dns,
    Config,
    DeviceHeat,
    PrinterJam,
    WifiCongestion,
    FileServer,
    EmailServer,
    Phishing,
    Ransomware,
}

impl FaultCause {
    pub const fn key(self) -> &'static str {
        match self {
            Self::OntHang => "live.cause.ont_hang",
            Self::Provisioning => "live.cause.provisioning",
            Self::FiberAttenuation => "live.cause.fiber_attenuation",
            Self::FiberCut => "live.cause.fiber_cut",
            Self::TowerLink => "live.cause.tower_link",
            Self::TowerPower => "live.cause.tower_power",
            Self::Congestion => "live.cause.congestion",
            Self::Dns => "live.cause.dns",
            Self::Config => "live.cause.config",
            Self::DeviceHeat => "live.cause.device_heat",
            Self::PrinterJam => "live.cause.printer_jam",
            Self::WifiCongestion => "live.cause.wifi_congestion",
            Self::FileServer => "live.cause.file_server",
            Self::EmailServer => "live.cause.email_server",
            Self::Phishing => "live.cause.phishing",
            Self::Ransomware => "live.cause.ransomware",
        }
    }

    const fn repair_secs(self) -> f32 {
        match self {
            Self::OntHang => 6.0,
            Self::Provisioning | Self::Dns | Self::Config => 10.0,
            Self::Congestion => 12.0,
            Self::FiberAttenuation => 18.0,
            Self::FiberCut => 30.0,
            Self::TowerLink => 15.0,
            Self::TowerPower => 12.0,
            Self::DeviceHeat => 14.0,
            Self::PrinterJam => 12.0,
            Self::WifiCongestion => 12.0,
            Self::FileServer | Self::EmailServer => 16.0,
            Self::Phishing => 18.0,
            Self::Ransomware => 30.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CustomerStatus {
    #[default]
    Online,
    Degraded,
    Offline,
    Complaint,
    Repairing,
}

impl CustomerStatus {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Online => "live.status.online",
            Self::Degraded => "live.status.degraded",
            Self::Offline => "live.status.offline",
            Self::Complaint => "live.status.complaint",
            Self::Repairing => "live.status.repairing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TowerStatus {
    #[default]
    Online,
    Degraded,
    Offline,
    Repairing,
}

impl TowerStatus {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Online => "live.status.online",
            Self::Degraded => "live.status.degraded",
            Self::Offline => "live.status.offline",
            Self::Repairing => "live.status.repairing",
        }
    }
}

/// Aktivitas karyawan kantor yang terlihat dari tiket/dashboard.
/// Karyawan adalah data + teks, bukan NPC 3D, agar tetap ringan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmployeeActivity {
    #[default]
    Working,
    Meeting,
    Printing,
    WaitingHelp,
}

impl EmployeeActivity {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Working => "live.activity.working",
            Self::Meeting => "live.activity.meeting",
            Self::Printing => "live.activity.printing",
            Self::WaitingHelp => "live.activity.waiting_help",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LiveCustomer {
    pub id: String,
    pub name: String,
    pub tower_index: usize,
    pub olt_index: usize,
    pub status: CustomerStatus,
    pub fault: Option<FaultCause>,
    pub signal_dbm: f32,
    pub latency_ms: f32,
    pub traffic_mbps: u32,
    pub complaint_secs: u32,
    pub repair_remaining: f32,
    pub linked_incident: Option<String>,
    /// Lantai kantor (1..=4); 0 untuk pelanggan NOC.
    pub floor: u8,
    /// Departemen/ruang kerja fiktif karyawan.
    pub department: &'static str,
    pub activity: EmployeeActivity,
    base_signal_dbm: f32,
    fault_secs: u32,
    complaint_counted: bool,
    repair_was_complaint: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LiveTower {
    pub id: String,
    pub name: String,
    pub status: TowerStatus,
    pub fault: Option<FaultCause>,
    pub signal_dbm: f32,
    pub traffic_pct: f32,
    pub latency_ms: f32,
    pub packet_loss_pct: f32,
    pub power_source: PowerSource,
    pub battery_pct: f32,
    pub repair_remaining: f32,
    pub linked_incident: Option<String>,
    /// Lantai AP kantor (1..=4); 0 untuk tower NOC.
    pub floor: u8,
    base_signal_dbm: f32,
    base_traffic_pct: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LiveEnvironment {
    pub weather: WeatherKind,
    pub weather_intensity: f32,
    pub grid_voltage: u32,
    pub grid_online: bool,
    pub ups_battery_pct: f32,
    pub genset_on: bool,
    pub genset_fuel_pct: f32,
    pub load_shed: bool,
    pub device_temp_c: f32,
    pub fiber_attenuation_bonus_db: f32,
}

impl Default for LiveEnvironment {
    fn default() -> Self {
        Self {
            weather: WeatherKind::Clear,
            weather_intensity: 0.0,
            grid_voltage: 220,
            grid_online: true,
            ups_battery_pct: 100.0,
            genset_on: false,
            genset_fuel_pct: 80.0,
            load_shed: false,
            device_temp_c: 36.0,
            fiber_attenuation_bonus_db: 0.0,
        }
    }
}

impl LiveEnvironment {
    pub fn power_source(&self) -> PowerSource {
        if self.grid_online {
            PowerSource::Grid
        } else if self.genset_on && self.genset_fuel_pct > 0.0 {
            PowerSource::Genset
        } else if self.ups_battery_pct > 0.0 {
            PowerSource::Ups
        } else {
            PowerSource::Down
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServiceStatus {
    #[default]
    Online,
    Degraded,
    Offline,
    Recovering,
}

impl ServiceStatus {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Online => "live.service.online",
            Self::Degraded => "live.service.degraded",
            Self::Offline => "live.service.offline",
            Self::Recovering => "live.service.recovering",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SecurityStage {
    #[default]
    None,
    PhishingReported,
    Clicked,
    Ransomware,
    Isolated,
    Restoring,
    Contained,
}

impl SecurityStage {
    pub const fn key(self) -> &'static str {
        match self {
            Self::None => "live.security.none",
            Self::PhishingReported => "live.security.phishing",
            Self::Clicked => "live.security.clicked",
            Self::Ransomware => "live.security.ransomware",
            Self::Isolated => "live.security.isolated",
            Self::Restoring => "live.security.restoring",
            Self::Contained => "live.security.contained",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketKind {
    WifiSlow,
    Printer,
    Meeting,
    FileServer,
    Email,
    Phishing,
    Ransomware,
    General,
}

impl TicketKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::WifiSlow => "live.ticket.wifi",
            Self::Printer => "live.ticket.printer",
            Self::Meeting => "live.ticket.meeting",
            Self::FileServer => "live.ticket.file",
            Self::Email => "live.ticket.email",
            Self::Phishing => "live.ticket.phishing",
            Self::Ransomware => "live.ticket.ransomware",
            Self::General => "live.ticket.general",
        }
    }
}

/// Tiket teks karyawan. Antrean dibatasi 8 agar dashboard dan memori
/// tetap kecil; tiket lama yang selesai langsung dibuang.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveTicket {
    pub id: u32,
    pub employee_index: usize,
    pub floor: u8,
    pub kind: TicketKind,
    pub age_secs: u32,
}

/// Keadaan satu lantai kantor: AP/WiFi, ruang rapat, dan printer
/// dipakai bersama karyawan lantai itu.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveFloor {
    pub floor: u8,
    pub employees: usize,
    pub wifi_clients: u32,
    pub wifi_load_pct: f32,
    pub meeting_active: bool,
    pub meeting_participants: u32,
    pub meeting_quality_pct: f32,
    pub meeting_drops: u32,
    pub meeting_protected_secs: u32,
    pub printer_queue: u32,
    pub printer_pages_printed: u32,
    pub printer_paper_pct: f32,
    pub printer_toner_pct: f32,
    pub printer_status: ServiceStatus,
}

impl LiveFloor {
    fn new(floor: u8, employees: usize, seed: u64) -> Self {
        Self {
            floor,
            employees,
            wifi_clients: employees as u32 + 3,
            wifi_load_pct: 38.0 + (hash64(seed ^ u64::from(floor)) % 18) as f32,
            meeting_active: false,
            meeting_participants: 0,
            meeting_quality_pct: 100.0,
            meeting_drops: 0,
            meeting_protected_secs: 0,
            printer_queue: 0,
            printer_pages_printed: 0,
            printer_paper_pct: 72.0 - f32::from(floor) * 7.0,
            printer_toner_pct: 68.0 - f32::from(floor) * 5.0,
            printer_status: ServiceStatus::Online,
        }
    }
}

/// Server layanan perusahaan (file/email) sebagai data simulasi.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveService {
    pub status: ServiceStatus,
    pub load_pct: f32,
    pub queue: u32,
    pub storage_pct: f32,
    pub recovery_remaining: u32,
}

impl Default for LiveService {
    fn default() -> Self {
        Self {
            status: ServiceStatus::Online,
            load_pct: 35.0,
            queue: 0,
            storage_pct: 58.0,
            recovery_remaining: 0,
        }
    }
}

/// Seluruh keadaan hidup khusus IT kantor. Kosong di jalur NOC.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OfficeLiveState {
    pub floors: Vec<LiveFloor>,
    pub current_floor: u8,
    pub file_server: LiveService,
    pub email_server: LiveService,
    pub security_stage: SecurityStage,
    pub security_employee: usize,
    pub security_timer: u32,
    pub awareness_secs: u32,
    pub tickets: Vec<LiveTicket>,
    next_ticket_id: u32,
}

impl OfficeLiveState {
    pub fn open_tickets(&self) -> usize {
        self.tickets.len()
    }

    pub fn meeting_quality_pct(&self) -> f32 {
        self.floors
            .iter()
            .filter(|floor| floor.meeting_active)
            .map(|floor| floor.meeting_quality_pct)
            .fold(100.0, f32::min)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LiveShiftStats {
    pub customers_repaired: u32,
    pub complaints: u32,
    pub towers_restored: u32,
    pub outages_handled: u32,
    pub office_tickets_resolved: u32,
    pub meetings_protected: u32,
    pub meeting_drops: u32,
    pub pages_printed: u32,
    pub security_contained: u32,
    pub rep_delta: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LiveOutcome {
    pub rep_delta: i32,
    pub customers_repaired: u32,
    pub complaints: u32,
    pub towers_restored: u32,
    pub outages_handled: u32,
    pub office_tickets_resolved: u32,
    pub meetings_protected: u32,
    pub meeting_drops: u32,
    pub pages_printed: u32,
    pub security_contained: u32,
    pub completed_linked_incident: Option<String>,
    pub messages: Vec<LiveMessage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveMessage {
    CustomerRepaired(String),
    TowerRestored(String),
    ComplaintPenalty,
    GensetStarted,
    PowerOutage,
    OfficeTicket,
    MeetingDrop,
    SecurityAlert,
    ServiceRecovered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepairStart {
    Started,
    NothingToRepair,
    BlockedByIncident,
    BlockedByPower,
    AlreadyRepairing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    GensetStarted,
    LoadShed,
    UpsTested,
    NothingToDo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficeAction {
    MeetingProtected,
    PrinterCleared,
    ServiceRecovering,
    WifiOptimized,
    TicketResolved,
    NothingToDo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityAction {
    PhishingContained,
    EndpointIsolated,
    RestoreStarted,
    AwarenessTraining,
    NothingToDo,
}

#[derive(Resource, Debug, Clone, PartialEq)]
pub struct LiveNetwork {
    pub seed: u64,
    pub day: u32,
    pub company_id: String,
    pub office: bool,
    pub elapsed_secs: u32,
    pub revision: u64,
    pub customers: Vec<LiveCustomer>,
    pub towers: Vec<LiveTower>,
    pub env: LiveEnvironment,
    pub office_state: OfficeLiveState,
    pub stats: LiveShiftStats,
    initial_weather: WeatherKind,
    event_key: String,
    accumulator: f32,
    ups_level: usize,
    applied_incident_key: Option<String>,
    handled_incident_key: Option<String>,
    last_power_phase: u8,
    rep_gain_this_shift: i32,
    rep_loss_this_shift: i32,
    base_olt_attenuation_db: f32,
    last_log_signature: u64,
}

impl Default for LiveNetwork {
    fn default() -> Self {
        Self {
            seed: 0,
            day: 0,
            company_id: String::new(),
            office: false,
            elapsed_secs: 0,
            revision: 0,
            customers: Vec::new(),
            towers: Vec::new(),
            env: LiveEnvironment::default(),
            office_state: OfficeLiveState::default(),
            stats: LiveShiftStats::default(),
            initial_weather: WeatherKind::Clear,
            event_key: "event.none".to_string(),
            accumulator: 0.0,
            ups_level: 0,
            applied_incident_key: None,
            handled_incident_key: None,
            last_power_phase: 0,
            rep_gain_this_shift: 0,
            rep_loss_this_shift: 0,
            base_olt_attenuation_db: 19.5,
            last_log_signature: 0,
        }
    }
}

fn hash64(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

impl LiveNetwork {
    /// Buat populasi pelanggan/tower hari ini dari rencana ter-seed dan
    /// skala perusahaan. Jumlahnya dibatasi kecil agar tick 1 detik dan
    /// dashboard tetap ringan di HP kelas Helio G85.
    pub fn reset_for_plan(&mut self, plan: &DailyPlan, data: &SaveData, network: &NetworkState) {
        let company = company_by_id(&data.company);
        let scale = company.map(|c| c.scale).unwrap_or("small");
        self.office = crate::career::office::is_office_company(&data.company);
        let tower_count = company.map(|c| c.towers as usize).unwrap_or(3).clamp(1, 10);
        let customer_count = match (self.office, scale) {
            (true, "large") => 16,
            (true, "medium") => 12,
            (true, _) => 8,
            (false, "large") => 24,
            (false, "medium") => 18,
            (false, _) => 12,
        };
        self.seed = plan.seed ^ u64::from(plan.day).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.day = plan.day;
        self.company_id = data.company.clone();
        self.elapsed_secs = 0;
        self.revision = self.revision.wrapping_add(1);
        self.stats = LiveShiftStats::default();
        self.initial_weather = WeatherKind::from_key(plan.weather_key);
        self.event_key = plan.event_key.to_string();
        self.accumulator = 0.0;
        self.ups_level = budget_upgrade_level(data, "ups_capacity");
        self.applied_incident_key = None;
        self.handled_incident_key = None;
        self.last_power_phase = 0;
        self.rep_gain_this_shift = 0;
        self.rep_loss_this_shift = 0;
        self.last_log_signature = 0;
        self.base_olt_attenuation_db = network
            .link("link-olt-client")
            .map(|link| link.attenuation_db)
            .unwrap_or(19.5);
        self.env = LiveEnvironment {
            weather: self.initial_weather,
            weather_intensity: match self.initial_weather {
                WeatherKind::Clear => 0.0,
                WeatherKind::Rain => 0.45,
                WeatherKind::Storm => 0.65,
                WeatherKind::Hot => 0.55,
            },
            genset_fuel_pct: 72.0 + (hash64(self.seed) % 24) as f32,
            device_temp_c: if self.initial_weather == WeatherKind::Hot {
                46.0
            } else {
                36.0
            },
            ..LiveEnvironment::default()
        };

        self.towers = (0..tower_count)
            .map(|index| {
                let jitter = (hash64(self.seed ^ index as u64) % 7) as f32;
                LiveTower {
                    id: format!("tower-{}", index + 1),
                    name: if self.office {
                        format!("AP Lantai {}", index + 1)
                    } else {
                        format!("Tower {}", (b'A' + index as u8) as char)
                    },
                    status: TowerStatus::Online,
                    fault: None,
                    signal_dbm: -58.0 - jitter,
                    traffic_pct: 34.0 + jitter * 4.0,
                    latency_ms: 6.0 + jitter,
                    packet_loss_pct: 0.0,
                    power_source: PowerSource::Grid,
                    battery_pct: 92.0 + (index % 5) as f32,
                    repair_remaining: 0.0,
                    linked_incident: None,
                    floor: if self.office { index as u8 + 1 } else { 0 },
                    base_signal_dbm: -58.0 - jitter,
                    base_traffic_pct: 34.0 + jitter * 4.0,
                }
            })
            .collect();

        self.customers = (0..customer_count)
            .map(|index| {
                let jitter = (hash64(self.seed.rotate_left(17) ^ index as u64) % 6) as f32;
                LiveCustomer {
                    id: format!("customer-{:02}", index + 1),
                    name: if self.office {
                        format!("Karyawan-{:02}", index + 1)
                    } else {
                        format!("Pelanggan-{:02}", index + 1)
                    },
                    tower_index: index % tower_count,
                    olt_index: index % company.map(|c| c.olt_count as usize).unwrap_or(1).max(1),
                    status: CustomerStatus::Online,
                    fault: None,
                    signal_dbm: if self.office {
                        -46.0 - jitter
                    } else {
                        -19.0 - jitter
                    },
                    latency_ms: 4.0 + jitter,
                    traffic_mbps: 18 + (index as u32 * 7) % 55,
                    complaint_secs: 0,
                    repair_remaining: 0.0,
                    linked_incident: None,
                    floor: if self.office {
                        (index % tower_count) as u8 + 1
                    } else {
                        0
                    },
                    department: if self.office {
                        ["Operasional", "Keuangan", "Pemasaran", "Teknik"][index % 4]
                    } else {
                        "Pelanggan"
                    },
                    activity: EmployeeActivity::Working,
                    base_signal_dbm: if self.office {
                        -46.0 - jitter
                    } else {
                        -19.0 - jitter
                    },
                    fault_secs: 0,
                    complaint_counted: false,
                    repair_was_complaint: false,
                }
            })
            .collect();

        self.office_state = if self.office {
            OfficeLiveState {
                floors: (0..tower_count)
                    .map(|index| {
                        let employees = self
                            .customers
                            .iter()
                            .filter(|customer| customer.tower_index == index)
                            .count();
                        LiveFloor::new(index as u8 + 1, employees, self.seed)
                    })
                    .collect(),
                current_floor: 1,
                file_server: LiveService {
                    load_pct: 42.0,
                    storage_pct: 61.0 + (hash64(self.seed >> 7) % 18) as f32,
                    ..LiveService::default()
                },
                email_server: LiveService {
                    load_pct: 36.0,
                    queue: 2,
                    storage_pct: 54.0 + (hash64(self.seed >> 13) % 16) as f32,
                    ..LiveService::default()
                },
                security_stage: SecurityStage::None,
                security_employee: (hash64(self.seed ^ 0x5ec0) as usize) % customer_count.max(1),
                security_timer: 0,
                awareness_secs: 0,
                tickets: Vec::new(),
                next_ticket_id: 1,
            }
        } else {
            OfficeLiveState::default()
        };

        // Satu pelanggan awal yang lambat pada hari bukan pertama membuat
        // dashboard hidup sejak awal tanpa langsung menghukum pemain baru.
        if plan.day > 1 && !self.customers.is_empty() {
            let index = (hash64(self.seed ^ 0x51ab) as usize) % self.customers.len();
            self.customers[index].fault = Some(FaultCause::Congestion);
            self.customers[index].status = CustomerStatus::Degraded;
        }
    }

    pub fn customers_online(&self) -> usize {
        self.customers
            .iter()
            .filter(|c| c.status == CustomerStatus::Online)
            .count()
    }

    pub fn customers_complaint(&self) -> usize {
        self.customers
            .iter()
            .filter(|c| c.status == CustomerStatus::Complaint)
            .count()
    }

    pub fn customers_offline(&self) -> usize {
        self.customers
            .iter()
            .filter(|c| {
                matches!(
                    c.status,
                    CustomerStatus::Offline | CustomerStatus::Complaint
                )
            })
            .count()
    }

    pub fn towers_online(&self) -> usize {
        self.towers
            .iter()
            .filter(|t| t.status == TowerStatus::Online)
            .count()
    }

    pub fn towers_down(&self) -> usize {
        self.towers
            .iter()
            .filter(|t| t.status == TowerStatus::Offline)
            .count()
    }

    fn incident_key(incident: &ActiveIncident) -> Option<String> {
        let id = incident.definition_id.as_ref()?;
        let vars = incident.variables.as_ref();
        Some(format!(
            "{}|{}|{}",
            id,
            vars.map(|v| v.customer.as_str()).unwrap_or_default(),
            vars.map(|v| v.tower.as_str()).unwrap_or_default()
        ))
    }

    fn customer_index_for(&self, incident: &ActiveIncident) -> usize {
        if self.customers.is_empty() {
            return 0;
        }
        if let Some(vars) = &incident.variables
            && let Some(index) = self.customers.iter().position(|c| {
                c.name == vars.customer
                    || c.name
                        .ends_with(vars.customer.trim_start_matches("Karyawan"))
            })
        {
            return index;
        }
        (hash64(self.seed ^ incident.base_xp as u64) as usize) % self.customers.len()
    }

    fn tower_index_for(&self, incident: &ActiveIncident) -> usize {
        if self.towers.is_empty() {
            return 0;
        }
        if let Some(vars) = &incident.variables {
            if let Some(index) = self.towers.iter().position(|t| t.name == vars.tower) {
                return index;
            }
            if let Some(letter) = vars.tower.chars().last() {
                if letter.is_ascii_uppercase() {
                    return ((letter as u8 - b'A') as usize).min(self.towers.len() - 1);
                }
                if let Some(digit) = letter.to_digit(10) {
                    return (digit as usize)
                        .saturating_sub(1)
                        .min(self.towers.len() - 1);
                }
            }
        }
        (hash64(self.seed.rotate_left(9) ^ incident.base_xp as u64) as usize) % self.towers.len()
    }

    fn cause_for_incident(id: &str, category: &str) -> Option<FaultCause> {
        if id.contains("phishing") {
            Some(FaultCause::Phishing)
        } else if id.contains("ransomware") {
            Some(FaultCause::Ransomware)
        } else if id.contains("printer") {
            Some(FaultCause::PrinterJam)
        } else if id.contains("email") {
            Some(FaultCause::EmailServer)
        } else if id.contains("server_share")
            || id.contains("shared_drive")
            || id.contains("backup_restore")
            || id.contains("server_disk")
            || id.contains("server_overload")
        {
            Some(FaultCause::FileServer)
        } else if id.contains("meeting") || id.contains("qos") {
            Some(FaultCause::Congestion)
        } else if id.contains("wifi") || id.contains("ap_") || id.contains("storm_ap") {
            Some(FaultCause::WifiCongestion)
        } else if id.contains("dns") {
            Some(FaultCause::Dns)
        } else if id.contains("fiber") || id.contains("splitter") || id.contains("pon") {
            Some(FaultCause::FiberAttenuation)
        } else if id.contains("storm") || id.contains("tower") || id.contains("ap_") {
            Some(FaultCause::TowerLink)
        } else if id.contains("power") || id.contains("ups") || id.contains("genset") {
            Some(FaultCause::TowerPower)
        } else if id.contains("slow") || id.contains("congestion") || id.contains("overload") {
            Some(FaultCause::Congestion)
        } else if id.contains("ont") || id.contains("customer") || id.contains("ping") {
            Some(FaultCause::OntHang)
        } else if category == "config" {
            Some(FaultCause::Config)
        } else if category == "physical" {
            Some(FaultCause::Provisioning)
        } else if category == "diagnosis" {
            Some(FaultCause::Congestion)
        } else {
            None
        }
    }

    /// Pasang dampak insiden aktif ke pelanggan/tower yang disebut task.
    pub fn apply_incident(&mut self, incident: &ActiveIncident) {
        let Some(key) = Self::incident_key(incident) else {
            return;
        };
        if self.applied_incident_key.as_deref() == Some(&key) {
            return;
        }
        self.applied_incident_key = Some(key);
        self.handled_incident_key = None;
        let Some(def) = incident.definition() else {
            return;
        };
        if def.is_routine() {
            return;
        }
        let Some(cause) = Self::cause_for_incident(&def.id, &def.category) else {
            return;
        };
        let customer_index = self.customer_index_for(incident);
        let tower_index = self.tower_index_for(incident);
        let major = def.category == "major"
            || def.id.contains("storm")
            || def.id.contains("power")
            || def.id.contains("multi_tower");

        if (matches!(
            cause,
            FaultCause::TowerLink | FaultCause::TowerPower | FaultCause::DeviceHeat
        ) || major)
            && let Some(tower) = self.towers.get_mut(tower_index)
        {
            tower.fault = Some(cause);
            tower.linked_incident = Some(def.id.clone());
            tower.status = if cause == FaultCause::TowerPower {
                TowerStatus::Degraded
            } else {
                TowerStatus::Offline
            };
        }
        if let Some(customer) = self.customers.get_mut(customer_index) {
            customer.fault = Some(if major && cause == FaultCause::TowerLink {
                FaultCause::FiberAttenuation
            } else {
                cause
            });
            customer.linked_incident = Some(def.id.clone());
            customer.status = CustomerStatus::Offline;
            customer.fault_secs = 0;
        }
        if self.office {
            self.apply_office_incident(&def.id, cause, customer_index, tower_index);
        }
        if major {
            for offset in 1..=2 {
                let index = (customer_index + offset) % self.customers.len().max(1);
                if let Some(customer) = self.customers.get_mut(index)
                    && customer.linked_incident.is_none()
                {
                    customer.fault = Some(FaultCause::Congestion);
                    customer.status = CustomerStatus::Degraded;
                }
            }
        }
        self.revision = self.revision.wrapping_add(1);
    }

    fn clear_linked_incident(&mut self, incident: &ActiveIncident, failed: bool) {
        let Some(key) = Self::incident_key(incident) else {
            return;
        };
        if self.handled_incident_key.as_deref() == Some(&key) {
            return;
        }
        self.handled_incident_key = Some(key);
        let Some(id) = incident.definition_id.as_deref() else {
            return;
        };
        for customer in &mut self.customers {
            if customer.linked_incident.as_deref() == Some(id) {
                customer.linked_incident = None;
                if failed {
                    customer.status = CustomerStatus::Complaint;
                    customer.complaint_secs = customer.complaint_secs.max(30);
                    customer.fault_secs = customer.fault_secs.max(30);
                } else {
                    customer.fault = None;
                    customer.fault_secs = 0;
                    customer.complaint_secs = 0;
                    customer.complaint_counted = false;
                    customer.status = CustomerStatus::Online;
                }
            }
        }
        for tower in &mut self.towers {
            if tower.linked_incident.as_deref() == Some(id) {
                tower.linked_incident = None;
                if !failed {
                    tower.fault = None;
                    tower.status = TowerStatus::Online;
                } else {
                    tower.status = TowerStatus::Degraded;
                }
            }
        }
        if self.office && !failed {
            self.clear_office_incident(id);
        }
        self.revision = self.revision.wrapping_add(1);
    }

    fn sync_incident(&mut self, incident: &ActiveIncident) {
        match incident.status {
            IncidentStatus::Active => self.apply_incident(incident),
            IncidentStatus::Resolved => self.clear_linked_incident(incident, false),
            IncidentStatus::Failed => self.clear_linked_incident(incident, true),
            IncidentStatus::Inactive => {}
        }
    }

    /// Mulai perbaikan jarak jauh pelanggan terburuk dari dashboard.
    pub fn start_customer_repair(&mut self, incident: &ActiveIncident) -> RepairStart {
        let Some(index) = self
            .customers
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                (c.fault.is_some() || c.status != CustomerStatus::Online)
                    && c.repair_remaining <= 0.0
                    && !(c.linked_incident.is_some()
                        && incident.is_active()
                        && incident.action != Some(TaskAction::Dashboard))
                    && !self.towers.get(c.tower_index).is_some_and(|t| {
                        t.status == TowerStatus::Offline && t.fault == Some(FaultCause::TowerPower)
                    })
            })
            .max_by_key(|(_, c)| {
                let status_score = match c.status {
                    CustomerStatus::Complaint => 40,
                    CustomerStatus::Offline => 30,
                    CustomerStatus::Degraded => 20,
                    CustomerStatus::Repairing => 0,
                    CustomerStatus::Online => 0,
                };
                status_score + c.complaint_secs.min(30)
            })
            .map(|(index, _)| index)
        else {
            if self.customers.iter().any(|c| c.repair_remaining > 0.0) {
                return RepairStart::AlreadyRepairing;
            }
            if self.customers.iter().any(|c| {
                c.linked_incident.is_some()
                    && incident.is_active()
                    && incident.action != Some(TaskAction::Dashboard)
            }) {
                return RepairStart::BlockedByIncident;
            }
            if self.customers.iter().any(|c| {
                self.towers.get(c.tower_index).is_some_and(|t| {
                    t.status == TowerStatus::Offline && t.fault == Some(FaultCause::TowerPower)
                })
            }) {
                return RepairStart::BlockedByPower;
            }
            return RepairStart::NothingToRepair;
        };
        let customer = &self.customers[index];
        let cause = customer.fault.unwrap_or(FaultCause::OntHang);
        let was_complaint = customer.complaint_counted
            || matches!(
                customer.status,
                CustomerStatus::Complaint | CustomerStatus::Offline
            );
        let customer = &mut self.customers[index];
        customer.repair_was_complaint = was_complaint;
        customer.repair_remaining = cause.repair_secs();
        customer.status = CustomerStatus::Repairing;
        self.revision = self.revision.wrapping_add(1);
        RepairStart::Started
    }

    /// Mulai reroute/reboot tower terburuk dari dashboard.
    pub fn start_tower_repair(&mut self, incident: &ActiveIncident) -> RepairStart {
        let Some(index) = self
            .towers
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                (t.fault.is_some() || t.status != TowerStatus::Online)
                    && t.repair_remaining <= 0.0
                    && !(t.linked_incident.is_some()
                        && incident.is_active()
                        && incident.action != Some(TaskAction::Dashboard))
                    && !(t.fault == Some(FaultCause::TowerPower)
                        && self.env.power_source() == PowerSource::Down)
            })
            .max_by_key(|(_, t)| match t.status {
                TowerStatus::Offline => 30,
                TowerStatus::Degraded => 20,
                TowerStatus::Repairing => 0,
                TowerStatus::Online => 0,
            })
            .map(|(index, _)| index)
        else {
            if self.towers.iter().any(|t| t.repair_remaining > 0.0) {
                return RepairStart::AlreadyRepairing;
            }
            if self.towers.iter().any(|t| {
                t.linked_incident.is_some()
                    && incident.is_active()
                    && incident.action != Some(TaskAction::Dashboard)
            }) {
                return RepairStart::BlockedByIncident;
            }
            if self.towers.iter().any(|t| {
                t.fault == Some(FaultCause::TowerPower)
                    && self.env.power_source() == PowerSource::Down
            }) {
                return RepairStart::BlockedByPower;
            }
            return RepairStart::NothingToRepair;
        };
        let tower = &self.towers[index];
        let cause = tower.fault.unwrap_or(FaultCause::TowerLink);
        let tower = &mut self.towers[index];
        tower.repair_remaining = cause.repair_secs();
        tower.status = TowerStatus::Repairing;
        self.revision = self.revision.wrapping_add(1);
        RepairStart::Started
    }

    fn push_office_ticket(
        &mut self,
        employee_index: usize,
        kind: TicketKind,
        outcome: Option<&mut LiveOutcome>,
    ) -> bool {
        if !self.office || self.office_state.tickets.len() >= 8 {
            return false;
        }
        let floor = self
            .customers
            .get(employee_index)
            .map(|customer| customer.floor.max(1))
            .unwrap_or(1);
        if self
            .office_state
            .tickets
            .iter()
            .any(|ticket| ticket.kind == kind && ticket.floor == floor && ticket.age_secs < 90)
        {
            return false;
        }
        let id = self.office_state.next_ticket_id;
        self.office_state.next_ticket_id = self.office_state.next_ticket_id.saturating_add(1);
        self.office_state.tickets.push(LiveTicket {
            id,
            employee_index,
            floor,
            kind,
            age_secs: 0,
        });
        self.stats.complaints = self.stats.complaints.saturating_add(1);
        if let Some(outcome) = outcome {
            outcome.complaints = outcome.complaints.saturating_add(1);
            outcome.messages.push(LiveMessage::OfficeTicket);
        }
        true
    }

    fn resolve_office_tickets(&mut self, kind: Option<TicketKind>, floor: Option<u8>) -> u32 {
        let before = self.office_state.tickets.len();
        self.office_state.tickets.retain(|ticket| {
            !(kind.is_none_or(|want| ticket.kind == want)
                && floor.is_none_or(|want| ticket.floor == want))
        });
        let resolved = (before - self.office_state.tickets.len()) as u32;
        self.stats.office_tickets_resolved =
            self.stats.office_tickets_resolved.saturating_add(resolved);
        resolved
    }

    fn apply_office_incident(
        &mut self,
        id: &str,
        cause: FaultCause,
        customer_index: usize,
        tower_index: usize,
    ) {
        let floor_index = tower_index.min(self.office_state.floors.len().saturating_sub(1));
        match cause {
            FaultCause::PrinterJam => {
                if let Some(floor) = self.office_state.floors.get_mut(floor_index) {
                    floor.printer_status = ServiceStatus::Degraded;
                    floor.printer_queue = floor.printer_queue.max(6);
                }
                self.push_office_ticket(customer_index, TicketKind::Printer, None);
            }
            FaultCause::WifiCongestion | FaultCause::TowerLink => {
                if let Some(floor) = self.office_state.floors.get_mut(floor_index) {
                    floor.wifi_load_pct = floor.wifi_load_pct.max(92.0);
                }
                self.push_office_ticket(customer_index, TicketKind::WifiSlow, None);
            }
            FaultCause::Congestion if id.contains("meeting") || id.contains("qos") => {
                if let Some(floor) = self.office_state.floors.get_mut(floor_index) {
                    floor.meeting_active = true;
                    floor.meeting_participants = floor.meeting_participants.max(5);
                    floor.meeting_quality_pct = floor.meeting_quality_pct.min(58.0);
                    floor.meeting_protected_secs = 0;
                }
                self.push_office_ticket(customer_index, TicketKind::Meeting, None);
            }
            FaultCause::FileServer => {
                self.office_state.file_server.status = ServiceStatus::Degraded;
                self.office_state.file_server.load_pct =
                    self.office_state.file_server.load_pct.max(91.0);
                self.push_office_ticket(customer_index, TicketKind::FileServer, None);
            }
            FaultCause::EmailServer => {
                self.office_state.email_server.status = ServiceStatus::Degraded;
                self.office_state.email_server.queue = self.office_state.email_server.queue.max(24);
                self.push_office_ticket(customer_index, TicketKind::Email, None);
            }
            FaultCause::Phishing => {
                self.office_state.security_stage = SecurityStage::PhishingReported;
                self.office_state.security_employee = customer_index;
                self.push_office_ticket(customer_index, TicketKind::Phishing, None);
            }
            FaultCause::Ransomware => {
                self.office_state.security_stage = SecurityStage::Ransomware;
                self.office_state.security_employee = customer_index;
                self.office_state.file_server.status = ServiceStatus::Offline;
                self.push_office_ticket(customer_index, TicketKind::Ransomware, None);
            }
            _ => {}
        }
    }

    fn clear_office_incident(&mut self, id: &str) {
        if id.contains("printer") {
            for floor in &mut self.office_state.floors {
                floor.printer_status = ServiceStatus::Online;
            }
            self.resolve_office_tickets(Some(TicketKind::Printer), None);
        } else if id.contains("wifi") || id.contains("ap_") || id.contains("storm_ap") {
            for floor in &mut self.office_state.floors {
                floor.wifi_load_pct = floor.wifi_load_pct.min(62.0);
            }
            self.resolve_office_tickets(Some(TicketKind::WifiSlow), None);
        } else if id.contains("meeting") || id.contains("qos") {
            for floor in &mut self.office_state.floors {
                if floor.meeting_active {
                    floor.meeting_protected_secs = floor.meeting_protected_secs.max(120);
                    floor.meeting_quality_pct = floor.meeting_quality_pct.max(96.0);
                }
            }
            self.resolve_office_tickets(Some(TicketKind::Meeting), None);
        } else if id.contains("email") {
            self.office_state.email_server.status = ServiceStatus::Online;
            self.office_state.email_server.queue = 0;
            self.resolve_office_tickets(Some(TicketKind::Email), None);
        } else if id.contains("server") || id.contains("shared_drive") || id.contains("backup") {
            if self.office_state.security_stage != SecurityStage::Ransomware {
                self.office_state.file_server.status = ServiceStatus::Online;
                self.office_state.file_server.load_pct =
                    self.office_state.file_server.load_pct.min(55.0);
            }
            self.resolve_office_tickets(Some(TicketKind::FileServer), None);
        } else if id.contains("security") || id.contains("phishing") || id.contains("ransomware") {
            self.office_state.security_stage = SecurityStage::Contained;
            self.resolve_office_tickets(Some(TicketKind::Phishing), None);
            self.resolve_office_tickets(Some(TicketKind::Ransomware), None);
        }
    }

    /// Pindah lantai kantor lewat tangga/lift atau dashboard. Geometri
    /// ruangan yang sama mewakili lantai aktif; lantai lain tetap
    /// disimulasikan sebagai data, tidak dirender sebagai NPC/ruangan
    /// berat tambahan.
    pub fn cycle_office_floor(&mut self) -> u8 {
        if !self.office || self.office_state.floors.is_empty() {
            return 0;
        }
        let total = self.office_state.floors.len() as u8;
        self.office_state.current_floor = self.office_state.current_floor % total + 1;
        self.revision = self.revision.wrapping_add(1);
        self.office_state.current_floor
    }

    /// Aksi operasional kantor dari dashboard, prioritas rapat yang
    /// sedang berjalan, printer macet, layanan file/email, WiFi padat,
    /// lalu tiket karyawan tertua.
    pub fn office_action(&mut self) -> OfficeAction {
        if !self.office {
            return OfficeAction::NothingToDo;
        }
        let current = self.office_state.current_floor;
        // 1. Rapat tidak boleh putus: reservasi QoS lantai aktif dulu,
        // lalu lantai lain yang rapatnya belum terlindungi.
        let meeting_index = self
            .office_state
            .floors
            .iter()
            .position(|floor| {
                floor.floor == current && floor.meeting_active && floor.meeting_protected_secs == 0
            })
            .or_else(|| {
                self.office_state
                    .floors
                    .iter()
                    .position(|floor| floor.meeting_active && floor.meeting_protected_secs == 0)
            });
        if let Some(index) = meeting_index {
            let floor_no = self.office_state.floors[index].floor;
            self.office_state.floors[index].meeting_protected_secs = 180;
            self.office_state.floors[index].meeting_quality_pct = self.office_state.floors[index]
                .meeting_quality_pct
                .max(96.0);
            self.stats.meetings_protected = self.stats.meetings_protected.saturating_add(1);
            self.resolve_office_tickets(Some(TicketKind::Meeting), Some(floor_no));
            self.revision = self.revision.wrapping_add(1);
            return OfficeAction::MeetingProtected;
        }
        // 2. Printer macet/kertas habis di lantai aktif diprioritaskan.
        let printer_index = self
            .office_state
            .floors
            .iter()
            .position(|floor| {
                floor.floor == current && floor.printer_status != ServiceStatus::Online
            })
            .or_else(|| {
                self.office_state
                    .floors
                    .iter()
                    .position(|floor| floor.printer_status != ServiceStatus::Online)
            });
        if let Some(index) = printer_index {
            let floor_no = self.office_state.floors[index].floor;
            let floor = &mut self.office_state.floors[index];
            floor.printer_status = ServiceStatus::Online;
            floor.printer_paper_pct = floor.printer_paper_pct.max(65.0);
            floor.printer_toner_pct = floor.printer_toner_pct.max(45.0);
            self.resolve_office_tickets(Some(TicketKind::Printer), Some(floor_no));
            self.revision = self.revision.wrapping_add(1);
            return OfficeAction::PrinterCleared;
        }
        // 3. Layanan file/email terganggu: failover/restart bertahap.
        // Ransomware tidak boleh direstart sebelum isolasi keamanan.
        if self.office_state.file_server.status != ServiceStatus::Online
            && self.office_state.file_server.status != ServiceStatus::Recovering
            && self.office_state.security_stage != SecurityStage::Ransomware
        {
            self.office_state.file_server.status = ServiceStatus::Recovering;
            self.office_state.file_server.recovery_remaining = 14;
            self.revision = self.revision.wrapping_add(1);
            return OfficeAction::ServiceRecovering;
        }
        if self.office_state.email_server.status != ServiceStatus::Online
            && self.office_state.email_server.status != ServiceStatus::Recovering
        {
            self.office_state.email_server.status = ServiceStatus::Recovering;
            self.office_state.email_server.recovery_remaining = 10;
            self.revision = self.revision.wrapping_add(1);
            return OfficeAction::ServiceRecovering;
        }
        // 4. WiFi padat: optimasi channel + roaming antar-AP lantai.
        if let Some(index) = self
            .office_state
            .floors
            .iter()
            .position(|floor| floor.wifi_load_pct > 82.0)
        {
            let floor_no = self.office_state.floors[index].floor;
            self.office_state.floors[index].wifi_load_pct =
                (self.office_state.floors[index].wifi_load_pct - 28.0).max(42.0);
            self.resolve_office_tickets(Some(TicketKind::WifiSlow), Some(floor_no));
            self.revision = self.revision.wrapping_add(1);
            return OfficeAction::WifiOptimized;
        }
        // 5. Tiket tertua ditutup dan karyawan kembali bekerja.
        if let Some(position) = self.office_state.tickets.iter().position(|ticket| {
            !matches!(ticket.kind, TicketKind::Phishing | TicketKind::Ransomware)
        }) {
            let ticket = self.office_state.tickets.remove(position);
            self.stats.office_tickets_resolved =
                self.stats.office_tickets_resolved.saturating_add(1);
            if let Some(employee) = self.customers.get_mut(ticket.employee_index)
                && employee.linked_incident.is_none()
            {
                employee.fault = None;
                employee.status = CustomerStatus::Online;
                employee.activity = EmployeeActivity::Working;
                employee.complaint_secs = 0;
                employee.fault_secs = 0;
                employee.complaint_counted = false;
            }
            self.revision = self.revision.wrapping_add(1);
            return OfficeAction::TicketResolved;
        }
        OfficeAction::NothingToDo
    }

    /// Penanganan keamanan edukatif bertahap: tahan phishing sebelum
    /// diklik; bila sudah diklik/ransomware, isolasi dulu, reset
    /// password+MFA, lalu pulihkan file dari backup. Tanpa ancaman,
    /// aksi ini menjalankan pelatihan kesadaran + cek MFA.
    pub fn security_action(&mut self) -> SecurityAction {
        if !self.office {
            return SecurityAction::NothingToDo;
        }
        match self.office_state.security_stage {
            SecurityStage::PhishingReported => {
                self.office_state.security_stage = SecurityStage::Contained;
                self.office_state.awareness_secs = 300;
                self.stats.security_contained = self.stats.security_contained.saturating_add(1);
                self.resolve_office_tickets(Some(TicketKind::Phishing), None);
                self.revision = self.revision.wrapping_add(1);
                SecurityAction::PhishingContained
            }
            SecurityStage::Clicked | SecurityStage::Ransomware => {
                self.office_state.security_stage = SecurityStage::Isolated;
                let employee = self.office_state.security_employee;
                if let Some(customer) = self.customers.get_mut(employee) {
                    customer.fault = Some(FaultCause::Ransomware);
                    customer.status = CustomerStatus::Offline;
                    customer.activity = EmployeeActivity::WaitingHelp;
                }
                self.revision = self.revision.wrapping_add(1);
                SecurityAction::EndpointIsolated
            }
            SecurityStage::Isolated => {
                self.office_state.security_stage = SecurityStage::Restoring;
                self.office_state.security_timer = 20;
                self.office_state.file_server.status = ServiceStatus::Recovering;
                self.office_state.file_server.recovery_remaining = 20;
                self.revision = self.revision.wrapping_add(1);
                SecurityAction::RestoreStarted
            }
            SecurityStage::None | SecurityStage::Contained => {
                self.office_state.awareness_secs = 300;
                self.revision = self.revision.wrapping_add(1);
                SecurityAction::AwarenessTraining
            }
            SecurityStage::Restoring => SecurityAction::NothingToDo,
        }
    }

    /// Aksi listrik dari dashboard: nyalakan genset lebih awal, hemat
    /// beban saat genset jalan, atau uji/isi UPS saat listrik normal.
    pub fn power_action(&mut self) -> PowerAction {
        if !self.env.grid_online && !self.env.genset_on && self.env.genset_fuel_pct > 0.0 {
            self.env.genset_on = true;
            self.stats.outages_handled = self.stats.outages_handled.saturating_add(1);
            self.revision = self.revision.wrapping_add(1);
            PowerAction::GensetStarted
        } else if self.env.genset_on && !self.env.load_shed {
            self.env.load_shed = true;
            self.revision = self.revision.wrapping_add(1);
            PowerAction::LoadShed
        } else if self.env.grid_online && self.env.ups_battery_pct < 99.0 {
            self.env.ups_battery_pct = (self.env.ups_battery_pct + 8.0).min(100.0);
            self.revision = self.revision.wrapping_add(1);
            PowerAction::UpsTested
        } else {
            PowerAction::NothingToDo
        }
    }

    fn weather_phase(&self) -> (WeatherKind, f32) {
        let t = self.elapsed_secs;
        if self.event_key == "event.weather" {
            return match t {
                0..=59 => (WeatherKind::Rain, 0.55),
                60..=329 => (WeatherKind::Storm, 0.92),
                330..=419 => (WeatherKind::Rain, 0.45),
                _ => (WeatherKind::Clear, 0.08),
            };
        }
        match self.initial_weather {
            WeatherKind::Storm => match t {
                0..=149 => (WeatherKind::Rain, 0.62),
                150..=329 => (WeatherKind::Storm, 0.85),
                330..=419 => (WeatherKind::Rain, 0.4),
                _ => (WeatherKind::Clear, 0.08),
            },
            WeatherKind::Rain => {
                let intensity = if (180..=360).contains(&t) { 0.72 } else { 0.45 };
                (WeatherKind::Rain, intensity)
            }
            WeatherKind::Hot => (WeatherKind::Hot, if t > 240 { 0.82 } else { 0.55 }),
            WeatherKind::Clear => (WeatherKind::Clear, 0.0),
        }
    }

    /// Fase listrik: 0 normal, 1 tegangan turun, 2 padam.
    fn power_phase(&self) -> (u8, u32) {
        let t = self.elapsed_secs;
        if self.event_key == "event.power" {
            return match t {
                0..=89 => (0, 220),
                90..=149 => (1, 178),
                150..=359 => (2, 0),
                360..=419 => (1, 190),
                _ => (0, 220),
            };
        }
        if self.env.weather == WeatherKind::Storm && (215..=305).contains(&t) {
            return (2, 0);
        }
        if self.day > 2 && self.day % 4 == 0 && (240..=285).contains(&t) {
            return (1, 185);
        }
        (0, 220)
    }

    fn update_environment(&mut self, outcome: &mut LiveOutcome) {
        let (weather, intensity) = self.weather_phase();
        self.env.weather = weather;
        self.env.weather_intensity = intensity;
        let (phase, voltage) = self.power_phase();
        let previous_phase = self.last_power_phase;
        self.env.grid_voltage = voltage;
        self.env.grid_online = phase == 0;
        if phase != previous_phase {
            if phase == 2 {
                outcome.messages.push(LiveMessage::PowerOutage);
                if self.event_key != "event.power" {
                    self.stats.outages_handled = self.stats.outages_handled.saturating_add(1);
                    outcome.outages_handled = outcome.outages_handled.saturating_add(1);
                }
            }
            if phase == 1 {
                // Tegangan turun me-reboot sebagian ONT/AP.
                for index in 0..self.customers.len() {
                    if hash64(self.seed ^ self.elapsed_secs as u64 ^ index as u64) % 5 == 0
                        && self.customers[index].fault.is_none()
                    {
                        self.customers[index].fault = Some(FaultCause::OntHang);
                        self.customers[index].status = CustomerStatus::Degraded;
                    }
                }
            }
            self.last_power_phase = phase;
        }

        // Genset otomatis menyala 12 detik sesudah padam bila bahan
        // bakar ada; pemain bisa menyalakannya lebih awal dari dashboard.
        if phase == 2
            && !self.env.genset_on
            && self.env.genset_fuel_pct > 0.0
            && self.elapsed_secs >= 162
            && (self.event_key == "event.power" || self.elapsed_secs >= 227)
        {
            self.env.genset_on = true;
            outcome.messages.push(LiveMessage::GensetStarted);
            if self.event_key == "event.power" {
                self.stats.outages_handled = self.stats.outages_handled.saturating_add(1);
                outcome.outages_handled = outcome.outages_handled.saturating_add(1);
            }
        }
        if self.env.grid_online {
            self.env.genset_on = false;
            self.env.load_shed = false;
            self.env.ups_battery_pct = (self.env.ups_battery_pct + 0.35).min(100.0);
        } else if self.env.genset_on && self.env.genset_fuel_pct > 0.0 {
            self.env.genset_fuel_pct =
                (self.env.genset_fuel_pct - if self.env.load_shed { 0.04 } else { 0.07 }).max(0.0);
            self.env.ups_battery_pct = (self.env.ups_battery_pct + 0.12).min(100.0);
            if self.env.genset_fuel_pct <= 0.0 {
                self.env.genset_on = false;
            }
        } else {
            let drain = 0.55 / (1.0 + self.ups_level as f32 * 0.35);
            self.env.ups_battery_pct = (self.env.ups_battery_pct - drain).max(0.0);
        }

        self.env.fiber_attenuation_bonus_db = match weather {
            WeatherKind::Clear => 0.0,
            WeatherKind::Rain => 0.45 * intensity,
            WeatherKind::Storm => 3.1 * intensity,
            WeatherKind::Hot => 0.2 * intensity,
        };
        let target_temp = match weather {
            WeatherKind::Hot => 46.0 + intensity * 13.0,
            WeatherKind::Storm => 31.0,
            WeatherKind::Rain => 33.0,
            WeatherKind::Clear => 37.0,
        } + if self.env.load_shed { -3.0 } else { 0.0 };
        self.env.device_temp_c += (target_temp - self.env.device_temp_c) * 0.02;
    }

    fn spawn_environment_faults(&mut self) {
        let active_faults = self.customers.iter().filter(|c| c.fault.is_some()).count()
            + self.towers.iter().filter(|t| t.fault.is_some()).count();
        if active_faults >= 5 {
            return;
        }
        let t = self.elapsed_secs;
        let roll = hash64(self.seed ^ u64::from(t).wrapping_mul(0x2545_f491));
        match self.env.weather {
            WeatherKind::Storm if t % 20 == 0 && roll % 100 < 72 => {
                if roll % 3 == 0 && !self.towers.is_empty() {
                    let index = (roll as usize / 3) % self.towers.len();
                    if self.towers[index].fault.is_none() {
                        self.towers[index].fault = Some(FaultCause::TowerLink);
                        self.towers[index].status = TowerStatus::Degraded;
                    }
                } else if !self.customers.is_empty() {
                    let index = (roll as usize / 5) % self.customers.len();
                    if self.customers[index].fault.is_none() {
                        self.customers[index].fault = Some(if roll % 7 == 0 {
                            FaultCause::FiberCut
                        } else {
                            FaultCause::FiberAttenuation
                        });
                        self.customers[index].status = CustomerStatus::Offline;
                    }
                }
            }
            WeatherKind::Rain if t % 30 == 0 && roll % 100 < 45 => {
                if !self.customers.is_empty() {
                    let index = (roll as usize) % self.customers.len();
                    if self.customers[index].fault.is_none() {
                        self.customers[index].fault = Some(FaultCause::Congestion);
                        self.customers[index].status = CustomerStatus::Degraded;
                    }
                }
            }
            WeatherKind::Hot
                if t % 45 == 0
                    && self.env.device_temp_c > 52.0
                    && roll % 100 < 55
                    && !self.towers.is_empty() =>
            {
                let index = (roll as usize) % self.towers.len();
                if self.towers[index].fault.is_none() {
                    self.towers[index].fault = Some(FaultCause::DeviceHeat);
                    self.towers[index].status = TowerStatus::Degraded;
                }
            }
            _ => {}
        }
    }

    fn complete_repairs(&mut self, outcome: &mut LiveOutcome) {
        for customer in &mut self.customers {
            if customer.repair_remaining <= 0.0 {
                continue;
            }
            customer.repair_remaining = (customer.repair_remaining - 1.0).max(0.0);
            if customer.repair_remaining > 0.0 {
                continue;
            }
            let was_complaint = customer.repair_was_complaint || customer.complaint_counted;
            if let Some(linked) = customer.linked_incident.take() {
                outcome.completed_linked_incident = Some(linked);
            } else if was_complaint && self.rep_gain_this_shift < 3 {
                self.rep_gain_this_shift += 1;
                self.stats.rep_delta += 1;
                outcome.rep_delta += 1;
            }
            customer.fault = None;
            customer.fault_secs = 0;
            customer.complaint_secs = 0;
            customer.complaint_counted = false;
            customer.repair_was_complaint = false;
            customer.status = CustomerStatus::Online;
            self.stats.customers_repaired = self.stats.customers_repaired.saturating_add(1);
            outcome.customers_repaired = outcome.customers_repaired.saturating_add(1);
            outcome
                .messages
                .push(LiveMessage::CustomerRepaired(customer.name.clone()));
        }
        for tower in &mut self.towers {
            if tower.repair_remaining <= 0.0 {
                continue;
            }
            tower.repair_remaining = (tower.repair_remaining - 1.0).max(0.0);
            if tower.repair_remaining > 0.0 {
                continue;
            }
            if let Some(linked) = tower.linked_incident.take() {
                outcome.completed_linked_incident = Some(linked);
            } else if self.rep_gain_this_shift < 3 {
                self.rep_gain_this_shift += 1;
                self.stats.rep_delta += 1;
                outcome.rep_delta += 1;
            }
            tower.fault = None;
            tower.status = TowerStatus::Online;
            self.stats.towers_restored = self.stats.towers_restored.saturating_add(1);
            outcome.towers_restored = outcome.towers_restored.saturating_add(1);
            outcome
                .messages
                .push(LiveMessage::TowerRestored(tower.name.clone()));
        }
    }

    fn update_towers(&mut self) {
        let weather_penalty = match self.env.weather {
            WeatherKind::Clear => 0.0,
            WeatherKind::Rain => 6.0 * self.env.weather_intensity,
            WeatherKind::Storm => 15.0 * self.env.weather_intensity,
            WeatherKind::Hot => 2.0,
        };
        for (index, tower) in self.towers.iter_mut().enumerate() {
            let jitter =
                ((hash64(self.seed ^ u64::from(self.elapsed_secs / 5) ^ (index as u64) << 8) % 5)
                    as f32)
                    - 2.0;
            tower.signal_dbm = tower.base_signal_dbm - weather_penalty + jitter;
            let reroute = if self.env.weather == WeatherKind::Storm {
                18.0
            } else if self.env.weather == WeatherKind::Rain {
                7.0
            } else {
                0.0
            };
            tower.traffic_pct = (tower.base_traffic_pct
                + reroute
                + ((self.elapsed_secs / 30 + index as u32) % 5) as f32 * 2.0
                - if self.env.load_shed { 12.0 } else { 0.0 })
            .clamp(5.0, 98.0);

            if self.env.grid_online {
                tower.power_source = PowerSource::Grid;
                tower.battery_pct = (tower.battery_pct + 0.3).min(100.0);
            } else if self.env.genset_on && self.env.genset_fuel_pct > 0.0 {
                tower.power_source = PowerSource::Genset;
                tower.battery_pct = (tower.battery_pct + 0.1).min(100.0);
            } else if tower.battery_pct > 0.0 && self.env.ups_battery_pct > 0.0 {
                tower.power_source = PowerSource::Ups;
                tower.battery_pct = (tower.battery_pct - 0.5).max(0.0);
            } else {
                tower.power_source = PowerSource::Down;
                tower.battery_pct = 0.0;
            }

            tower.packet_loss_pct = if tower.power_source == PowerSource::Down {
                100.0
            } else {
                ((tower.traffic_pct - 72.0).max(0.0) * 0.35
                    + match self.env.weather {
                        WeatherKind::Storm => 7.0 * self.env.weather_intensity,
                        WeatherKind::Rain => 2.5 * self.env.weather_intensity,
                        _ => 0.0,
                    })
                .clamp(0.0, 45.0)
            };
            tower.latency_ms = if tower.power_source == PowerSource::Down {
                999.0
            } else {
                5.0 + tower.traffic_pct * 0.22 + tower.packet_loss_pct * 1.7
            };

            if tower.repair_remaining > 0.0 {
                tower.status = TowerStatus::Repairing;
            } else if tower.power_source == PowerSource::Down {
                tower.status = TowerStatus::Offline;
                if tower.fault.is_none() {
                    tower.fault = Some(FaultCause::TowerPower);
                }
            } else if tower.fault == Some(FaultCause::TowerPower) && tower.linked_incident.is_none()
            {
                // Listrik pulih/genset jalan: fault daya lingkungan selesai
                // sendiri, fault insiden tetap menunggu task pemain.
                tower.fault = None;
                tower.status = TowerStatus::Online;
            } else if tower.fault.is_some() {
                tower.status = if tower.fault == Some(FaultCause::TowerLink)
                    && self.env.weather == WeatherKind::Storm
                {
                    TowerStatus::Offline
                } else {
                    TowerStatus::Degraded
                };
            } else if tower.signal_dbm < -78.0 || tower.packet_loss_pct > 9.0 {
                tower.status = TowerStatus::Degraded;
            } else {
                tower.status = TowerStatus::Online;
            }
        }
    }

    fn update_customers(&mut self, outcome: &mut LiveOutcome) {
        // Tanpa alokasi per tick: status tower dibaca per pelanggan dari
        // array kecil tetap (maksimal 10 tower).
        let mut tower_down = [false; 10];
        for (index, tower) in self.towers.iter().enumerate().take(10) {
            tower_down[index] = tower.status == TowerStatus::Offline;
        }
        for customer in &mut self.customers {
            let tower_down = tower_down
                .get(customer.tower_index)
                .copied()
                .unwrap_or(false);
            let fault_penalty = match customer.fault {
                Some(FaultCause::FiberCut) => 14.0,
                Some(FaultCause::FiberAttenuation) => 7.0,
                Some(FaultCause::OntHang | FaultCause::Provisioning) => 4.0,
                _ => 0.0,
            };
            customer.signal_dbm = if self.office {
                // Karyawan memakai WiFi AP lantai: cuaca hanya sedikit
                // berpengaruh, kepadatan/fault lebih menentukan.
                customer.base_signal_dbm - self.env.weather_intensity * 2.0 - fault_penalty
            } else {
                customer.base_signal_dbm - self.env.fiber_attenuation_bonus_db - fault_penalty
            };
            if customer.repair_remaining > 0.0 {
                customer.status = CustomerStatus::Repairing;
                customer.traffic_mbps = 0;
                customer.latency_ms = 999.0;
                continue;
            }
            if tower_down || customer.fault == Some(FaultCause::FiberCut) {
                customer.status = CustomerStatus::Offline;
            } else if customer.fault.is_some()
                || (!self.office && customer.signal_dbm < -28.0)
                || (self.office && customer.signal_dbm < -72.0)
            {
                customer.status = CustomerStatus::Degraded;
            } else {
                customer.status = CustomerStatus::Online;
            }

            if customer.status == CustomerStatus::Online {
                customer.fault_secs = 0;
                customer.complaint_secs = 0;
                customer.complaint_counted = false;
                customer.latency_ms = 4.0
                    + match self.env.weather {
                        WeatherKind::Storm => 18.0,
                        WeatherKind::Rain => 7.0,
                        _ => 0.0,
                    };
                customer.traffic_mbps =
                    18 + ((self.elapsed_secs / 20 + customer.olt_index as u32) % 6) * 9;
            } else {
                customer.fault_secs = customer.fault_secs.saturating_add(1);
                customer.traffic_mbps = if customer.status == CustomerStatus::Offline {
                    0
                } else {
                    8
                };
                customer.latency_ms = if customer.status == CustomerStatus::Offline {
                    999.0
                } else {
                    85.0 + self.env.weather_intensity * 90.0
                };
                if customer.fault_secs >= 20 {
                    customer.status = CustomerStatus::Complaint;
                    customer.complaint_secs = customer.complaint_secs.saturating_add(1);
                    if !customer.complaint_counted {
                        customer.complaint_counted = true;
                        self.stats.complaints = self.stats.complaints.saturating_add(1);
                        outcome.complaints = outcome.complaints.saturating_add(1);
                    }
                }
            }
        }

        // Komplain yang dibiarkan terlalu lama menurunkan reputasi,
        // dibatasi agar satu shift buruk tidak langsung memecat pemain.
        let long_complaints = self
            .customers
            .iter()
            .filter(|c| c.complaint_secs >= 60)
            .count();
        if long_complaints > 0 && self.elapsed_secs % 60 == 0 && self.rep_loss_this_shift > -3 {
            self.rep_loss_this_shift -= 1;
            self.stats.rep_delta -= 1;
            outcome.rep_delta -= 1;
            outcome.messages.push(LiveMessage::ComplaintPenalty);
        }
    }

    fn update_office(&mut self, outcome: &mut LiveOutcome) {
        if !self.office {
            return;
        }
        let t = self.elapsed_secs;
        let power_down = self.env.power_source() == PowerSource::Down;

        // --- Keamanan: phishing -> klik -> ransomware bila diabaikan.
        if self.office_state.awareness_secs > 0 {
            self.office_state.awareness_secs -= 1;
        }
        if self.day >= 2 && t == 90 && self.office_state.security_stage == SecurityStage::None {
            let employee = self.office_state.security_employee;
            if self.office_state.awareness_secs > 0 {
                self.office_state.security_stage = SecurityStage::Contained;
                self.stats.security_contained = self.stats.security_contained.saturating_add(1);
                outcome.security_contained = outcome.security_contained.saturating_add(1);
                outcome.messages.push(LiveMessage::SecurityAlert);
            } else {
                self.office_state.security_stage = SecurityStage::PhishingReported;
                self.push_office_ticket(employee, TicketKind::Phishing, Some(outcome));
                outcome.messages.push(LiveMessage::SecurityAlert);
            }
        }
        if t == 150 && self.office_state.security_stage == SecurityStage::PhishingReported {
            self.office_state.security_stage = SecurityStage::Clicked;
            let employee = self.office_state.security_employee;
            if let Some(customer) = self.customers.get_mut(employee) {
                customer.fault = Some(FaultCause::Phishing);
                customer.status = CustomerStatus::Degraded;
                customer.activity = EmployeeActivity::WaitingHelp;
            }
            outcome.messages.push(LiveMessage::SecurityAlert);
        }
        if t == 215 && self.office_state.security_stage == SecurityStage::Clicked {
            self.office_state.security_stage = SecurityStage::Ransomware;
            self.office_state.file_server.status = ServiceStatus::Offline;
            self.office_state.file_server.queue =
                self.office_state.file_server.queue.saturating_add(30);
            let employee = self.office_state.security_employee;
            self.push_office_ticket(employee, TicketKind::Ransomware, Some(outcome));
            if self.rep_loss_this_shift > -3 {
                self.rep_loss_this_shift -= 1;
                self.stats.rep_delta -= 1;
                outcome.rep_delta -= 1;
            }
            outcome.messages.push(LiveMessage::SecurityAlert);
        }
        if self.office_state.security_stage == SecurityStage::Restoring {
            self.office_state.security_timer = self.office_state.security_timer.saturating_sub(1);
            if self.office_state.security_timer == 0 {
                self.office_state.security_stage = SecurityStage::Contained;
                self.stats.security_contained = self.stats.security_contained.saturating_add(1);
                outcome.security_contained = outcome.security_contained.saturating_add(1);
                self.resolve_office_tickets(Some(TicketKind::Phishing), None);
                self.resolve_office_tickets(Some(TicketKind::Ransomware), None);
                let employee = self.office_state.security_employee;
                if let Some(customer) = self.customers.get_mut(employee)
                    && customer.linked_incident.is_none()
                {
                    customer.fault = None;
                    customer.status = CustomerStatus::Online;
                    customer.activity = EmployeeActivity::Working;
                    customer.complaint_secs = 0;
                    customer.fault_secs = 0;
                    customer.complaint_counted = false;
                }
                outcome.messages.push(LiveMessage::ServiceRecovered);
            }
        }

        // --- Layanan file/email: beban, antrean, pemulihan bertahap.
        let online_employees = self.customers_online() as f32;
        for (service, is_file) in [
            (&mut self.office_state.file_server, true),
            (&mut self.office_state.email_server, false),
        ] {
            if service.status == ServiceStatus::Recovering {
                service.recovery_remaining = service.recovery_remaining.saturating_sub(1);
                if service.recovery_remaining == 0 {
                    service.status = ServiceStatus::Online;
                    service.queue = 0;
                    service.load_pct = 42.0;
                    outcome.messages.push(LiveMessage::ServiceRecovered);
                }
            } else if power_down {
                service.status = ServiceStatus::Offline;
                service.queue = service.queue.saturating_add(1);
            } else {
                if service.status == ServiceStatus::Offline
                    && !(is_file && self.office_state.security_stage == SecurityStage::Ransomware)
                {
                    service.status = ServiceStatus::Degraded;
                }
                let base = if is_file { 34.0 } else { 30.0 };
                service.load_pct =
                    (base + online_employees * 1.7 + ((t / 45) % 5) as f32 * 3.0).clamp(15.0, 98.0);
                if service.status == ServiceStatus::Online {
                    service.queue = service.queue.saturating_sub(2);
                } else if t % 5 == 0 {
                    service.queue = service.queue.saturating_add(1);
                }
                service.storage_pct = (service.storage_pct + 0.002).min(99.0);
            }
        }
        if self.office_state.file_server.status == ServiceStatus::Online {
            self.resolve_office_tickets(Some(TicketKind::FileServer), None);
        }
        if self.office_state.email_server.status == ServiceStatus::Online {
            self.resolve_office_tickets(Some(TicketKind::Email), None);
        }
        // Gangguan layanan terjadwal deterministik, tidak tiap hari.
        if t == 120 && self.day % 3 == 0 {
            self.office_state.email_server.status = ServiceStatus::Degraded;
            self.office_state.email_server.queue =
                self.office_state.email_server.queue.saturating_add(18);
            let employee = (hash64(self.seed ^ 0xe1a1) as usize) % self.customers.len().max(1);
            self.push_office_ticket(employee, TicketKind::Email, Some(outcome));
        }
        if t == 260
            && self.day % 4 == 0
            && self.office_state.security_stage != SecurityStage::Ransomware
        {
            self.office_state.file_server.status = ServiceStatus::Degraded;
            self.office_state.file_server.load_pct =
                self.office_state.file_server.load_pct.max(93.0);
            let employee = (hash64(self.seed ^ 0xf11e) as usize) % self.customers.len().max(1);
            self.push_office_ticket(employee, TicketKind::FileServer, Some(outcome));
        }

        // --- Per lantai: WiFi, rapat, printer.
        let mut ap_status = [TowerStatus::Online; 4];
        let mut ap_loss = [0.0f32; 4];
        let mut ap_latency = [0.0f32; 4];
        for (index, tower) in self.towers.iter().enumerate().take(4) {
            ap_status[index] = tower.status;
            ap_loss[index] = tower.packet_loss_pct;
            ap_latency[index] = tower.latency_ms;
        }
        let mut pending_tickets: [Option<(usize, TicketKind)>; 4] = [None; 4];
        for index in 0..self.office_state.floors.len().min(4) {
            let floor_no = self.office_state.floors[index].floor;
            let employees = self.office_state.floors[index].employees;
            let meeting_window = ((t + u32::from(floor_no.saturating_sub(1)) * 70) % 240) < 90;
            let floor = &mut self.office_state.floors[index];
            if floor.meeting_protected_secs > 0 {
                floor.meeting_protected_secs -= 1;
            }
            floor.meeting_active = meeting_window || floor.meeting_protected_secs > 0;
            floor.meeting_participants = if floor.meeting_active {
                3 + ((hash64(self.seed ^ u64::from(floor_no)) % 4) as u32)
            } else {
                0
            };
            floor.wifi_clients = employees as u32
                + ((t / 60 + u32::from(floor_no)) % 4)
                + floor.meeting_participants / 2;
            let jitter = ((hash64(self.seed ^ u64::from(t / 10) ^ (u64::from(floor_no) << 12)) % 13)
                as f32)
                - 6.0;
            floor.wifi_load_pct = (30.0
                + floor.wifi_clients as f32 * 3.2
                + if floor.meeting_active { 18.0 } else { 0.0 }
                + jitter
                - if floor.meeting_protected_secs > 0 {
                    12.0
                } else {
                    0.0
                })
            .clamp(12.0, 98.0);

            floor.meeting_quality_pct = if !floor.meeting_active {
                100.0
            } else if ap_status[index] == TowerStatus::Offline || power_down {
                0.0
            } else if floor.meeting_protected_secs > 0 {
                // QoS reservasi: rapat terlindungi tidak putus selama
                // AP dan listrik hidup, trafik lain yang dikorbankan.
                97.0
            } else {
                (102.0
                    - floor.wifi_load_pct * 0.38
                    - ap_loss[index] * 1.8
                    - ap_latency[index] * 0.12)
                    .clamp(35.0, 99.0)
            };
            if floor.meeting_active && floor.meeting_quality_pct < 70.0 && t % 10 == 0 && t > 0 {
                floor.meeting_drops = floor.meeting_drops.saturating_add(1);
                self.stats.meeting_drops = self.stats.meeting_drops.saturating_add(1);
                outcome.meeting_drops = outcome.meeting_drops.saturating_add(1);
                outcome.messages.push(LiveMessage::MeetingDrop);
                let employee = self
                    .customers
                    .iter()
                    .position(|customer| customer.floor == floor_no)
                    .unwrap_or(0);
                pending_tickets[index] = Some((employee, TicketKind::Meeting));
            }

            // Printer dipakai bergantian: antrean naik saat jam cetak,
            // halaman keluar bertahap, kertas/toner berkurang.
            if t % 15 == 0 && t > 0 && floor.printer_status == ServiceStatus::Online {
                floor.printer_queue = floor.printer_queue.saturating_add(
                    1 + (hash64(self.seed ^ u64::from(t) ^ u64::from(floor_no)) % 3) as u32,
                );
            }
            if self.day > 1 && t == 170 + u32::from(floor_no) * 55 {
                floor.printer_status = ServiceStatus::Degraded;
                floor.printer_queue = floor.printer_queue.saturating_add(5);
                let employee = self
                    .customers
                    .iter()
                    .position(|customer| customer.floor == floor_no)
                    .unwrap_or(0);
                pending_tickets[index] = Some((employee, TicketKind::Printer));
            }
            if floor.printer_paper_pct <= 2.0 && floor.printer_status == ServiceStatus::Online {
                floor.printer_status = ServiceStatus::Offline;
                let employee = self
                    .customers
                    .iter()
                    .position(|customer| customer.floor == floor_no)
                    .unwrap_or(0);
                pending_tickets[index] = Some((employee, TicketKind::Printer));
            }
            if floor.printer_status == ServiceStatus::Online
                && !power_down
                && floor.printer_queue > 0
                && t % 2 == 0
            {
                floor.printer_queue -= 1;
                floor.printer_pages_printed = floor.printer_pages_printed.saturating_add(1);
                floor.printer_paper_pct = (floor.printer_paper_pct - 0.4).max(0.0);
                floor.printer_toner_pct = (floor.printer_toner_pct - 0.08).max(0.0);
                self.stats.pages_printed = self.stats.pages_printed.saturating_add(1);
                outcome.pages_printed = outcome.pages_printed.saturating_add(1);
            }
            if floor.wifi_load_pct > 92.0 && t % 60 == 0 && t > 0 {
                let employee = self
                    .customers
                    .iter()
                    .position(|customer| customer.floor == floor_no)
                    .unwrap_or(0);
                pending_tickets[index] = Some((employee, TicketKind::WifiSlow));
            }
        }
        for pending in pending_tickets.into_iter().flatten() {
            self.push_office_ticket(pending.0, pending.1, Some(outcome));
        }

        // Aktivitas karyawan mengikuti rapat/cetak/fault lantai.
        let mut meeting_by_floor = [false; 4];
        for (index, floor) in self.office_state.floors.iter().enumerate().take(4) {
            meeting_by_floor[index] = floor.meeting_active;
        }
        for (index, employee) in self.customers.iter_mut().enumerate() {
            employee.activity =
                if employee.fault.is_some() || employee.status != CustomerStatus::Online {
                    EmployeeActivity::WaitingHelp
                } else if meeting_by_floor
                    .get(employee.tower_index)
                    .copied()
                    .unwrap_or(false)
                    && index % 3 == 0
                {
                    EmployeeActivity::Meeting
                } else if (t / 30 + index as u32) % 7 == 0 {
                    EmployeeActivity::Printing
                } else {
                    EmployeeActivity::Working
                };
        }

        // Tiket teks berkala dari karyawan hidup, jenisnya mengikuti
        // layanan yang sedang dipakai/terganggu.
        if t > 0 && t % 75 == 0 && !self.customers.is_empty() {
            let employee = (hash64(self.seed ^ u64::from(t).wrapping_mul(0x9e37)) as usize)
                % self.customers.len();
            let floor_no = self.customers[employee].floor;
            let floor = self
                .office_state
                .floors
                .iter()
                .find(|floor| floor.floor == floor_no);
            let kind = if floor.is_some_and(|floor| floor.printer_queue >= 6) {
                TicketKind::Printer
            } else if floor.is_some_and(|floor| floor.wifi_load_pct > 85.0) {
                TicketKind::WifiSlow
            } else if self.office_state.email_server.queue > 10 {
                TicketKind::Email
            } else if self.office_state.file_server.load_pct > 88.0 {
                TicketKind::FileServer
            } else {
                TicketKind::General
            };
            self.push_office_ticket(employee, kind, Some(outcome));
        }

        // Tiket menua; yang dibiarkan terlalu lama menurunkan reputasi
        // terbatas, sama seperti komplain pelanggan NOC.
        for ticket in &mut self.office_state.tickets {
            ticket.age_secs = ticket.age_secs.saturating_add(1);
        }
        if self
            .office_state
            .tickets
            .iter()
            .any(|ticket| ticket.age_secs >= 120)
            && t % 60 == 0
            && self.rep_loss_this_shift > -3
        {
            self.rep_loss_this_shift -= 1;
            self.stats.rep_delta -= 1;
            outcome.rep_delta -= 1;
            outcome.messages.push(LiveMessage::ComplaintPenalty);
        }
    }

    fn sync_office_network(&self, network: &mut NetworkState, online: usize, online_ratio: f32) {
        let power_down = self.env.power_source() == PowerSource::Down;
        let meeting_reserve = self
            .office_state
            .floors
            .iter()
            .filter(|floor| floor.meeting_active && floor.meeting_protected_secs > 0)
            .count() as f32
            * 45.0;
        let wifi_load = self
            .office_state
            .floors
            .iter()
            .map(|floor| floor.wifi_load_pct)
            .fold(0.0, f32::max);
        let service_load = self
            .office_state
            .file_server
            .load_pct
            .max(self.office_state.email_server.load_pct);
        for link_id in ["link-internet-router", "link-router-switch"] {
            if let Some(link) = network.link_mut(link_id) {
                link.status = if power_down {
                    LinkStatus::Down
                } else if wifi_load > 90.0 || service_load > 92.0 {
                    LinkStatus::Degraded
                } else {
                    LinkStatus::Up
                };
                link.traffic_mbps =
                    ((link.capacity_mbps as f32) * (0.22 + online_ratio * 0.34) + meeting_reserve)
                        .min(link.capacity_mbps as f32 * 0.97) as u32;
                link.base_latency_ms = 2.0 + wifi_load * 0.08;
            }
        }
        for (link_id, ap_index) in [("link-switch-ap", 0usize), ("link-switch-ap2", 1usize)] {
            if let Some(link) = network.link_mut(link_id) {
                let floor = self.office_state.floors.get(ap_index);
                let ap_down = self
                    .towers
                    .get(ap_index)
                    .is_some_and(|tower| tower.status == TowerStatus::Offline);
                link.status = if power_down || ap_down {
                    LinkStatus::Down
                } else if floor.is_some_and(|floor| floor.wifi_load_pct > 88.0) {
                    LinkStatus::Degraded
                } else {
                    LinkStatus::Up
                };
                link.traffic_mbps = floor
                    .map(|floor| ((link.capacity_mbps as f32) * floor.wifi_load_pct / 100.0) as u32)
                    .unwrap_or(0);
                link.base_latency_ms = floor
                    .map(|floor| 1.0 + floor.wifi_load_pct * 0.06)
                    .unwrap_or(1.0);
            }
        }
        if let Some(link) = network.link_mut("link-switch-server") {
            link.status =
                if power_down || self.office_state.file_server.status == ServiceStatus::Offline {
                    LinkStatus::Down
                } else if self.office_state.file_server.status != ServiceStatus::Online
                    || self.office_state.email_server.status != ServiceStatus::Online
                {
                    LinkStatus::Degraded
                } else {
                    LinkStatus::Up
                };
            link.traffic_mbps = ((link.capacity_mbps as f32) * service_load / 100.0) as u32;
        }
        if let Some(link) = network.link_mut("link-switch-server2") {
            link.status = if power_down {
                LinkStatus::Down
            } else if self.office_state.email_server.status != ServiceStatus::Online {
                LinkStatus::Degraded
            } else {
                LinkStatus::Up
            };
            link.traffic_mbps = ((link.capacity_mbps as f32)
                * self.office_state.email_server.load_pct
                / 100.0) as u32;
        }
        if let Some(link) = network.link_mut("link-switch-printer") {
            let printer_bad = self.office_state.floors.iter().any(|floor| {
                floor.printer_status != ServiceStatus::Online || floor.printer_queue >= 8
            });
            link.status = if power_down {
                LinkStatus::Down
            } else if printer_bad {
                LinkStatus::Degraded
            } else {
                LinkStatus::Up
            };
            let queue: u32 = self
                .office_state
                .floors
                .iter()
                .map(|floor| floor.printer_queue)
                .sum();
            link.traffic_mbps = (queue * 2).min(link.capacity_mbps);
        }
        for link_id in ["link-switch-pc", "link-switch-pc2"] {
            if let Some(link) = network.link_mut(link_id) {
                link.status = if power_down {
                    LinkStatus::Down
                } else if online_ratio < 0.75 {
                    LinkStatus::Degraded
                } else {
                    LinkStatus::Up
                };
                link.traffic_mbps = ((link.capacity_mbps as f32) * online_ratio * 0.45) as u32;
            }
        }
        if let Some(router) = network.node_mut("router-core") {
            router.active_clients = online as u32
                + self
                    .office_state
                    .floors
                    .iter()
                    .map(|floor| floor.wifi_clients)
                    .sum::<u32>();
        }
        if let Some(server) = network.node_mut("dns-local") {
            server.active_clients = online as u32;
        }
        if let Some(ap) = network.node_mut("ap-noc") {
            ap.active_clients = self
                .office_state
                .floors
                .first()
                .map(|floor| floor.wifi_clients)
                .unwrap_or(0);
        }
        if let Some(ap) = network.node_mut("ap-kantor-2") {
            ap.active_clients = self
                .office_state
                .floors
                .get(1)
                .map(|floor| floor.wifi_clients)
                .unwrap_or(0);
        }
        if let Some(printer) = network.node_mut("printer-kantor") {
            printer.active_clients = self
                .office_state
                .floors
                .iter()
                .map(|floor| floor.printer_queue)
                .sum();
        }
    }

    fn sync_network(&mut self, network: &mut NetworkState) {
        let online = self.customers_online();
        let total = self.customers.len().max(1);
        let online_ratio = online as f32 / total as f32;
        let complaints = self.customers_complaint();
        let towers_down = self.towers_down();
        // Tanpa clone tower per tick; hanya tiga nilai Copy yang perlu.
        let main_tower = self
            .towers
            .first()
            .map(|tower| (tower.status, tower.traffic_pct, tower.latency_ms));
        if self.office {
            self.sync_office_network(network, online, online_ratio);
        }
        if let Some(link) = network.link_mut("link-ap-tower")
            && let Some((status, traffic_pct, latency_ms)) = main_tower
        {
            link.status = match status {
                TowerStatus::Offline => LinkStatus::Down,
                TowerStatus::Degraded | TowerStatus::Repairing => LinkStatus::Degraded,
                TowerStatus::Online
                    if self.env.weather == WeatherKind::Storm
                        && self.env.weather_intensity > 0.5 =>
                {
                    LinkStatus::Degraded
                }
                TowerStatus::Online => LinkStatus::Up,
            };
            link.traffic_mbps = ((link.capacity_mbps as f32) * traffic_pct / 100.0) as u32;
            link.base_latency_ms = (latency_ms / 8.0).clamp(1.0, 80.0);
        }
        if let Some(link) = network.link_mut("link-olt-client") {
            let fiber_cut = self
                .customers
                .iter()
                .any(|c| c.olt_index == 0 && c.fault == Some(FaultCause::FiberCut));
            link.attenuation_db = self.base_olt_attenuation_db
                + self.env.fiber_attenuation_bonus_db
                + if fiber_cut { 8.0 } else { 0.0 };
            link.status = if fiber_cut || towers_down == self.towers.len() {
                LinkStatus::Down
            } else if complaints > 0 || link.attenuation_db > 26.0 {
                LinkStatus::Degraded
            } else {
                LinkStatus::Up
            };
            link.traffic_mbps = ((link.capacity_mbps as f32) * (0.15 + online_ratio * 0.55)) as u32;
            link.base_latency_ms = 1.5
                + match self.env.weather {
                    WeatherKind::Storm => 14.0,
                    WeatherKind::Rain => 5.0,
                    _ => 0.0,
                };
        }
        for link_id in ["link-sw-olt", "link-router-sw", "link-bb-router"] {
            if let Some(link) = network.link_mut(link_id) {
                let power_down = self.env.power_source() == PowerSource::Down;
                link.status = if power_down {
                    LinkStatus::Down
                } else if self.env.weather == WeatherKind::Storm || complaints >= 3 {
                    LinkStatus::Degraded
                } else {
                    LinkStatus::Up
                };
                let reroute = match self.env.weather {
                    WeatherKind::Storm => 1.28,
                    WeatherKind::Rain => 1.12,
                    _ => 1.0,
                };
                link.traffic_mbps =
                    ((link.capacity_mbps as f32) * (0.28 + online_ratio * 0.38) * reroute)
                        .min(link.capacity_mbps as f32 * 0.97) as u32;
            }
        }
        if let Some(olt) = network.node_mut("olt-1") {
            olt.active_clients = ((online as u32) * 4).max(online as u32);
        }
        if let Some(router) = network.node_mut("router-core") {
            router.active_clients = (online as u32) * 4;
        }

        let signature = hash64(
            (self.env.weather as u64) << 40
                ^ (self.env.power_source() as u64) << 32
                ^ (towers_down as u64) << 16
                ^ complaints as u64
                ^ (self.office_state.tickets.len() as u64) << 8
                ^ (self.office_state.security_stage as u64) << 4
                ^ self.stats.meeting_drops as u64,
        );
        if signature != self.last_log_signature && self.elapsed_secs > 0 {
            self.last_log_signature = signature;
            network.push_log(
                format!(
                    "{:02}:{:02}",
                    self.elapsed_secs / 60,
                    self.elapsed_secs % 60
                ),
                "live-network",
                if towers_down > 0
                    || self.env.power_source() == PowerSource::Down
                    || self.office_state.security_stage == SecurityStage::Ransomware
                {
                    LogLevel::Error
                } else if complaints > 0
                    || self.env.weather == WeatherKind::Storm
                    || !self.office_state.tickets.is_empty()
                {
                    LogLevel::Warn
                } else {
                    LogLevel::Info
                },
                format!(
                    "weather={} power={:?} online={}/{} down={} complaints={} tickets={} security={:?} meeting_drops={}",
                    self.env.weather.key(),
                    self.env.power_source(),
                    online,
                    total,
                    towers_down,
                    complaints,
                    self.office_state.tickets.len(),
                    self.office_state.security_stage,
                    self.stats.meeting_drops
                ),
            );
        }
    }

    fn tick_second(
        &mut self,
        incident: &ActiveIncident,
        network: &mut NetworkState,
        outcome: &mut LiveOutcome,
    ) {
        self.elapsed_secs = self.elapsed_secs.saturating_add(1);
        self.sync_incident(incident);
        self.update_environment(outcome);
        self.spawn_environment_faults();
        self.complete_repairs(outcome);
        self.update_towers();
        self.update_customers(outcome);
        self.update_office(outcome);
        self.sync_network(network);
        self.revision = self.revision.wrapping_add(1);
    }

    /// Majukan simulasi; perhitungan berat hanya sekali per detik nyata.
    pub fn tick(
        &mut self,
        delta_secs: f32,
        incident: &ActiveIncident,
        network: &mut NetworkState,
    ) -> LiveOutcome {
        let mut outcome = LiveOutcome::default();
        if self.customers.is_empty() || !delta_secs.is_finite() || delta_secs <= 0.0 {
            self.sync_incident(incident);
            return outcome;
        }
        self.accumulator += delta_secs.min(1.0);
        let mut steps = 0;
        // Epsilon kecil: 60 x 1/60 dalam f32 sedikit di bawah 1,0,
        // padahal tepat satu detik frame harus menghasilkan satu tick.
        while self.accumulator >= 0.999_999 && steps < 5 {
            self.accumulator = (self.accumulator - 1.0).max(0.0);
            self.tick_second(incident, network, &mut outcome);
            steps += 1;
        }
        if steps == 5 {
            self.accumulator = 0.0;
        }
        outcome
    }

    pub fn hud_summary(&self, locale: &Locale) -> String {
        if self.office {
            return locale.t_params(
                "live.hud_summary_office",
                &[
                    ("floor", self.office_state.current_floor.to_string()),
                    ("floors", self.office_state.floors.len().to_string()),
                    ("online", self.customers_online().to_string()),
                    ("customers", self.customers.len().to_string()),
                    ("tickets", self.office_state.tickets.len().to_string()),
                    (
                        "meeting",
                        format!("{:.0}", self.office_state.meeting_quality_pct()),
                    ),
                    ("security", locale.t(self.office_state.security_stage.key())),
                ],
            );
        }
        locale.t_params(
            "live.hud_summary",
            &[
                ("weather", locale.t(self.env.weather.key())),
                ("power", locale.t(self.env.power_source().key())),
                ("online", self.customers_online().to_string()),
                ("customers", self.customers.len().to_string()),
                ("towers", self.towers_online().to_string()),
                ("tower_total", self.towers.len().to_string()),
            ],
        )
    }

    pub fn dashboard_text(&self, locale: &Locale) -> String {
        let env_line = locale.t_params(
            "live.dashboard_env",
            &[
                ("weather", locale.t(self.env.weather.key())),
                (
                    "intensity",
                    format!("{:.0}", self.env.weather_intensity * 100.0),
                ),
                ("voltage", self.env.grid_voltage.to_string()),
                ("power", locale.t(self.env.power_source().key())),
                ("ups", format!("{:.0}", self.env.ups_battery_pct)),
                (
                    "genset",
                    locale.t(if self.env.genset_on {
                        "live.on"
                    } else {
                        "live.off"
                    }),
                ),
                ("fuel", format!("{:.0}", self.env.genset_fuel_pct)),
                ("temp", format!("{:.0}", self.env.device_temp_c)),
                (
                    "attenuation",
                    format!("{:.1}", self.env.fiber_attenuation_bonus_db),
                ),
            ],
        );
        let customer_line = locale.t_params(
            if self.office {
                "live.dashboard_customers_office"
            } else {
                "live.dashboard_customers"
            },
            &[
                ("online", self.customers_online().to_string()),
                ("total", self.customers.len().to_string()),
                ("complaint", self.customers_complaint().to_string()),
                ("offline", self.customers_offline().to_string()),
            ],
        );
        let towers = self
            .towers
            .iter()
            .take(6)
            .map(|tower| {
                format!(
                    "{} {} {:.0}dBm {:.0}% {}",
                    tower.name,
                    locale.t(tower.status.key()),
                    tower.signal_dbm,
                    tower.traffic_pct,
                    locale.t(tower.power_source.key())
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let priority = self
            .customers
            .iter()
            .filter(|c| c.status != CustomerStatus::Online)
            .take(4)
            .map(|customer| {
                format!(
                    "{} {} {:.0}dBm {}",
                    customer.name,
                    locale.t(customer.status.key()),
                    customer.signal_dbm,
                    customer
                        .fault
                        .map(|cause| locale.t(cause.key()))
                        .unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let priority = if priority.is_empty() {
            locale.t(if self.office {
                "live.no_priority_office"
            } else {
                "live.no_priority"
            })
        } else {
            priority
        };
        if self.office {
            let floors = self
                .office_state
                .floors
                .iter()
                .map(|floor| {
                    locale.t_params(
                        "live.dashboard_floor",
                        &[
                            ("floor", floor.floor.to_string()),
                            ("clients", floor.wifi_clients.to_string()),
                            ("load", format!("{:.0}", floor.wifi_load_pct)),
                            (
                                "meeting",
                                if floor.meeting_active {
                                    format!(
                                        "{:.0}%{}",
                                        floor.meeting_quality_pct,
                                        if floor.meeting_protected_secs > 0 {
                                            " QoS"
                                        } else {
                                            ""
                                        }
                                    )
                                } else {
                                    "-".to_string()
                                },
                            ),
                            ("drops", floor.meeting_drops.to_string()),
                            ("queue", floor.printer_queue.to_string()),
                            ("printer", locale.t(floor.printer_status.key())),
                            ("paper", format!("{:.0}", floor.printer_paper_pct)),
                        ],
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            let tickets = self
                .office_state
                .tickets
                .iter()
                .take(3)
                .map(|ticket| {
                    let employee = self
                        .customers
                        .get(ticket.employee_index)
                        .map(|customer| customer.name.as_str())
                        .unwrap_or("-");
                    format!(
                        "#{} {} L{} {} {}s",
                        ticket.id,
                        employee,
                        ticket.floor,
                        locale.t(ticket.kind.key()),
                        ticket.age_secs
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            let services = locale.t_params(
                "live.dashboard_services",
                &[
                    ("file", locale.t(self.office_state.file_server.status.key())),
                    (
                        "file_load",
                        format!("{:.0}", self.office_state.file_server.load_pct),
                    ),
                    (
                        "storage",
                        format!("{:.0}", self.office_state.file_server.storage_pct),
                    ),
                    (
                        "email",
                        locale.t(self.office_state.email_server.status.key()),
                    ),
                    (
                        "email_queue",
                        self.office_state.email_server.queue.to_string(),
                    ),
                    ("security", locale.t(self.office_state.security_stage.key())),
                    (
                        "tickets",
                        if tickets.is_empty() {
                            locale.t("live.no_tickets")
                        } else {
                            tickets
                        },
                    ),
                ],
            );
            return format!("{env_line}\n{customer_line}\n{floors}\n{services}\n{priority}");
        }
        format!("{env_line}\n{customer_line}\n{towers}\n{priority}")
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_outcome(
    outcome: LiveOutcome,
    game: &mut ActiveGame,
    incident: &mut ActiveIncident,
    status: &mut NetworkStatus,
    tally: &mut ShiftTally,
    plan: &mut DailyPlan,
    dir: &DataDir,
    toast: &mut Toast,
    locale: &Locale,
) {
    if outcome.rep_delta != 0 {
        game.data.reputation =
            crate::career::reputation::clamp(game.data.reputation + outcome.rep_delta);
        tally.rep_delta += outcome.rep_delta;
    }
    game.data.live_customers_repaired = game
        .data
        .live_customers_repaired
        .saturating_add(outcome.customers_repaired);
    game.data.live_complaints = game.data.live_complaints.saturating_add(outcome.complaints);
    game.data.live_towers_restored = game
        .data
        .live_towers_restored
        .saturating_add(outcome.towers_restored);
    game.data.live_outages_handled = game
        .data
        .live_outages_handled
        .saturating_add(outcome.outages_handled);
    game.data.office_tickets_resolved = game
        .data
        .office_tickets_resolved
        .saturating_add(outcome.office_tickets_resolved);
    game.data.meetings_protected = game
        .data
        .meetings_protected
        .saturating_add(outcome.meetings_protected);
    game.data.meeting_drops = game
        .data
        .meeting_drops
        .saturating_add(outcome.meeting_drops);
    game.data.pages_printed = game
        .data
        .pages_printed
        .saturating_add(outcome.pages_printed);
    game.data.security_contained = game
        .data
        .security_contained
        .saturating_add(outcome.security_contained);

    if outcome.completed_linked_incident.is_some() && incident.is_active() {
        let gained = try_resolve_with_action(
            TaskAction::Dashboard,
            game,
            incident,
            status,
            tally,
            plan,
            dir,
        );
        if gained > 0 {
            toast.show_text(locale.t_params("task.resolved_toast", &[("xp", gained.to_string())]));
            return;
        }
    }
    if let Some(message) = outcome.messages.last() {
        let text = match message {
            LiveMessage::CustomerRepaired(name) => {
                locale.t_params("live.toast_customer_repaired", &[("name", name.clone())])
            }
            LiveMessage::TowerRestored(name) => {
                locale.t_params("live.toast_tower_restored", &[("name", name.clone())])
            }
            LiveMessage::ComplaintPenalty => locale.t("live.toast_complaint_penalty"),
            LiveMessage::GensetStarted => locale.t("live.toast_genset_started"),
            LiveMessage::PowerOutage => locale.t("live.toast_power_outage"),
            LiveMessage::OfficeTicket => locale.t("live.toast_office_ticket"),
            LiveMessage::MeetingDrop => locale.t("live.toast_meeting_drop"),
            LiveMessage::SecurityAlert => locale.t("live.toast_security_alert"),
            LiveMessage::ServiceRecovered => locale.t("live.toast_service_recovered"),
        };
        toast.show_text(text);
    }
    if (outcome.rep_delta != 0
        || outcome.complaints > 0
        || outcome.customers_repaired > 0
        || outcome.towers_restored > 0
        || outcome.outages_handled > 0
        || outcome.office_tickets_resolved > 0
        || outcome.meetings_protected > 0
        || outcome.meeting_drops > 0
        || outcome.pages_printed > 0
        || outcome.security_contained > 0)
        && let Err(err) = game.save(dir)
    {
        warn!("autosave simulasi live gagal: {err}");
    }
}

#[allow(clippy::too_many_arguments)]
pub fn tick_live_network(
    time: Res<Time>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut overlay: ResMut<ActiveOverlay>,
    mut live: ResMut<LiveNetwork>,
    mut incident: ResMut<ActiveIncident>,
    mut network: ResMut<NetworkState>,
    mut status: ResMut<NetworkStatus>,
    mut game: ResMut<ActiveGame>,
    mut tally: ResMut<ShiftTally>,
    mut plan: ResMut<DailyPlan>,
    dir: Res<DataDir>,
    mut toast: ResMut<Toast>,
    locale: Res<Locale>,
) {
    if *state.get() != GameState::Shift || *phase.get() != ShiftPhase::Working {
        return;
    }
    let outcome = live.tick(time.delta_secs(), &incident, &mut network);
    if *status != NetworkStatus::DnsFailure {
        *status = if live.env.power_source() == PowerSource::Down || live.towers_down() > 0 {
            NetworkStatus::Outage
        } else if live.customers_complaint() > 0
            || live
                .towers
                .iter()
                .any(|t| t.status == TowerStatus::Degraded)
            || !live.office_state.tickets.is_empty()
            || matches!(
                live.office_state.security_stage,
                SecurityStage::PhishingReported
                    | SecurityStage::Clicked
                    | SecurityStage::Ransomware
                    | SecurityStage::Isolated
                    | SecurityStage::Restoring
            )
        {
            NetworkStatus::Degraded
        } else {
            NetworkStatus::Healthy
        };
    }
    apply_outcome(
        outcome,
        &mut game,
        &mut incident,
        &mut status,
        &mut tally,
        &mut plan,
        &dir,
        &mut toast,
        &locale,
    );
    if crate::career::reputation::is_fired(game.data.reputation) {
        game.data.fired_count = game.data.fired_count.saturating_add(1);
        let _ = game.save(&dir);
        *overlay = ActiveOverlay::None;
        next_state.set(GameState::Fired);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn handle_live_actions(
    mut pending: ResMut<PendingAction>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    overlay: Res<ActiveOverlay>,
    mut live: ResMut<LiveNetwork>,
    incident: Res<ActiveIncident>,
    mut game: ResMut<ActiveGame>,
    dir: Res<DataDir>,
    mut toast: ResMut<Toast>,
    locale: Res<Locale>,
) {
    let actions = pending.take_where(|action| {
        matches!(
            action,
            UiAction::LiveRepairCustomer
                | UiAction::LiveRepairTower
                | UiAction::LivePowerAction
                | UiAction::LiveOfficeAction
                | UiAction::LiveSecurityAction
                | UiAction::LiveOfficeFloor
        )
    });
    if actions.is_empty()
        || *state.get() != GameState::Shift
        || *phase.get() != ShiftPhase::Working
        || !matches!(*overlay, ActiveOverlay::Map | ActiveOverlay::None)
    {
        return;
    }
    for action in actions {
        let text = match action {
            UiAction::LiveRepairCustomer => match live.start_customer_repair(&incident) {
                RepairStart::Started => locale.t("live.repair_started"),
                RepairStart::NothingToRepair => locale.t("live.nothing_to_repair"),
                RepairStart::BlockedByIncident => locale.t("live.blocked_incident"),
                RepairStart::BlockedByPower => locale.t("live.blocked_power"),
                RepairStart::AlreadyRepairing => locale.t("live.already_repairing"),
            },
            UiAction::LiveRepairTower => match live.start_tower_repair(&incident) {
                RepairStart::Started => locale.t("live.repair_started"),
                RepairStart::NothingToRepair => locale.t("live.nothing_to_repair"),
                RepairStart::BlockedByIncident => locale.t("live.blocked_incident"),
                RepairStart::BlockedByPower => locale.t("live.blocked_power"),
                RepairStart::AlreadyRepairing => locale.t("live.already_repairing"),
            },
            UiAction::LivePowerAction => match live.power_action() {
                PowerAction::GensetStarted => {
                    game.data.live_outages_handled =
                        game.data.live_outages_handled.saturating_add(1);
                    if let Err(err) = game.save(&dir) {
                        warn!("autosave aksi genset gagal: {err}");
                    }
                    locale.t("live.toast_genset_started")
                }
                PowerAction::LoadShed => locale.t("live.load_shed"),
                PowerAction::UpsTested => locale.t("live.ups_tested"),
                PowerAction::NothingToDo => locale.t("live.power_nothing"),
            },
            UiAction::LiveOfficeAction => {
                let before_tickets = live.stats.office_tickets_resolved;
                let result = live.office_action();
                game.data.office_tickets_resolved =
                    game.data.office_tickets_resolved.saturating_add(
                        live.stats
                            .office_tickets_resolved
                            .saturating_sub(before_tickets),
                    );
                if result == OfficeAction::MeetingProtected {
                    game.data.meetings_protected = game.data.meetings_protected.saturating_add(1);
                }
                if result != OfficeAction::NothingToDo
                    && let Err(err) = game.save(&dir)
                {
                    warn!("autosave aksi kantor gagal: {err}");
                }
                locale.t(match result {
                    OfficeAction::MeetingProtected => "live.meeting_protected",
                    OfficeAction::PrinterCleared => "live.printer_cleared",
                    OfficeAction::ServiceRecovering => "live.service_recovering",
                    OfficeAction::WifiOptimized => "live.wifi_optimized",
                    OfficeAction::TicketResolved => "live.ticket_resolved",
                    OfficeAction::NothingToDo => "live.office_nothing",
                })
            }
            UiAction::LiveSecurityAction => {
                let before = live.stats.security_contained;
                let result = live.security_action();
                game.data.security_contained = game
                    .data
                    .security_contained
                    .saturating_add(live.stats.security_contained.saturating_sub(before));
                if result != SecurityAction::NothingToDo
                    && let Err(err) = game.save(&dir)
                {
                    warn!("autosave aksi keamanan gagal: {err}");
                }
                locale.t(match result {
                    SecurityAction::PhishingContained => "live.phishing_contained",
                    SecurityAction::EndpointIsolated => "live.endpoint_isolated",
                    SecurityAction::RestoreStarted => "live.restore_started",
                    SecurityAction::AwarenessTraining => "live.awareness_training",
                    SecurityAction::NothingToDo => "live.security_nothing",
                })
            }
            UiAction::LiveOfficeFloor => {
                let floor = live.cycle_office_floor();
                locale.t_params("live.floor_now", &[("floor", floor.to_string())])
            }
            _ => continue,
        };
        toast.show_text(text);
    }
}

pub struct LiveNetworkPlugin;

impl Plugin for LiveNetworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LiveNetwork>()
            .init_resource::<PendingAction>()
            .init_resource::<Toast>()
            .add_systems(Update, (handle_live_actions, tick_live_network).chain());
    }
}
