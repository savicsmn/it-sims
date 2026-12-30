//! Uji daftar kode validasi jaringan (SPESIFIKASI-AI.md Bagian 11).
//! Kasus salah/benar per aturan menyusul Milestone 2.

use std::collections::HashSet;

use it_sims::network::validate::ValidationCode;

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
