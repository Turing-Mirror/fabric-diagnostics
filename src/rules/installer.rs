use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence, Feature};

/// The VB-Audio installer publishes no exit-code table, so a non-zero code
/// identifies the failed step without claiming a cause.
pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.vbcable_setup",
    "installer",
    Confidence::Unknown,
    None,
    Remedy::Vbcable,
)];

pub(super) fn detect(e: &Evidence, _text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    (pass == Pass::Structured
        && e.feature == Feature::Provision
        && e.stage_is(&["vbcable"])
        && e.exit_code.is_some_and(|code| code != 0))
    .then_some(&RULES[0])
}
