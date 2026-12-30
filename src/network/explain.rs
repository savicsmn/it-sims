//! Penjelasan mentor untuk tiap kesalahan config.
//!
//! Modul ini murni logika: hanya mengembalikan kunci i18n + parameter, bukan
//! teks jadi, agar `network/` tidak bergantung pada Bevy UI dan tetap mudah
//! diuji.

use super::validate::{IssueDetail, ValidationCode, ValidationIssue};

/// Materi penjelasan mentor siap diterjemahkan UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MentorExplanation {
    pub title_key: &'static str,
    pub body_key: &'static str,
    pub fix_key: &'static str,
    pub params: Vec<(&'static str, String)>,
}

/// Susun penjelasan: apa yang salah, gejala, cara memperbaiki.
pub fn explain_issue(issue: &ValidationIssue) -> MentorExplanation {
    let (body_key, fix_key) = match (issue.code, issue.detail) {
        (ValidationCode::DnsReachable, IssueDetail::DnsNoServer) => (
            "validate.dns_reachable.explain_no_server",
            "validate.dns_reachable.fix_no_server",
        ),
        (ValidationCode::DnsReachable, IssueDetail::DnsNoRoute) => (
            "validate.dns_reachable.explain_no_route",
            "validate.dns_reachable.fix_no_route",
        ),
        (code, _) => (code.explain_key(), code.fix_key()),
    };

    MentorExplanation {
        title_key: issue.code.title_key(),
        body_key,
        fix_key,
        params: issue.params.clone(),
    }
}
