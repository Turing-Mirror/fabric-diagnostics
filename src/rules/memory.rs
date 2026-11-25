use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.oom_ram",
    "memory",
    Confidence::Confirmed,
    Some("diag.cause.ram"),
    Remedy::Memory,
)];

pub(super) fn detect(_e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    (pass == Pass::Exception
        && (text.exception("memoryerror") || text.exception("_arraymemoryerror")))
    .then_some(&RULES[0])
}
