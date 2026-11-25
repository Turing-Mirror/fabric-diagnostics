use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.dll_load",
    "runtime",
    Confidence::Likely,
    Some("diag.cause.dll"),
    Remedy::Runtime,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if !e.feature.engine() {
        return None;
    }
    match pass {
        Pass::Structured if matches!(text.os_error(e), Some(126 | 127)) => Some(&RULES[0]),
        Pass::Text if e.os_error.is_none() && text.has("dll load failed") => Some(&RULES[0]),
        Pass::Text
            if e.os_error.is_none()
                && text.has("error loading")
                && text.has("or one of its dependencies") =>
        {
            Some(&RULES[0])
        }
        _ => None,
    }
}
