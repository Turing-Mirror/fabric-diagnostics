use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence, Operation};

pub(super) const RULES: &[Rule] = &[
    Rule::new(
        "diag.download_hash",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.hash"),
        Remedy::Redownload,
    ),
    Rule::new(
        "diag.network_dns",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.dns"),
        Remedy::Network,
    ),
    Rule::new(
        "diag.network_tls",
        "network",
        Confidence::Likely,
        Some("diag.cause.tls"),
        Remedy::Tls,
    ),
    Rule::new(
        "diag.network_timeout",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.timeout"),
        Remedy::Network,
    ),
    Rule::new(
        "diag.network_reset",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.reset"),
        Remedy::Network,
    ),
    Rule::new(
        "diag.network_unreachable",
        "network",
        Confidence::Likely,
        Some("diag.cause.unreachable"),
        Remedy::Network,
    ),
    Rule::new(
        "diag.http_not_found",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.notFound"),
        Remedy::RefreshResource,
    ),
    Rule::new(
        "diag.http_auth",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.auth"),
        Remedy::Access,
    ),
    Rule::new(
        "diag.http_rate_limit",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.rateLimit"),
        Remedy::Wait,
    ),
    Rule::new(
        "diag.http_client",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.request"),
        Remedy::RefreshResource,
    ),
    Rule::new(
        "diag.http_server",
        "network",
        Confidence::Confirmed,
        Some("diag.cause.server"),
        Remedy::Wait,
    ),
];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if !e.feature.network()
        && e.context.operation != Some(Operation::Download)
        && e.context.operation != Some(Operation::VerifyResource)
    {
        return None;
    }
    if pass == Pass::Structured {
        if let Some(rule) = match text.os_error(e) {
            Some(11001) => Some(&RULES[1]),
            Some(10060) => Some(&RULES[3]),
            Some(10053 | 10054) => Some(&RULES[4]),
            Some(10051 | 10061 | 10065) => Some(&RULES[5]),
            _ => None,
        } {
            return Some(rule);
        }
        return match text.http_status(e) {
            Some(404 | 410) => Some(&RULES[6]),
            Some(401 | 403) => Some(&RULES[7]),
            Some(408) => Some(&RULES[3]),
            Some(429) => Some(&RULES[8]),
            Some(400..=499) => Some(&RULES[9]),
            Some(500..=599) => Some(&RULES[10]),
            _ => None,
        };
    }
    if pass == Pass::Exception && text.exception("timeouterror") {
        return Some(&RULES[3]);
    }
    if pass != Pass::Text {
        return None;
    }
    if text.any(&[
        "sha256 mismatch",
        "sha256 verification failed",
        "checksum mismatch",
    ]) || (e.context.operation == Some(Operation::VerifyResource)
        && text.has("signature verification failed"))
    {
        Some(&RULES[0])
    } else if text.has("failed to lookup address") {
        Some(&RULES[1])
    } else if text.any(&[
        "certificate verify failed",
        "invalid peer certificate",
        "tls handshake failed",
    ]) {
        Some(&RULES[2])
    } else if text.has("timed out") {
        Some(&RULES[3])
    } else if text.any(&["connection reset", "broken pipe"]) {
        Some(&RULES[4])
    } else if text.any(&[
        "connection refused",
        "network is unreachable",
        "host is unreachable",
    ]) {
        Some(&RULES[5])
    } else if text.has("too many requests") {
        Some(&RULES[8])
    } else if text.any(&["bad gateway", "service unavailable"]) {
        Some(&RULES[10])
    } else {
        None
    }
}
