use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Backend, Confidence, Evidence, Precision};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.cpu_half",
    "precision",
    Confidence::Confirmed,
    Some("diag.cause.precision"),
    Remedy::Runtime,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    (pass == Pass::Text
        && e.computing()
        && e.context.backend == Some(Backend::Cpu)
        && e.context.precision == Some(Precision::Fp16)
        && text.has("jit is not supported on the cpu for half floating point"))
    .then_some(&RULES[0])
}
