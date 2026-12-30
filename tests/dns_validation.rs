//! Uji logika insiden DNS salah Milestone 1: config bebas dinilai lewat
//! aturan jaringan, bukan pencocokan string jawaban.

use std::net::Ipv4Addr;

use it_sims::network::model::RouterConfig;
use it_sims::network::simulate::{simulate_client, test_router_form};
use it_sims::network::validate::{
    DnsUnreachableReason, IssueDetail, ValidationCode, check_dns_reachable, validate_router_form,
};

fn has_code(issues: &[it_sims::network::validate::ValidationIssue], code: ValidationCode) -> bool {
    issues.iter().any(|issue| issue.code == code)
}

#[test]
fn faulty_dns_is_rejected_as_no_server() {
    let router = RouterConfig::faulty(1);
    assert_eq!(router.dns, Ipv4Addr::new(10, 77, 3, 99));
    let issues = validate_router_form(&router.lan.to_string(), &router.dns.to_string())
        .expect_err("DNS salah harus ditolak");
    assert!(has_code(&issues, ValidationCode::DnsReachable));
    assert!(
        issues
            .iter()
            .any(|issue| issue.detail == IssueDetail::DnsNoServer)
    );
}

#[test]
fn healthy_default_config_is_accepted_and_simulates_web() {
    let router = RouterConfig::healthy();
    let config = validate_router_form("10.77.3.1/24", "10.77.3.53").expect("config sehat valid");
    assert_eq!(config, router);
    let sim = simulate_client(&config);
    assert!(sim.ping_gateway_ok);
    assert!(sim.ping_dns_ok);
    assert!(sim.resolve_ok);
    assert!(sim.web_ok);
    assert_eq!(sim.resolved_ip, Some(Ipv4Addr::new(10, 77, 3, 10)));
}

#[test]
fn free_lan_ip_with_public_isp_dns_is_accepted() {
    // IP LAN bebas berubah; DNS publik ISP tetap terjangkau lewat gateway hulu.
    let config = validate_router_form("172.16.44.1/24", "198.51.100.53")
        .expect("LAN bebas + DNS publik harus logis");
    assert_eq!(config.lan.to_string(), "172.16.44.1/24");
    assert!(simulate_client(&config).success());
}

#[test]
fn private_local_dns_outside_changed_lan_has_no_route() {
    let issues = validate_router_form("172.16.44.1/24", "10.77.3.53")
        .expect_err("DNS privat di luar LAN tidak punya rute");
    assert!(
        issues
            .iter()
            .any(|issue| issue.code == ValidationCode::DnsReachable
                && issue.detail == IssueDetail::DnsNoRoute)
    );
}

#[test]
fn unknown_address_is_no_server_not_merely_wrong_string() {
    let reason = check_dns_reachable(
        Ipv4Addr::new(10, 77, 3, 99),
        "10.77.3.1/24".parse().unwrap(),
        &[Ipv4Addr::new(10, 77, 3, 53)],
        true,
    );
    assert_eq!(reason, Err(DnsUnreachableReason::NoServer));
}

#[test]
fn lan_overlapping_upstream_is_rejected() {
    let issues = validate_router_form("100.64.0.10/24", "198.51.100.53")
        .expect_err("LAN tidak boleh tumpang tindih subnet hulu");
    assert!(has_code(&issues, ValidationCode::SubnetOverlap));
}

#[test]
fn invalid_ip_and_prefix_are_ip_format_errors() {
    for (lan, dns) in [
        ("999.0.0.1/24", "10.77.3.53"),
        ("10.0.0.1/31", "10.77.3.53"),
        ("10.0.0.0/24", "10.77.3.53"),
        ("10.0.0.1/24", "10.77.3"),
    ] {
        let issues = validate_router_form(lan, dns).expect_err("format salah harus ditolak");
        assert!(
            has_code(&issues, ValidationCode::IpFormat),
            "input {lan} / {dns}"
        );
    }
}

#[test]
fn test_button_reports_lines_without_changing_config() {
    let sim = test_router_form("10.77.3.1/24", "10.77.3.53").expect("uji config sehat");
    assert!(sim.web_ok);
    // DNS salah: validasi menjelaskan kenapa gagal.
    assert!(test_router_form("10.77.3.1/24", "10.77.3.99").is_err());
}

#[test]
fn wrong_dns_varies_by_day_without_repeating_answer() {
    let a = RouterConfig::faulty(1).dns;
    let b = RouterConfig::faulty(2).dns;
    let c = RouterConfig::faulty(3).dns;
    assert_ne!(a, b);
    assert_ne!(b, c);
    assert_ne!(a, c);
    assert_ne!(a, Ipv4Addr::new(10, 77, 3, 53));
}
