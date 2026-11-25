use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence, Operation};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.port_in_use",
    "port",
    Confidence::Confirmed,
    Some("diag.cause.port"),
    Remedy::Port,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if !crate::evidence::operation(e, Operation::SocketBind, &["bind", "listen"]) {
        return None;
    }
    match pass {
        Pass::Structured if text.os_error(e) == Some(10048) => Some(&RULES[0]),
        Pass::Text if e.os_error.is_none() && text.has("address already in use") => Some(&RULES[0]),
        _ => None,
    }
}
