use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence, Feature};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.dataset_invalid",
    "dataset",
    Confidence::Confirmed,
    Some("diag.cause.dataset"),
    Remedy::Dataset,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if e.feature != Feature::Training {
        return None;
    }
    if pass == Pass::Structured && e.source_is(&["train.no_samples"]) {
        return Some(&RULES[0]);
    }
    (pass == Pass::Text && text.has("num_samples should be a positive integer"))
        .then_some(&RULES[0])
}
