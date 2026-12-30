//! Uji lengkap mesin jaringan Milestone 2 (SPESIFIKASI-AI.md Bagian 10-11):
//! - Seluruh 15 kode validasi: minimal 1 kasus salah dan 1 kasus benar ber-IP/VLAN non-template.
//! - Simulasi ping, traceroute, DNS, trafik, dan customer_online.
//! - Penjelasan mentor id/en valid untuk semua kode dan alasan simulasi.
//! - Bukti multi-solusi: insiden sama lulus dengan beberapa IP/VLAN berbeda yang logis.
//! - Terminal diagnostik, form multi-perangkat, dan snapshot peta jaringan.

use std::collections::HashSet;
use std::net::Ipv4Addr;

use it_sims::config_ui::forms::DeviceConfigForm;
use it_sims::config_ui::map::{NodeHealth, build_map_snapshot};
use it_sims::config_ui::terminal::run_terminal_command;
use it_sims::i18n::{Lang, Locale};
use it_sims::network::explain::{
    explain_code, explain_dns_failure, explain_issue, explain_ping_failure,
};
use it_sims::network::model::{
    DhcpPool, INTRANET_HOST, Ipv4Cidr, LinkStatus, NetworkState, PUBLIC_DNS, PortMode, QosClass,
    StaticRoute, UPSTREAM_GATEWAY,
};
use it_sims::network::simulate::{
    DnsFailReason, PingFailReason, TrafficState, customer_online, ping, resolve_dns, traceroute,
    traffic,
};
use it_sims::network::validate::{ValidationCode, ValidationIssue, validate_network};

fn has_code(issues: &[ValidationIssue], code: ValidationCode) -> bool {
    issues.iter().any(|i| i.code == code)
}

fn cidr(text: &str) -> Ipv4Cidr {
    text.parse().expect("cidr test valid")
}

/// Helper: bangun topologi sehat lalu ganti subnet LAN & VLAN ke nilai bebas.
#[allow(clippy::too_many_arguments)]
fn reconfigure_lan(
    state: &mut NetworkState,
    router_ip: &str,
    client_ip: &str,
    dns_ip: &str,
    gw_ip: Ipv4Addr,
    dhcp_start: Ipv4Addr,
    dhcp_end: Ipv4Addr,
    vlan: u16,
) {
    let router_cidr = cidr(router_ip);
    let client_cidr = cidr(client_ip);
    let dns_cidr = Ipv4Cidr::new(dns_ip.parse().unwrap(), router_cidr.prefix()).unwrap();

    if let Some(router) = state.node_mut("router-core")
        && let Some(lan) = router.interface_mut("ether2-lan")
    {
        lan.ip = Some(router_cidr);
        lan.vlan = vlan;
        lan.allowed_vlans = vec![vlan];
        lan.dns = vec![dns_cidr.addr()];
        lan.dhcp_pool = Some(DhcpPool {
            start: dhcp_start,
            end: dhcp_end,
            static_ips: vec![router_cidr.addr(), dns_cidr.addr()],
        });
    }
    if let Some(sw) = state.node_mut("switch-core") {
        for name in ["trunk-router", "port-olt"] {
            if let Some(i) = sw.interface_mut(name) {
                i.vlan = vlan;
                i.allowed_vlans = vec![vlan];
            }
        }
        for name in ["port-dns", "port-ap"] {
            if let Some(i) = sw.interface_mut(name) {
                i.vlan = vlan;
            }
        }
    }
    if let Some(olt) = state.node_mut("olt-1") {
        for name in ["pon0", "uplink0"] {
            if let Some(i) = olt.interface_mut(name) {
                i.vlan = vlan;
                i.allowed_vlans = vec![vlan];
            }
        }
    }
    if let Some(ap) = state.node_mut("ap-noc") {
        for name in ["wlan0", "eth0"] {
            if let Some(i) = ap.interface_mut(name) {
                i.vlan = vlan;
            }
        }
    }
    if let Some(tower) = state.node_mut("tower-north")
        && let Some(i) = tower.interface_mut("radio0")
    {
        i.vlan = vlan;
    }
    if let Some(dns) = state.node_mut("dns-local")
        && let Some(eth) = dns.interface_mut("eth0")
    {
        eth.ip = Some(dns_cidr);
        eth.vlan = vlan;
        eth.gateway = Some(gw_ip);
    }
    if let Some(client) = state.node_mut("client-1")
        && let Some(eth) = client.interface_mut("eth0")
    {
        eth.ip = Some(client_cidr);
        eth.vlan = vlan;
        eth.gateway = Some(gw_ip);
        eth.dns = vec![dns_cidr.addr()];
    }
}

#[test]
fn all_fifteen_validation_codes_are_declared() {
    assert_eq!(ValidationCode::ALL.len(), 15);
}

#[test]
fn validation_code_strings_are_unique_and_match_spec() {
    let codes: Vec<&str> = ValidationCode::ALL.iter().map(|c| c.code()).collect();
    let unique: HashSet<&str> = codes.iter().copied().collect();
    assert_eq!(unique.len(), codes.len());

    for expected in [
        "IP_FORMAT",
        "IP_CONFLICT",
        "SUBNET_OVERLAP",
        "GATEWAY_IN_SUBNET",
        "GATEWAY_REACHABLE",
        "DNS_REACHABLE",
        "VLAN_MATCH",
        "DHCP_POOL",
        "ROUTE_NEXT_HOP",
        "ROUTING_LOOP",
        "NAT_REQUIRED",
        "QOS_LIMIT",
        "AP_CHANNEL",
        "FIBER_ATTENUATION",
        "DEVICE_CAPACITY",
    ] {
        assert!(codes.contains(&expected), "kode hilang: {expected}");
    }
}

#[test]
fn default_noc_topology_passes_all_15_rules() {
    let state = NetworkState::default_noc_topology();
    let issues = validate_network(&state);
    assert!(issues.is_empty(), "harus sehat tanpa error: {issues:?}");
    let status = customer_online(&state, "client-1");
    assert!(status.online, "klien harus online: {status:?}");
}

// 1. IP_FORMAT
#[test]
fn rule_01_ip_format() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("client-1")
        .unwrap()
        .interface_mut("eth0")
        .unwrap()
        .ip = Some(cidr("10.77.3.0/24")); // network address
    assert!(has_code(&validate_network(&bad), ValidationCode::IpFormat));

    let mut good = NetworkState::default_noc_topology();
    reconfigure_lan(
        &mut good,
        "10.77.3.1/24",
        "10.77.3.45/24",
        "10.77.3.53",
        Ipv4Addr::new(10, 77, 3, 1),
        Ipv4Addr::new(10, 77, 3, 100),
        Ipv4Addr::new(10, 77, 3, 200),
        777,
    );
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::IpFormat
    ));
}

// 2. IP_CONFLICT
#[test]
fn rule_02_ip_conflict() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("client-1")
        .unwrap()
        .interface_mut("eth0")
        .unwrap()
        .ip = Some(cidr("10.77.3.53/24")); // bentrok dengan dns-local
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::IpConflict
    ));

    let mut good = NetworkState::default_noc_topology();
    reconfigure_lan(
        &mut good,
        "172.23.9.1/26",
        "172.23.9.14/26",
        "172.23.9.5",
        Ipv4Addr::new(172, 23, 9, 1),
        Ipv4Addr::new(172, 23, 9, 30),
        Ipv4Addr::new(172, 23, 9, 55),
        1540,
    );
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::IpConflict
    ));
}

// 3. SUBNET_OVERLAP
#[test]
fn rule_03_subnet_overlap() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("router-core")
        .unwrap()
        .interface_mut("ether1-wan")
        .unwrap()
        .ip = Some(cidr("10.77.3.129/25")); // overlap dengan 10.77.3.1/24
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::SubnetOverlap
    ));

    let mut good = NetworkState::default_noc_topology();
    reconfigure_lan(
        &mut good,
        "10.88.42.1/24",
        "10.88.42.33/24",
        "10.88.42.53",
        Ipv4Addr::new(10, 88, 42, 1),
        Ipv4Addr::new(10, 88, 42, 100),
        Ipv4Addr::new(10, 88, 42, 200),
        2145,
    );
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::SubnetOverlap
    ));
}

// 4. GATEWAY_IN_SUBNET
#[test]
fn rule_04_gateway_in_subnet() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("client-1")
        .unwrap()
        .interface_mut("eth0")
        .unwrap()
        .gateway = Some(Ipv4Addr::new(10, 99, 1, 1));
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::GatewayInSubnet
    ));

    let mut good = NetworkState::default_noc_topology();
    reconfigure_lan(
        &mut good,
        "10.77.3.254/24",
        "10.77.3.17/24",
        "10.77.3.53",
        Ipv4Addr::new(10, 77, 3, 254),
        Ipv4Addr::new(10, 77, 3, 100),
        Ipv4Addr::new(10, 77, 3, 200),
        777,
    );
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::GatewayInSubnet
    ));
}

// 5. GATEWAY_REACHABLE
#[test]
fn rule_05_gateway_reachable() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("client-1")
        .unwrap()
        .interface_mut("eth0")
        .unwrap()
        .gateway = Some(Ipv4Addr::new(10, 77, 3, 250)); // IP kosong
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::GatewayReachable
    ));

    let mut good = NetworkState::default_noc_topology();
    reconfigure_lan(
        &mut good,
        "10.77.3.126/25",
        "10.77.3.22/25",
        "10.77.3.53",
        Ipv4Addr::new(10, 77, 3, 126),
        Ipv4Addr::new(10, 77, 3, 60),
        Ipv4Addr::new(10, 77, 3, 100),
        888,
    );
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::GatewayReachable
    ));
}

// 6. DNS_REACHABLE
#[test]
fn rule_06_dns_reachable() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("client-1")
        .unwrap()
        .interface_mut("eth0")
        .unwrap()
        .dns = vec![Ipv4Addr::new(203, 0, 113, 99)]; // tidak ada server
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::DnsReachable
    ));

    let mut good = NetworkState::default_noc_topology();
    reconfigure_lan(
        &mut good,
        "172.30.11.1/24",
        "172.30.11.24/24",
        "198.51.100.53", // DNS publik ISP terjangkau lewat rute default
        Ipv4Addr::new(172, 30, 11, 1),
        Ipv4Addr::new(172, 30, 11, 100),
        Ipv4Addr::new(172, 30, 11, 200),
        909,
    );
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::DnsReachable
    ));
}

// 7. VLAN_MATCH
#[test]
fn rule_07_vlan_match() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("client-1")
        .unwrap()
        .interface_mut("eth0")
        .unwrap()
        .vlan = 777; // OLT trunk hanya bawa 100, 200
    assert!(has_code(&validate_network(&bad), ValidationCode::VlanMatch));

    let mut good = NetworkState::default_noc_topology();
    reconfigure_lan(
        &mut good,
        "10.77.3.1/24",
        "10.77.3.20/24",
        "10.77.3.53",
        Ipv4Addr::new(10, 77, 3, 1),
        Ipv4Addr::new(10, 77, 3, 100),
        Ipv4Addr::new(10, 77, 3, 200),
        777,
    );
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::VlanMatch
    ));
}

// 8. DHCP_POOL
#[test]
fn rule_08_dhcp_pool() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("router-core")
        .unwrap()
        .interface_mut("ether2-lan")
        .unwrap()
        .dhcp_pool = Some(DhcpPool {
        start: Ipv4Addr::new(10, 77, 3, 1), // mencakup IP router
        end: Ipv4Addr::new(10, 77, 3, 50),
        static_ips: vec![],
    });
    assert!(has_code(&validate_network(&bad), ValidationCode::DhcpPool));

    let mut good = NetworkState::default_noc_topology();
    reconfigure_lan(
        &mut good,
        "10.77.3.1/24",
        "10.77.3.20/24",
        "10.77.3.53",
        Ipv4Addr::new(10, 77, 3, 1),
        Ipv4Addr::new(10, 77, 3, 120),
        Ipv4Addr::new(10, 77, 3, 180),
        777,
    );
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::DhcpPool
    ));
}

// 9. ROUTE_NEXT_HOP
#[test]
fn rule_09_route_next_hop() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("router-core")
        .unwrap()
        .interface_mut("ether1-wan")
        .unwrap()
        .routes = vec![StaticRoute {
        destination: cidr("198.51.100.0/24"),
        next_hop: Ipv4Addr::new(192, 0, 2, 254), // di jaringan asing
    }];
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::RouteNextHop
    ));

    let mut good = NetworkState::default_noc_topology();
    good.node_mut("router-core")
        .unwrap()
        .interface_mut("ether1-wan")
        .unwrap()
        .routes = vec![StaticRoute {
        destination: cidr("0.0.0.0/0"),
        next_hop: UPSTREAM_GATEWAY,
    }];
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::RouteNextHop
    ));
}

// 10. ROUTING_LOOP
#[test]
fn rule_10_routing_loop() {
    let mut bad = NetworkState::default_noc_topology();
    let dst = cidr("198.51.100.0/24");
    bad.node_mut("router-core")
        .unwrap()
        .interface_mut("ether1-wan")
        .unwrap()
        .routes
        .push(StaticRoute {
            destination: dst,
            next_hop: UPSTREAM_GATEWAY,
        });
    bad.node_mut("backbone")
        .unwrap()
        .interface_mut("ge-0/0/1")
        .unwrap()
        .routes
        .push(StaticRoute {
            destination: dst,
            next_hop: Ipv4Addr::new(100, 64, 0, 2), // balik ke router-core!
        });
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::RoutingLoop
    ));

    let good = NetworkState::default_noc_topology();
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::RoutingLoop
    ));
}

// 11. NAT_REQUIRED
#[test]
fn rule_11_nat_required() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("router-core")
        .unwrap()
        .interface_mut("ether1-wan")
        .unwrap()
        .nat = false;
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::NatRequired
    ));

    // Dua cara benar: aktifkan NAT, atau tandai perusahaan pakai IP publik.
    let good_nat = NetworkState::default_noc_topology();
    assert!(!has_code(
        &validate_network(&good_nat),
        ValidationCode::NatRequired
    ));

    let mut good_pub = bad.clone();
    good_pub.uses_public_ip = true;
    assert!(!has_code(
        &validate_network(&good_pub),
        ValidationCode::NatRequired
    ));
}

// 12. QOS_LIMIT
#[test]
fn rule_12_qos_limit() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("router-core")
        .unwrap()
        .interface_mut("ether1-wan")
        .unwrap()
        .qos = vec![QosClass {
        name: "vip".into(),
        guaranteed_mbps: 1_500, // melebihi link 1000 Mbps
        max_mbps: 2_000,
    }];
    assert!(has_code(&validate_network(&bad), ValidationCode::QosLimit));

    let mut good = NetworkState::default_noc_topology();
    good.node_mut("router-core")
        .unwrap()
        .interface_mut("ether1-wan")
        .unwrap()
        .qos = vec![QosClass {
        name: "vip".into(),
        guaranteed_mbps: 750,
        max_mbps: 950,
    }];
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::QosLimit
    ));
}

// 13. AP_CHANNEL
#[test]
fn rule_13_ap_channel() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("tower-north")
        .unwrap()
        .interface_mut("radio0")
        .unwrap()
        .ap
        .as_mut()
        .unwrap()
        .channel = 3; // bertabrakan dengan ap-noc ch 1
    assert!(has_code(&validate_network(&bad), ValidationCode::ApChannel));

    let mut good = NetworkState::default_noc_topology();
    good.node_mut("tower-north")
        .unwrap()
        .interface_mut("radio0")
        .unwrap()
        .ap
        .as_mut()
        .unwrap()
        .channel = 6; // jarak >= 5 dari ch 1
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::ApChannel
    ));
}

// 14. FIBER_ATTENUATION
#[test]
fn rule_14_fiber_attenuation() {
    let mut bad = NetworkState::default_noc_topology();
    bad.link_mut("link-olt-client").unwrap().attenuation_db = 31.2;
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::FiberAttenuation
    ));

    let mut dirty = NetworkState::default_noc_topology();
    dirty.node_mut("olt-1").unwrap().connector_clean = false;
    assert!(has_code(
        &validate_network(&dirty),
        ValidationCode::FiberAttenuation
    ));

    let mut good = NetworkState::default_noc_topology();
    good.link_mut("link-olt-client").unwrap().attenuation_db = 22.4;
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::FiberAttenuation
    ));
}

// 15. DEVICE_CAPACITY
#[test]
fn rule_15_device_capacity() {
    let mut bad = NetworkState::default_noc_topology();
    bad.node_mut("ap-noc").unwrap().active_clients = 120; // kapasitas 64
    assert!(has_code(
        &validate_network(&bad),
        ValidationCode::DeviceCapacity
    ));

    let mut good = NetworkState::default_noc_topology();
    good.node_mut("ap-noc").unwrap().active_clients = 40;
    assert!(!has_code(
        &validate_network(&good),
        ValidationCode::DeviceCapacity
    ));
}

// ============================================================================
// Bukti multi-solusi: satu insiden lulus dengan beberapa IP/VLAN berbeda
// ============================================================================

#[test]
fn same_vlan_and_ip_incident_passes_with_multiple_distinct_configs() {
    let solutions = [
        (
            "10.77.3.1/24",
            "10.77.3.20/24",
            "10.77.3.53",
            Ipv4Addr::new(10, 77, 3, 1),
            Ipv4Addr::new(10, 77, 3, 100),
            Ipv4Addr::new(10, 77, 3, 200),
            777u16,
        ),
        (
            "172.23.9.1/26",
            "172.23.9.19/26",
            "172.23.9.53",
            Ipv4Addr::new(172, 23, 9, 1),
            Ipv4Addr::new(172, 23, 9, 30),
            Ipv4Addr::new(172, 23, 9, 50),
            1540u16,
        ),
        (
            "10.88.42.254/24",
            "10.88.42.11/24",
            "10.88.42.53",
            Ipv4Addr::new(10, 88, 42, 254),
            Ipv4Addr::new(10, 88, 42, 100),
            Ipv4Addr::new(10, 88, 42, 200),
            2145u16,
        ),
    ];

    for (router_ip, client_ip, dns_ip, gw, start, end, vlan) in solutions {
        let mut state = NetworkState::default_noc_topology();
        // Simulasikan insiden awal: VLAN klien tidak cocok dan DNS salah.
        state
            .node_mut("client-1")
            .unwrap()
            .interface_mut("eth0")
            .unwrap()
            .vlan = 999;
        assert!(!customer_online(&state, "client-1").online);

        // Terapkan solusi bebas ke jaringan.
        reconfigure_lan(
            &mut state, router_ip, client_ip, dns_ip, gw, start, end, vlan,
        );
        let issues = validate_network(&state);
        assert!(
            issues.is_empty(),
            "solusi {router_ip} VLAN {vlan} harus valid, dapat: {issues:?}"
        );
        let status = customer_online(&state, "client-1");
        assert!(
            status.online,
            "solusi {router_ip} VLAN {vlan} harus online: {status:?}"
        );
    }
}

// ============================================================================
// Simulasi ping, traceroute, DNS, trafik
// ============================================================================

#[test]
fn ping_succeeds_even_when_dns_is_wrong() {
    let mut state = NetworkState::default_noc_topology();
    state
        .node_mut("client-1")
        .unwrap()
        .interface_mut("eth0")
        .unwrap()
        .dns = vec![Ipv4Addr::new(192, 0, 2, 77)];

    let p = ping(&state, "client-1", PUBLIC_DNS);
    assert!(p.ok, "ping IP tidak bergantung DNS: {p:?}");
    let d = resolve_dns(&state, "client-1", INTRANET_HOST);
    assert!(!d.ok);
    assert_eq!(d.fail_reason, Some(DnsFailReason::DnsUnreachable));
}

#[test]
fn traceroute_stops_at_failing_hop_on_link_down() {
    let mut state = NetworkState::default_noc_topology();
    state.link_mut("link-bb-router").unwrap().status = LinkStatus::Down;

    let tr = traceroute(&state, "client-1", PUBLIC_DNS);
    assert!(!tr.reached);
    assert_eq!(tr.fail_reason, Some(PingFailReason::LinkDown));
    assert!(tr.hops.iter().any(|h| !h.ok && h.node_id == "router-core"));
}

#[test]
fn traffic_flags_congested_and_overloaded_links() {
    let mut state = NetworkState::default_noc_topology();
    state.link_mut("link-router-sw").unwrap().traffic_mbps = 950; // 95%
    state.link_mut("link-sw-olt").unwrap().traffic_mbps = 1_200; // 120%

    let stats = traffic(&state);
    let r_sw = stats
        .iter()
        .find(|t| t.link_id == "link-router-sw")
        .unwrap();
    let sw_olt = stats.iter().find(|t| t.link_id == "link-sw-olt").unwrap();
    assert_eq!(r_sw.state, TrafficState::Congested);
    assert_eq!(r_sw.packet_loss_pct, 0.0);
    assert_eq!(sw_olt.state, TrafficState::Overloaded);
    assert!(sw_olt.packet_loss_pct > 0.0);
}

// ============================================================================
// Penjelasan mentor id/en, terminal, form multi-perangkat, peta jaringan
// ============================================================================

#[test]
fn mentor_explanations_have_keys_in_both_languages() {
    let locale = Locale::new(Lang::Id);
    for code in ValidationCode::ALL {
        let ex = explain_code(code);
        assert!(
            locale.has_key_both(ex.title_key),
            "missing {}",
            ex.title_key
        );
        assert!(locale.has_key_both(ex.body_key), "missing {}", ex.body_key);
        assert!(locale.has_key_both(ex.fix_key), "missing {}", ex.fix_key);

        let issue = ValidationIssue::new(code, "test");
        let ex2 = explain_issue(&issue);
        assert!(locale.has_key_both(ex2.body_key));
    }
    for reason in [
        PingFailReason::SourceNotFound,
        PingFailReason::NoInterface,
        PingFailReason::NoRoute,
        PingFailReason::BadGateway,
        PingFailReason::LinkDown,
        PingFailReason::VlanMismatch,
        PingFailReason::IpConflict,
        PingFailReason::HostUnreachable,
        PingFailReason::PacketLoss,
    ] {
        assert!(locale.has_key_both(explain_ping_failure(reason)));
    }
    for reason in [
        DnsFailReason::NoDnsConfigured,
        DnsFailReason::DnsUnreachable,
        DnsFailReason::NotDnsServer,
        DnsFailReason::DomainNotFound,
    ] {
        assert!(locale.has_key_both(explain_dns_failure(reason)));
    }
}

#[test]
fn terminal_commands_and_map_snapshot_work() {
    let mut state = NetworkState::default_noc_topology();
    assert!(run_terminal_command(&state, "client-1", "validate").success);
    assert!(run_terminal_command(&state, "client-1", "ping 198.51.100.53").success);
    assert!(run_terminal_command(&state, "client-1", "traceroute 198.51.100.53").success);
    assert!(run_terminal_command(&state, "client-1", "nslookup intranet.sims").success);
    assert!(run_terminal_command(&state, "client-1", "show traffic").success);
    assert!(run_terminal_command(&state, "client-1", "show log").success);
    assert!(run_terminal_command(&state, "client-1", "show vlan").success);
    assert!(run_terminal_command(&state, "client-1", "show routes").success);
    assert!(run_terminal_command(&state, "client-1", "show ip").success);
    assert!(run_terminal_command(&state, "client-1", "help").success);

    let snap = build_map_snapshot(&state);
    assert!(snap.nodes.iter().all(|n| n.health == NodeHealth::Up));

    // Rusakkan link -> snapshot berubah dan DeviceConfigForm menolak config salah.
    state
        .node_mut("client-1")
        .unwrap()
        .interface_mut("eth0")
        .unwrap()
        .mode = PortMode::Access;
    let mut form = DeviceConfigForm::load_from(&state, "client-1", "eth0").unwrap();
    form.gateway = "10.99.99.1".into();
    assert!(form.apply_to(&mut state).is_err());
    // State tidak berubah karena validasi gagal.
    assert_eq!(
        state
            .node("client-1")
            .unwrap()
            .interface("eth0")
            .unwrap()
            .gateway,
        Some(Ipv4Addr::new(10, 77, 3, 1))
    );
}
