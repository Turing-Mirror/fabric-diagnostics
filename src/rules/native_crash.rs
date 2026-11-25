use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.native_crash",
    "native_crash",
    Confidence::Unknown,
    None,
    Remedy::Engine,
)];

pub(super) fn detect(e: &Evidence, _text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if pass != Pass::Structured || !e.feature.engine() {
        return None;
    }
    let status = e.exit_code? as u32;
    matches!(
        status,
        0xC000_0005
            | 0xC000_0094
            | 0xC000_001D
            | 0xC000_0409
            | 0xC000_00FD
            | 0xC000_0135
            | 0xC000_0139
    )
    .then_some(&RULES[0])
}
