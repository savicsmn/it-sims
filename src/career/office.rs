//! Jalur IT kantor (Milestone 6, PRD Bagian 1/7/18): jabatan sejajar NOC,
//! tiga perusahaan kantor beda skala, topologi kantor sehat, tiket karyawan
//! sebagai teks (tanpa NPC). Memakai mesin yang sama dengan NOC: generator
//! task ter-seed, validasi config bebas, XP lama-sulit, ujian promosi,
//! pindah perusahaan, dan anggaran Kepala.
//!
//! Aturan NOC tidak berubah: router di kantor adalah router tepi ruang
//! server kantor, bukan router pelanggan; tidak ada ONT/splitter di kantor.

use std::net::Ipv4Addr;

use super::company::CompanyDef;
use crate::incidents::definitions::IncidentDefinition;
use crate::incidents::generator::TaskVariables;
use crate::network::model::{
    ApConfig, DhcpPool, INTRANET_HOST, INTRANET_IP, InterfaceConfig, Ipv4Cidr, LOCAL_DNS,
    LinkMedia, LinkStatus, NetworkLink, NetworkNode, NetworkState, NodeCapacity, NodeKind,
    PUBLIC_DNS, PortMode, QosClass, StaticRoute, UPSTREAM_GATEWAY,
};
use crate::save::model::CareerPath;

/// Urutan jabatan IT kantor dari terendah ke tertinggi (sejajar NOC).
pub const OFFICE_RANKS: [&str; 4] = [
    "junior_office",
    "engineer_office",
    "senior_office",
    "kepala_office",
];

/// Perusahaan awal karakter jalur kantor.
pub const DEFAULT_OFFICE_COMPANY: &str = "kantor_kecil";

pub fn is_office_rank(rank: &str) -> bool {
    OFFICE_RANKS.contains(&rank)
}

pub fn is_office_company(company: &str) -> bool {
    OFFICE_COMPANIES.iter().any(|c| c.id == company)
}

/// Jalur karier dari ID jabatan; jabatan tak dikenal dianggap NOC (default lama).
pub fn path_of_rank(rank: &str) -> CareerPath {
    if is_office_rank(rank) {
        CareerPath::OfficeIt
    } else {
        CareerPath::Noc
    }
}

/// Tiga perusahaan kantor fiktif beda skala (nama generik PRD Bagian 20).
/// Field `CompanyDef` dipakai ulang: `towers` = lantai/ruang kerja,
/// `olt_count` = jumlah server, `splitter_ratio` = 0 (tidak ada PON di
/// kantor), `olt_model` = model server ruang server.
pub const OFFICE_COMPANIES: [CompanyDef; 3] = [
    CompanyDef {
        id: "kantor_kecil",
        scale: "small",
        towers: 1,
        olt_count: 1,
        splitter_ratio: 0,
        dominant_brand: "MakroTrik",
        router_model: "MakroTrik hAP ac3",
        switch_model: "MakroTrik CRS327-24G",
        olt_model: "RackPro RP-SV2U",
        salary_permille: 1000,
        budget_per_shift: 1_500_000,
        backbone_mbps: 500,
        vlan_base: 110,
        redundant_backbone: false,
        device_ids: &[
            "router-kantor",
            "switch-kantor",
            "ap-kantor",
            "server-rackmount",
            "laptop-config",
            "cable-tester",
        ],
    },
    CompanyDef {
        id: "kantor_menengah",
        scale: "medium",
        towers: 2,
        olt_count: 2,
        splitter_ratio: 0,
        dominant_brand: "DeLinka",
        router_model: "DeLinka DL-R1750",
        switch_model: "NetRoda NR-GS16P",
        olt_model: "RackPro RP-SV2U",
        salary_permille: 1200,
        budget_per_shift: 4_000_000,
        backbone_mbps: 1_000,
        vlan_base: 210,
        redundant_backbone: false,
        device_ids: &[
            "router-smb",
            "switch-smb",
            "ap-smb",
            "server-rackmount",
            "ups-rackmount",
            "patch-panel",
        ],
    },
    CompanyDef {
        id: "kantor_besar",
        scale: "large",
        towers: 4,
        olt_count: 3,
        splitter_ratio: 0,
        dominant_brand: "Siska",
        router_model: "Siska XR9000",
        switch_model: "Siska Katalis 48G",
        olt_model: "RackPro RP-SV2U",
        salary_permille: 1500,
        budget_per_shift: 9_000_000,
        backbone_mbps: 2_500,
        vlan_base: 310,
        redundant_backbone: true,
        device_ids: &[
            "router-enterprise",
            "switch-enterprise",
            "ap-enterprise",
            "ap-enterprise-aroeba",
            "server-rackmount",
            "ups-tower",
        ],
    },
];

pub fn office_companies() -> &'static [CompanyDef] {
    &OFFICE_COMPANIES
}

pub fn office_company_by_id(id: &str) -> Option<&'static CompanyDef> {
    OFFICE_COMPANIES.iter().find(|c| c.id == id)
}

/// Satu tiket karyawan sebagai teks (tanpa NPC): judul + isi dari i18n
/// definisi insiden, pengirim dari variabel task ter-seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmployeeTicket {
    pub definition_id: String,
    pub title_key: String,
    pub summary_key: String,
    /// Nama pengirim tiket fiktif, mis. `Karyawan-03`.
    pub sender: String,
    /// Ruangan asal tiket, mis. `Ruang Kerja 2`.
    pub room: String,
}

pub fn employee_ticket(def: &IncidentDefinition, variables: &TaskVariables) -> EmployeeTicket {
    EmployeeTicket {
        definition_id: def.id.clone(),
        title_key: def.title_key(),
        summary_key: def.summary_key(),
        sender: variables.customer.clone(),
        room: variables.tower.clone(),
    }
}

fn cidr(a: u8, b: u8, c: u8, d: u8, prefix: u8) -> Ipv4Cidr {
    Ipv4Cidr::new(Ipv4Addr::new(a, b, c, d), prefix).expect("konstanta IP valid")
}

#[allow(clippy::too_many_arguments)]
fn link(
    id: &str,
    from: &str,
    from_iface: &str,
    to: &str,
    to_iface: &str,
    media: LinkMedia,
    capacity_mbps: u32,
    traffic_mbps: u32,
) -> NetworkLink {
    NetworkLink {
        id: id.to_string(),
        from: from.to_string(),
        from_iface: from_iface.to_string(),
        to: to.to_string(),
        to_iface: to_iface.to_string(),
        media,
        capacity_mbps,
        traffic_mbps,
        status: LinkStatus::Up,
        attenuation_db: 0.0,
        channel: None,
        base_latency_ms: 1.0,
    }
}

/// Topologi kantor sehat untuk perusahaan kantor tertentu. ID node inti
/// (`router-core`, `switch-core`, `dns-local`, `client-1`) sengaja sama
/// dengan NOC agar form config bebas, terminal, peta, dan dashboard yang
/// sama bekerja tanpa cabang khusus. Subnet LAN `10.77.3.0/24` sama dengan
/// `RouterConfig` agar sinkronisasi config M1 tetap logis; VLAN, model
/// alat, kapasitas, dan jumlah node mengikuti skala perusahaan.
pub fn office_topology(company_id: &str) -> NetworkState {
    let company = office_company_by_id(company_id).unwrap_or(&OFFICE_COMPANIES[0]);
    let vlan = company.vlan_base;
    let mut state = NetworkState::empty();

    let mut internet = NetworkNode::new("internet", "INTERNET", NodeKind::Internet);
    internet.device_model = "ISP-CORE".into();
    internet.pos_x = 0.08;
    internet.pos_y = 0.25;
    internet.capacity = NodeCapacity {
        max_clients: 100_000,
        max_ports: 1024,
        max_throughput_mbps: 100_000,
    };
    internet
        .dns_records
        .insert(INTRANET_HOST.into(), INTRANET_IP);
    internet
        .dns_records
        .insert("portal.sims".into(), Ipv4Addr::new(198, 51, 100, 10));
    internet.interfaces.push(
        InterfaceConfig::new("uplink0")
            .with_ip(Ipv4Cidr::new(PUBLIC_DNS, 24).expect("valid"))
            .with_vlan(1),
    );
    // Gateway hulu ISP yang ditunjuk WAN router kantor.
    internet.interfaces.push(
        InterfaceConfig::new("uplink1")
            .with_ip(Ipv4Cidr::new(UPSTREAM_GATEWAY, 24).expect("valid"))
            .with_vlan(1),
    );
    state.nodes.push(internet);

    // Router tepi kantor di ruang server kecil (bukan router pelanggan).
    let mut router = NetworkNode::new("router-core", "Router Kantor", NodeKind::Router);
    router.device_model = company.router_model.to_string();
    router.pos_x = 0.30;
    router.pos_y = 0.35;
    router.active_clients = match company.scale {
        "large" => 180,
        "medium" => 80,
        _ => 25,
    };
    router.capacity = NodeCapacity {
        max_clients: 512,
        max_ports: 24,
        max_throughput_mbps: company.backbone_mbps.max(1_000),
    };
    let mut wan = InterfaceConfig::new("ether1-wan")
        .with_ip(cidr(100, 64, 0, 2, 24))
        .with_gateway(UPSTREAM_GATEWAY)
        .with_nat(true);
    wan.routes.push(StaticRoute {
        destination: cidr(0, 0, 0, 0, 0),
        next_hop: UPSTREAM_GATEWAY,
    });
    wan.qos.push(QosClass {
        name: "kantor".into(),
        guaranteed_mbps: 100,
        max_mbps: 400,
    });
    router.interfaces.push(wan);
    let mut lan = InterfaceConfig::new("ether2-lan")
        .with_ip(cidr(10, 77, 3, 1, 24))
        .with_vlan(vlan)
        .with_mode(PortMode::Trunk)
        .with_allowed_vlans(vec![vlan, vlan + 100])
        .with_dns(vec![LOCAL_DNS]);
    lan.dhcp_pool = Some(DhcpPool {
        start: Ipv4Addr::new(10, 77, 3, 100),
        end: Ipv4Addr::new(10, 77, 3, 200),
        static_ips: vec![
            Ipv4Addr::new(10, 77, 3, 1),
            INTRANET_IP,
            Ipv4Addr::new(10, 77, 3, 20),
            Ipv4Addr::new(10, 77, 3, 30),
            LOCAL_DNS,
        ],
    });
    router.interfaces.push(lan);
    state.nodes.push(router);

    // Switch kecil kantor: trunk ke router, access ke server/AP/PC/printer.
    let mut switch = NetworkNode::new("switch-core", "Switch Kantor", NodeKind::Switch);
    switch.device_model = company.switch_model.to_string();
    switch.pos_x = 0.52;
    switch.pos_y = 0.35;
    switch.capacity = NodeCapacity {
        max_clients: 256,
        max_ports: 48,
        max_throughput_mbps: 10_000,
    };
    for (name, mode) in [
        ("trunk-router", PortMode::Trunk),
        ("port-server", PortMode::Access),
        ("port-ap", PortMode::Access),
        ("port-pc", PortMode::Access),
        ("port-printer", PortMode::Access),
    ] {
        let mut iface = InterfaceConfig::new(name).with_vlan(vlan).with_mode(mode);
        if mode == PortMode::Trunk {
            iface.allowed_vlans = vec![vlan, vlan + 100];
        }
        switch.interfaces.push(iface);
    }
    state.nodes.push(switch);

    // Server kantor: DNS lokal + intranet/file.
    let mut server = NetworkNode::new("dns-local", "Server Kantor", NodeKind::Server);
    server.device_model = company.olt_model.to_string();
    server.pos_x = 0.52;
    server.pos_y = 0.72;
    server.dns_records.insert(INTRANET_HOST.into(), INTRANET_IP);
    server
        .dns_records
        .insert("portal.sims".into(), Ipv4Addr::new(198, 51, 100, 10));
    server.interfaces.push(
        InterfaceConfig::new("eth0")
            .with_ip(Ipv4Cidr::new(LOCAL_DNS, 24).expect("valid"))
            .with_vlan(vlan)
            .with_gateway(Ipv4Addr::new(10, 77, 3, 1)),
    );
    state.nodes.push(server);

    // AP plafon ruang kerja.
    let mut ap = NetworkNode::new("ap-noc", "AP Kantor", NodeKind::Ap);
    ap.device_model = match company.scale {
        "large" => "Siska AirAP 900",
        "medium" => "Yunikita YK-AP Lite",
        _ => "MakroTrik cAP ax",
    }
    .to_string();
    ap.pos_x = 0.74;
    ap.pos_y = 0.65;
    ap.active_clients = 18;
    ap.capacity = NodeCapacity {
        max_clients: 64,
        max_ports: 2,
        max_throughput_mbps: 1_200,
    };
    let mut wlan = InterfaceConfig::new("wlan0")
        .with_vlan(vlan)
        .with_mode(PortMode::Access);
    wlan.ap = Some(ApConfig {
        ssid: "KANTOR-WIFI".into(),
        channel: 1,
        power_dbm: 17,
        band_24ghz: true,
    });
    ap.interfaces.push(wlan);
    ap.interfaces.push(
        InterfaceConfig::new("eth0")
            .with_vlan(vlan)
            .with_mode(PortMode::Access),
    );
    state.nodes.push(ap);

    // PC karyawan (meja tanpa orang) + printer jaringan.
    let mut pc = NetworkNode::new("client-1", "PC Karyawan", NodeKind::Customer);
    pc.device_model = "PC Kantor".into();
    pc.pos_x = 0.90;
    pc.pos_y = 0.30;
    pc.interfaces.push(
        InterfaceConfig::new("eth0")
            .with_ip(cidr(10, 77, 3, 20, 24))
            .with_vlan(vlan)
            .with_mode(PortMode::Access)
            .with_gateway(Ipv4Addr::new(10, 77, 3, 1))
            .with_dns(vec![LOCAL_DNS]),
    );
    state.nodes.push(pc);

    let mut printer = NetworkNode::new("printer-kantor", "Printer Kantor", NodeKind::Server);
    printer.device_model = "Printer Jaringan".into();
    printer.pos_x = 0.90;
    printer.pos_y = 0.55;
    printer.interfaces.push(
        InterfaceConfig::new("eth0")
            .with_ip(cidr(10, 77, 3, 30, 24))
            .with_vlan(vlan)
            .with_mode(PortMode::Access)
            .with_gateway(Ipv4Addr::new(10, 77, 3, 1))
            .with_dns(vec![LOCAL_DNS]),
    );
    state.nodes.push(printer);

    // Skala menengah/besar: AP kedua channel 6 + PC tambahan.
    if company.scale != "small" {
        let mut ap2 = NetworkNode::new("ap-kantor-2", "AP Kantor 2", NodeKind::Ap);
        ap2.device_model = match company.scale {
            "large" => "Siska AirAP 900",
            "medium" => "Yunikita YK-AP Lite",
            _ => "MakroTrik cAP ax",
        }
        .to_string();
        ap2.pos_x = 0.74;
        ap2.pos_y = 0.85;
        ap2.active_clients = 14;
        ap2.capacity = NodeCapacity {
            max_clients: 64,
            max_ports: 2,
            max_throughput_mbps: 1_200,
        };
        ap2.adjacent_ap_ids = vec!["ap-noc".into()];
        let mut wlan2 = InterfaceConfig::new("wlan0")
            .with_vlan(vlan)
            .with_mode(PortMode::Access);
        wlan2.ap = Some(ApConfig {
            ssid: "KANTOR-WIFI".into(),
            channel: 6,
            power_dbm: 17,
            band_24ghz: true,
        });
        ap2.interfaces.push(wlan2);
        ap2.interfaces.push(
            InterfaceConfig::new("eth0")
                .with_vlan(vlan)
                .with_mode(PortMode::Access),
        );
        state.nodes.push(ap2);
        if let Some(ap1) = state.node_mut("ap-noc") {
            ap1.adjacent_ap_ids = vec!["ap-kantor-2".into()];
        }

        let mut pc2 = NetworkNode::new("client-2", "PC Karyawan 2", NodeKind::Customer);
        pc2.device_model = "PC Kantor".into();
        pc2.pos_x = 0.90;
        pc2.pos_y = 0.80;
        pc2.interfaces.push(
            InterfaceConfig::new("eth0")
                .with_ip(cidr(10, 77, 3, 21, 24))
                .with_vlan(vlan)
                .with_mode(PortMode::Access)
                .with_gateway(Ipv4Addr::new(10, 77, 3, 1))
                .with_dns(vec![LOCAL_DNS]),
        );
        state.nodes.push(pc2);
    }

    // Skala besar: server kedua + jalur cadangan router-switch.
    if company.scale == "large" {
        let mut server2 = NetworkNode::new("server-kantor-2", "Server Kantor 2", NodeKind::Server);
        server2.device_model = company.olt_model.to_string();
        server2.pos_x = 0.30;
        server2.pos_y = 0.72;
        server2.interfaces.push(
            InterfaceConfig::new("eth0")
                .with_ip(cidr(10, 77, 3, 54, 24))
                .with_vlan(vlan)
                .with_gateway(Ipv4Addr::new(10, 77, 3, 1)),
        );
        state.nodes.push(server2);
    }

    state.links.push(link(
        "link-internet-router",
        "internet",
        "uplink0",
        "router-core",
        "ether1-wan",
        LinkMedia::Lan,
        company.backbone_mbps,
        120,
    ));
    state.links.push(link(
        "link-router-switch",
        "router-core",
        "ether2-lan",
        "switch-core",
        "trunk-router",
        LinkMedia::Lan,
        1_000,
        180,
    ));
    if company.redundant_backbone {
        state.links.push(link(
            "link-router-switch-backup",
            "router-core",
            "ether2-lan",
            "switch-core",
            "trunk-router",
            LinkMedia::Lan,
            1_000,
            20,
        ));
    }
    state.links.push(link(
        "link-switch-server",
        "switch-core",
        "port-server",
        "dns-local",
        "eth0",
        LinkMedia::Lan,
        1_000,
        90,
    ));
    state.links.push(link(
        "link-switch-ap",
        "switch-core",
        "port-ap",
        "ap-noc",
        "eth0",
        LinkMedia::Lan,
        1_000,
        60,
    ));
    state.links.push(link(
        "link-switch-pc",
        "switch-core",
        "port-pc",
        "client-1",
        "eth0",
        LinkMedia::Lan,
        1_000,
        40,
    ));
    state.links.push(link(
        "link-switch-printer",
        "switch-core",
        "port-printer",
        "printer-kantor",
        "eth0",
        LinkMedia::Lan,
        100,
        5,
    ));
    if company.scale != "small" {
        state.links.push(link(
            "link-switch-ap2",
            "switch-core",
            "port-ap",
            "ap-kantor-2",
            "eth0",
            LinkMedia::Lan,
            1_000,
            50,
        ));
        state.links.push(link(
            "link-switch-pc2",
            "switch-core",
            "port-pc",
            "client-2",
            "eth0",
            LinkMedia::Lan,
            1_000,
            35,
        ));
    }
    if company.scale == "large" {
        state.links.push(link(
            "link-switch-server2",
            "switch-core",
            "port-server",
            "server-kantor-2",
            "eth0",
            LinkMedia::Lan,
            1_000,
            70,
        ));
    }

    state.push_log(
        "08:00",
        "router-core",
        crate::network::model::LogLevel::Info,
        "Jaringan kantor siap, tiket karyawan masuk sebagai teks",
    );
    state
}
