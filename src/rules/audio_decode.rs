use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence, Operation};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.audio_unreadable",
    "audio_decode",
    Confidence::Confirmed,
    Some("diag.cause.audioFormat"),
    Remedy::AudioFile,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if pass != Pass::Text || !e.feature.engine() {
        return None;
    }
    (crate::evidence::operation(
        e,
        Operation::AudioDecode,
        &["decode", "load_audio", "format", "prepare", "preprocess"],
    ) && text.any(&[
        "format not recognised",
        "supported file format but file is malformed",
    ]))
    .then_some(&RULES[0])
}
