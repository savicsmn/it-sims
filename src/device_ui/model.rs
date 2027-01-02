//! Model aplikasi manajemen perangkat per merek plesetan.
//!
//! Isi dan fungsi setara aplikasi sungguhan (WinBox, Omada, OLT
//! manager) tetapi nama/tampilan plesetan aman merek. Semua field
//! config bebas dinilai logika simulasi `network/`, bukan template;
//! kesalahan dikembalikan sebagai pesan mentor yang bisa dijelaskan.

use std::net::Ipv4Addr;
use std::str::FromStr;

use bevy::prelude::Resource;

use crate::network::model::{Ipv4Cidr, RouterConfig};
use crate::network::simulate::simulate_client;
use crate::network::validate::validate_router_form;

/// Aplikasi manajemen perangkat yang bisa dibuka.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceApp {
    MakroBox,
    TepiOmada,
    WahweiOlt,
    ZetiaOlt,
    FokusHisOlt,
    EsGeKuOlt,
}

impl DeviceApp {
    pub const ALL: [DeviceApp; 6] = [
        Self::MakroBox,
        Self::TepiOmada,
        Self::WahweiOlt,
        Self::ZetiaOlt,
        Self::FokusHisOlt,
        Self::EsGeKuOlt,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::MakroBox => "MakroBox - MakroTrik",
            Self::TepiOmada => "TepiOmada - TepiLink",
            Self::WahweiOlt => "Wahwei OLT Manager",
            Self::ZetiaOlt => "Zetia OLT Manager",
            Self::FokusHisOlt => "FokusHis OLT Web",
            Self::EsGeKuOlt => "EsGeKu OLT Web",
        }
    }

    /// Menu kiri aplikasi, setara aplikasi aslinya.
    pub fn menus(self) -> &'static [&'static str] {
        match self {
            // Sidebar WinBox 4: menu utama + sub-menu IP/System.
            Self::MakroBox => &[
                "Quick Set",
                "WiFi",
                "Interfaces",
                "WireGuard",
                "Bridge",
                "PPP",
                "Switch",
                "Mesh",
                "IP > Addresses",
                "IP > DHCP Server",
                "IP > DHCP Client",
                "IP > DNS",
                "IP > Firewall",
                "IP > Routes",
                "IPv6",
                "MPLS",
                "Routing",
                "System > Identity",
                "System > Resources",
                "Queues",
                "Dot1X",
                "Files",
                "Log",
                "New Terminal",
            ],
            // Navigasi kiri Omada Controller: Dashboard, Statistics,
            // Map, Devices, Clients, Insight, Log, Settings.
            Self::TepiOmada => &[
                "Dashboard",
                "Statistics",
                "Map",
                "Devices",
                "Clients",
                "Insight",
                "Log",
                "Settings > Wired Networks",
                "Settings > Wireless Networks",
                "Settings > Profiles",
            ],
            // iMaster NCE: Home, Monitor (topology/NE/alarm/
            // performance), Configuration PON/ONT, System.
            Self::WahweiOlt => &[
                "Home",
                "Monitor > Topology",
                "Monitor > NE List",
                "Monitor > Current Alarms",
                "Monitor > Performance",
                "Configuration > PON Port",
                "Configuration > ONT List",
                "Configuration > Service Profile",
                "System",
            ],
            // NetNumen: Topology, Resource, Fault, Performance,
            // Configuration, System (NE tree + alarm table).
            Self::ZetiaOlt => &[
                "Topology",
                "Resource > NE List",
                "Fault > Current Alarm",
                "Fault > History Alarm",
                "Performance",
                "Configuration > PON/ONU",
                "Configuration > VLAN",
                "System",
            ],
            // Web OLT Hisfokus: pohon menu System/OLT/ONU/Profile.
            Self::FokusHisOlt => &[
                "System Info",
                "OLT Configuration > VLAN",
                "OLT Configuration > PON",
                "ONU Configuration > ONU List",
                "Profile > DBA Profile",
                "Profile > ONU Profile",
                "System > Save/Reboot",
            ],
            // Web GUI HSGQ: dashboard ringkas + menu ONU/PON/VLAN.
            Self::EsGeKuOlt => &[
                "Dashboard",
                "ONU",
                "PON",
                "VLAN",
                "DBA Profile",
                "Optical",
                "System",
            ],
        }
    }

    pub fn is_olt(self) -> bool {
        !matches!(self, Self::MakroBox | Self::TepiOmada)
    }
}

/// Field config bebas yang bisa diedit di aplikasi perangkat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceField {
    Identity,
    LanCidr,
    Gateway,
    Dns,
    DhcpPool,
    Vlan,
    Ssid,
    PppoeUser,
    QueueLimit,
    OntSerial,
    ServiceProfile,
    Terminal,
}

impl DeviceField {
    pub fn label(self) -> &'static str {
        match self {
            Self::Identity => "Identity",
            Self::LanCidr => "LAN IP / Prefix",
            Self::Gateway => "Gateway",
            Self::Dns => "DNS Server",
            Self::DhcpPool => "DHCP Pool",
            Self::Vlan => "VLAN ID",
            Self::Ssid => "SSID",
            Self::PppoeUser => "PPPoE User",
            Self::QueueLimit => "Queue Limit (Mbps)",
            Self::OntSerial => "ONT Serial",
            Self::ServiceProfile => "Service/DBA Profile",
            Self::Terminal => "Terminal",
        }
    }
}

/// State aplikasi perangkat yang sedang terbuka.
#[derive(Resource, Debug, Clone)]
pub struct DeviceManager {
    pub app: DeviceApp,
    pub menu: usize,
    pub focus: DeviceField,
    pub identity: String,
    pub lan_cidr: String,
    pub gateway: String,
    pub dns: String,
    pub dhcp_pool: String,
    pub vlan: String,
    pub ssid: String,
    pub pppoe_user: String,
    pub queue_limit: String,
    pub ont_serial: String,
    pub service_profile: String,
    pub terminal_input: String,
    pub terminal_output: Vec<String>,
    pub message: String,
    pub applied: bool,
}

impl Default for DeviceManager {
    fn default() -> Self {
        let router = RouterConfig::healthy();
        Self {
            app: DeviceApp::MakroBox,
            menu: 0,
            focus: DeviceField::LanCidr,
            identity: "NOC-Core-1".to_string(),
            lan_cidr: router.lan.to_string(),
            gateway: router.gateway.to_string(),
            dns: router.dns.to_string(),
            dhcp_pool: "10.77.3.100-10.77.3.200".to_string(),
            vlan: "100".to_string(),
            ssid: "IT-SIMS-WiFi".to_string(),
            pppoe_user: "noc@isp".to_string(),
            queue_limit: "100".to_string(),
            ont_serial: "ZXONT-F663-001".to_string(),
            service_profile: "HSI-100M".to_string(),
            terminal_input: String::new(),
            terminal_output: vec![
                "MakroBox terminal - ketik perintah gaya RouterOS, mis. /ip address print"
                    .to_string(),
            ],
            message: String::new(),
            applied: false,
        }
    }
}

impl DeviceManager {
    pub fn open_app(&mut self, app: DeviceApp) {
        self.app = app;
        self.menu = 0;
        self.applied = false;
        self.message.clear();
    }

    pub fn field_mut(&mut self, field: DeviceField) -> &mut String {
        match field {
            DeviceField::Identity => &mut self.identity,
            DeviceField::LanCidr => &mut self.lan_cidr,
            DeviceField::Gateway => &mut self.gateway,
            DeviceField::Dns => &mut self.dns,
            DeviceField::DhcpPool => &mut self.dhcp_pool,
            DeviceField::Vlan => &mut self.vlan,
            DeviceField::Ssid => &mut self.ssid,
            DeviceField::PppoeUser => &mut self.pppoe_user,
            DeviceField::QueueLimit => &mut self.queue_limit,
            DeviceField::OntSerial => &mut self.ont_serial,
            DeviceField::ServiceProfile => &mut self.service_profile,
            DeviceField::Terminal => &mut self.terminal_input,
        }
    }

    pub fn field_value(&self, field: DeviceField) -> &str {
        match field {
            DeviceField::Identity => &self.identity,
            DeviceField::LanCidr => &self.lan_cidr,
            DeviceField::Gateway => &self.gateway,
            DeviceField::Dns => &self.dns,
            DeviceField::DhcpPool => &self.dhcp_pool,
            DeviceField::Vlan => &self.vlan,
            DeviceField::Ssid => &self.ssid,
            DeviceField::PppoeUser => &self.pppoe_user,
            DeviceField::QueueLimit => &self.queue_limit,
            DeviceField::OntSerial => &self.ont_serial,
            DeviceField::ServiceProfile => &self.service_profile,
            DeviceField::Terminal => &self.terminal_input,
        }
    }

    /// Baris isi menu aktif: tabel setara aplikasi asli.
    pub fn menu_rows(&self) -> Vec<String> {
        let menu = self.app.menus().get(self.menu).copied().unwrap_or("");
        match (self.app, menu) {
            (DeviceApp::MakroBox, "Interfaces") => vec![
                "ether1|Ethernet|1500|0 bps|3.3 kbps".into(),
                "ether2|Ethernet|1500|512 bps|0 bps".into(),
                "bridge1|Bridge|1500|89.9 kbps|3.7 kbps".into(),
                "wlan1|WiFi|1500|0 bps|0 bps".into(),
                "pppoe-out1|PPPoE|1492|1.2 Mbps|8.4 Mbps".into(),
            ],
            (DeviceApp::MakroBox, "Bridge") => vec![format!(
                "bridge1 ports: ether2, wlan1  vlan-filtering=yes vlan={}",
                self.vlan
            )],
            (DeviceApp::MakroBox, "IP > Addresses") => vec![
                format!("{}  interface=bridge1  network LAN", self.lan_cidr),
                "100.64.0.2/30  interface=pppoe-out1".into(),
            ],
            (DeviceApp::MakroBox, "IP > DHCP Server") => vec![
                format!("dhcp1 interface=bridge1 pool={} lease=1d", self.dhcp_pool),
                format!("gateway={} dns={}", self.gateway, self.dns),
            ],
            (DeviceApp::MakroBox, "IP > DHCP Client") => {
                vec!["ether1 status=bound address=100.64.0.2/30".into()]
            }
            (DeviceApp::MakroBox, "IP > DNS") => vec![
                format!("servers={} allow-remote-requests=yes", self.dns),
                "cache-size=2048KiB".into(),
            ],
            (DeviceApp::MakroBox, "IP > Firewall") => vec![
                "0 input accept established,related".into(),
                "1 input drop invalid".into(),
                "2 forward accept LAN -> WAN".into(),
            ],
            (DeviceApp::MakroBox, "IP > Firewall NAT") => {
                vec!["0 srcnat masquerade out-interface=pppoe-out1".into()]
            }
            (DeviceApp::MakroBox, "IP > Routes") => vec![
                format!("0.0.0.0/0 gateway={} distance=1", self.gateway),
                format!("{} bridge1 reachable", self.lan_cidr),
            ],
            (DeviceApp::MakroBox, "Queues") => vec![format!(
                "queue1 target=bridge1 max-limit={}M/{}M",
                self.queue_limit, self.queue_limit
            )],
            (DeviceApp::MakroBox, "WiFi") => vec![format!(
                "wlan1 ssid={} band=5ghz-ax channel=auto security=wpa3",
                self.ssid
            )],
            (DeviceApp::MakroBox, "PPP") => vec![format!(
                "pppoe-out1 user={} status=connected uptime=3d",
                self.pppoe_user
            )],
            (DeviceApp::MakroBox, "System > Identity") => {
                vec![format!("identity: {}", self.identity)]
            }
            (DeviceApp::MakroBox, "System > Resources") => vec![
                "cpu-load=12% free-memory=412MiB uptime=3d04h".into(),
                "version=MakroOS 7.x (plesetan edukasi)".into(),
            ],
            (DeviceApp::MakroBox, "Log") => vec![
                "dhcp1 assigned 10.77.3.101 to AA:BB:CC:01".into(),
                "pppoe-out1 connected".into(),
                "wireless client connected".into(),
            ],
            (DeviceApp::TepiOmada, "Dashboard") => vec![
                "Gateway online, 2 switch, 4 AP, 38 client".into(),
                format!("LAN {}  VLAN {}", self.lan_cidr, self.vlan),
            ],
            (DeviceApp::TepiOmada, "Devices") => vec![
                "TepiLink Gateway ER-720  connected".into(),
                "TepiLink Switch SG108    connected".into(),
                "TepiLink AP EAP-650      connected".into(),
            ],
            (DeviceApp::TepiOmada, "Clients") => vec![
                "Laptop-NOC  10.77.3.101  wired".into(),
                format!("HP-Staf     10.77.3.102  {}", self.ssid),
            ],
            (DeviceApp::TepiOmada, "Settings > Wired Networks") => vec![format!(
                "LAN interface {} dhcp pool {}",
                self.lan_cidr, self.dhcp_pool
            )],
            (DeviceApp::TepiOmada, "Statistics") => vec![format!(
                "WAN PPPoE user={} gateway={}",
                self.pppoe_user, self.gateway
            )],
            (DeviceApp::TepiOmada, "Settings > Wireless Networks") => {
                vec![format!("SSID {}  WPA3  VLAN {}", self.ssid, self.vlan)]
            }
            (DeviceApp::TepiOmada, "Settings > Profiles") => {
                vec![format!("VLAN {} LAN  tagged switch/AP", self.vlan)]
            }
            (_, "PON Port") | (_, "PON") => vec![
                "PON 0/1/1  online  ONT 24/64  splitter 1:8".into(),
                "PON 0/1/2  online  ONT 18/64  splitter 1:16".into(),
            ],
            (_, "ONT List") | (_, "ONU") => vec![
                format!(
                    "{}  online  profile={}",
                    self.ont_serial, self.service_profile
                ),
                "ZXONT-F663-002  online  profile=HSI-50M".into(),
                "ZXONT-F663-003  offline LOS".into(),
            ],
            (_, "ONT Status") => vec![format!(
                "{} status=online uptime=5d vlan={}",
                self.ont_serial, self.vlan
            )],
            (_, "Redaman / Optical") | (_, "Optical") => vec![
                "ONT Rx -19.5 dBm  Tx 2.1 dBm  budget PON 28 dB".into(),
                "splitter 1:8 insertion loss 10.5 dB".into(),
            ],
            (_, "VLAN") => vec![format!(
                "service VLAN {}  gemport 1  profile {}",
                self.vlan, self.service_profile
            )],
            (_, "Service Profile") | (_, "DBA Profile") => vec![format!(
                "profile {}  assured 20M max {}M",
                self.service_profile, self.queue_limit
            )],
            (_, "Dashboard") => vec![
                "OLT online, 2 PON port, 42 ONT online, 1 LOS".into(),
                format!("VLAN {}  profile {}", self.vlan, self.service_profile),
            ],
            (_, "Log") => vec![
                "ONT registered on PON 0/1/1".into(),
                "LOS alarm PON 0/1/2 ONT 003".into(),
            ],
            _ if menu.contains("Topology") || menu == "Map" => vec![
                "OLT-Core-1 -- splitter 1:8 -- ONT pelanggan".into(),
                "Gateway -- Switch -- AP -- Client".into(),
            ],
            _ if menu.contains("Alarm") => vec![
                "Major  LOS PON 0/1/2 ONT 003  belum diakui".into(),
                "Minor  Optical power low ONT 002".into(),
                "Warning  CPU OLT 62%".into(),
            ],
            _ if menu.contains("Performance") || menu == "Statistics" => vec![
                "CPU 34%  Memory 58%  Uplink 412 Mbps".into(),
                "PON 0/1/1 Tx 8.4 Mbps Rx 1.2 Mbps".into(),
            ],
            _ if menu.contains("NE List") => vec![
                "OLT-Core-1  Wahwei MA5604T  online".into(),
                "OLT-Core-2  Zetia ZX-OLT  online".into(),
            ],
            _ if menu.contains("ONU") || menu.contains("ONT") => vec![
                format!(
                    "{}  online  profile={}",
                    self.ont_serial, self.service_profile
                ),
                "ZXONT-F663-002  online  Rx -21.0 dBm".into(),
                "ZXONT-F663-003  offline LOS".into(),
            ],
            _ if menu.contains("PON") => vec![
                "PON 0/1/1  online  ONT 24/64  splitter 1:8".into(),
                "PON 0/1/2  online  ONT 18/64  splitter 1:16".into(),
            ],
            _ if menu.contains("VLAN") => vec![format!(
                "service VLAN {}  gemport 1  profile {}",
                self.vlan, self.service_profile
            )],
            _ if menu.contains("Profile") => vec![format!(
                "profile {}  assured 20M max {}M",
                self.service_profile, self.queue_limit
            )],
            _ => vec![format!("{menu}: {}", self.identity)],
        }
    }

    /// Validasi semua field bebas. Ok = config logis menurut simulasi.
    /// Err = daftar penjelasan mentor.
    pub fn validate(&self) -> Result<RouterConfig, Vec<String>> {
        let mut errors = Vec::new();
        let router = match validate_router_form(&self.lan_cidr, &self.dns) {
            Ok(config) => Some(config),
            Err(issues) => {
                // DNS publik bebas (8.8.8.8, 1.1.1.1, dst) diterima:
                // simulasi inti hanya mengenal DNS fiktifnya, tetapi
                // aplikasi perangkat menilai logika rute publik.
                let public_dns = Ipv4Addr::from_str(self.dns.trim())
                    .map(|ip| !ip.is_private() && !ip.is_loopback())
                    .unwrap_or(false);
                let issues: Vec<_> = issues
                    .into_iter()
                    .filter(|issue| !(public_dns && issue.field == "dns"))
                    .collect();
                if issues.is_empty()
                    && let Ok(lan) = Ipv4Cidr::from_str(self.lan_cidr.trim())
                {
                    Some(RouterConfig {
                        lan,
                        gateway: Ipv4Addr::from_str(self.gateway.trim())
                            .unwrap_or(Ipv4Addr::new(10, 77, 0, 1)),
                        dns: Ipv4Addr::from_str(self.dns.trim())
                            .unwrap_or(Ipv4Addr::new(8, 8, 8, 8)),
                    })
                } else {
                    for issue in &issues {
                        errors.push(format!(
                        "Mentor: field {} bermasalah ({:?}). Periksa IP/subnet/DNS, gateway harus bisa menjangkau DNS.",
                        issue.field, issue.code
                    ));
                    }
                    None
                }
            }
        };
        if Ipv4Addr::from_str(self.gateway.trim()).is_err() {
            errors.push("Mentor: gateway bukan alamat IPv4 valid.".into());
        }
        // DHCP pool harus di dalam subnet LAN dan tidak menabrak IP router.
        if let Ok(lan) = Ipv4Cidr::from_str(self.lan_cidr.trim()) {
            let parts: Vec<&str> = self.dhcp_pool.split('-').collect();
            let pool_ok = parts.len() == 2
                && parts.iter().all(|p| {
                    Ipv4Addr::from_str(p.trim())
                        .map(|ip| lan.contains(ip) && ip != lan.addr())
                        .unwrap_or(false)
                });
            if !pool_ok {
                errors.push(
                    "Mentor: DHCP pool harus di dalam subnet LAN dan tidak memakai IP router."
                        .into(),
                );
            }
        }
        match self.vlan.trim().parse::<u32>() {
            Ok(v) if (1..=4094).contains(&v) => {}
            _ => errors.push("Mentor: VLAN ID harus 1 sampai 4094.".into()),
        }
        if self.ssid.trim().is_empty() || self.ssid.chars().count() > 32 {
            errors.push("Mentor: SSID wajib 1 sampai 32 karakter.".into());
        }
        match self.queue_limit.trim().parse::<u32>() {
            Ok(v) if v > 0 && v <= 10_000 => {}
            _ => errors.push("Mentor: queue limit harus 1 sampai 10000 Mbps.".into()),
        }
        if self.identity.trim().is_empty() {
            errors.push("Mentor: identity perangkat tidak boleh kosong.".into());
        }
        match (errors.is_empty(), router) {
            (true, Some(mut config)) => {
                config.gateway = Ipv4Addr::from_str(self.gateway.trim()).unwrap_or(config.gateway);
                Ok(config)
            }
            _ => {
                if errors.is_empty() {
                    errors.push("Mentor: konfigurasi router belum valid.".into());
                }
                Err(errors)
            }
        }
    }

    /// Terapkan config: validasi simulasi, simpan pesan mentor.
    pub fn apply(&mut self) -> bool {
        match self.validate() {
            Ok(config) => {
                let sim = simulate_client(&config);
                // DNS publik bebas dijangkau lewat gateway hulu.
                let public_dns = !config.dns.is_private() && !config.dns.is_loopback();
                self.applied = sim.web_ok || (public_dns && sim.ping_gateway_ok);
                self.message = if self.applied {
                    "Config diterapkan. Simulasi klien: ping gateway OK, DNS OK, web OK."
                        .to_string()
                } else {
                    "Config tersimpan tetapi simulasi klien belum sehat. Periksa gateway/DNS."
                        .to_string()
                };
                self.applied
            }
            Err(errors) => {
                self.applied = false;
                self.message = errors.join("\n");
                false
            }
        }
    }

    /// Terminal gaya RouterOS: perintah print/set/add/ping dinilai
    /// dari state dan simulasi yang sama.
    pub fn run_terminal(&mut self, command: &str) -> String {
        let cmd = command.trim().to_string();
        let lower = cmd.to_lowercase();
        let output = if lower.starts_with("/ip address print") {
            format!("0 {} interface=bridge1", self.lan_cidr)
        } else if lower.starts_with("/ip dhcp-server print") {
            format!("0 dhcp1 interface=bridge1 pool={}", self.dhcp_pool)
        } else if lower.starts_with("/ip dns print") {
            format!("servers: {}", self.dns)
        } else if lower.starts_with("/ip route print") {
            format!("0.0.0.0/0 gateway {}", self.gateway)
        } else if lower.starts_with("/interface print") {
            "ether1 WAN running, ether2 LAN running, bridge1 running, wlan1 running".to_string()
        } else if lower.starts_with("/system identity print") {
            format!("name: {}", self.identity)
        } else if lower.starts_with("/log print") {
            "dhcp assigned, pppoe connected, wireless client connected".to_string()
        } else if let Some(rest) = lower.strip_prefix("/ip dns set") {
            match rest.split("servers=").nth(1) {
                Some(value) => {
                    self.dns = value.trim().to_string();
                    if self.apply() {
                        format!("DNS diubah ke {}", self.dns)
                    } else {
                        self.message.clone()
                    }
                }
                None => "Mentor: pakai /ip dns set servers=<ip>".to_string(),
            }
        } else if let Some(rest) = lower.strip_prefix("/ip address add") {
            match rest.split("address=").nth(1) {
                Some(value) => {
                    self.lan_cidr = value
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .to_string();
                    if self.apply() {
                        format!("Alamat {} ditambahkan ke bridge1", self.lan_cidr)
                    } else {
                        self.message.clone()
                    }
                }
                None => "Mentor: pakai /ip address add address=<ip/prefix> interface=bridge1"
                    .to_string(),
            }
        } else if let Some(rest) = lower.strip_prefix("/system identity set") {
            match cmd.to_lowercase().split("name=").nth(1) {
                Some(_) => {
                    self.identity = cmd
                        .split_once('=')
                        .map(|(_, v)| v.trim().to_string())
                        .unwrap_or_default();
                    let _ = rest;
                    format!("Identity diubah ke {}", self.identity)
                }
                None => "Mentor: pakai /system identity set name=<nama>".to_string(),
            }
        } else if let Some(rest) = lower.strip_prefix("/ping") {
            let target = rest.trim();
            match self.validate() {
                Ok(config) => {
                    let sim = simulate_client(&config);
                    if sim.ping_gateway_ok {
                        format!("ping {target}: reply time=1ms ttl=64")
                    } else {
                        format!("ping {target}: timeout, periksa gateway/routing")
                    }
                }
                Err(errors) => errors.join("\n"),
            }
        } else if lower.is_empty() {
            String::new()
        } else {
            "Mentor: perintah belum dikenal. Coba /ip address print, /ip dns print, /ping 8.8.8.8"
                .to_string()
        };
        if !cmd.is_empty() {
            self.terminal_output.push(format!("> {cmd}"));
            if !output.is_empty() {
                self.terminal_output.push(output.clone());
            }
            if self.terminal_output.len() > 30 {
                self.terminal_output
                    .drain(0..self.terminal_output.len() - 30);
            }
        }
        output
    }
}
