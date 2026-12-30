//! Simulasi klien Milestone 1: ping gateway, resolusi DNS, akses intranet.
//!
//! Belum ada graf node/link penuh atau traceroute; itu Milestone 2. Simulasi
//! di sini deterministik dan hanya bergantung pada config router tepi.

use super::model::{INTRANET_HOST, INTRANET_IP, KNOWN_DNS_SERVERS, RouterConfig, UPSTREAM_GATEWAY};
use super::validate::ValidationIssue;
use super::validate::{check_dns_reachable, validate_router_form};

/// Hasil uji dari sudut pandang klien di LAN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsSimulation {
    pub ping_gateway_ok: bool,
    pub ping_dns_ok: bool,
    pub resolve_ok: bool,
    pub web_ok: bool,
    pub resolved_ip: Option<std::net::Ipv4Addr>,
}

impl DnsSimulation {
    /// Insiden DNS dianggap selesai bila klien bisa membuka intranet.
    pub fn success(&self) -> bool {
        self.web_ok
    }
}

/// Simulasikan klien untuk config router yang sudah valid.
pub fn simulate_client(config: &RouterConfig) -> DnsSimulation {
    let upstream_up = config.gateway == UPSTREAM_GATEWAY;
    let ping_gateway_ok = upstream_up;
    let dns_reachable =
        check_dns_reachable(config.dns, config.lan, &KNOWN_DNS_SERVERS, upstream_up).is_ok();
    let resolve_ok = ping_gateway_ok && dns_reachable;

    DnsSimulation {
        ping_gateway_ok,
        ping_dns_ok: dns_reachable,
        resolve_ok,
        web_ok: resolve_ok,
        resolved_ip: resolve_ok.then_some(INTRANET_IP),
    }
}

/// Validasi isian form lalu jalankan simulasi; dipakai tombol Uji.
pub fn test_router_form(
    lan_text: &str,
    dns_text: &str,
) -> Result<DnsSimulation, Vec<ValidationIssue>> {
    let config = validate_router_form(lan_text, dns_text)?;
    Ok(simulate_client(&config))
}

/// Ringkasan untuk log/debug tanpa i18n.
pub fn describe_simulation(simulation: &DnsSimulation) -> String {
    format!(
        "gw={} dns={} resolve({INTRANET_HOST})={} web={}",
        ok(simulation.ping_gateway_ok),
        ok(simulation.ping_dns_ok),
        ok(simulation.resolve_ok),
        ok(simulation.web_ok),
    )
}

fn ok(value: bool) -> &'static str {
    if value { "OK" } else { "GAGAL" }
}
