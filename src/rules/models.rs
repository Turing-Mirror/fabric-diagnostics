use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence, Feature, Operation};

pub(super) const RULES: &[Rule] = &[
    Rule::new(
        "diag.model_invalid",
        "models",
        Confidence::Likely,
        Some("diag.cause.modelInvalid"),
        Remedy::Model,
    ),
    Rule::new(
        "diag.model_archive",
        "models",
        Confidence::Confirmed,
        Some("diag.cause.modelArchive"),
        Remedy::ModelArchive,
    ),
    Rule::new(
        "diag.resource_missing",
        "models",
        Confidence::Confirmed,
        Some("diag.cause.resourceMissing"),
        Remedy::Downloads,
    ),
];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if pass == Pass::Structured {
        if e.feature == Feature::VoiceChange && e.source_is(&["sts.model_is_archive"]) {
            return Some(&RULES[1]);
        }
        if e.feature == Feature::Training
            && e.source_is(&[
                "train.bert_missing",
                "train.hubert_missing",
                "train.pretrained_missing",
                "train.sv_missing",
                "train.rmvpe_missing",
                "train.mute_missing",
            ])
        {
            return Some(&RULES[2]);
        }
    }
    if pass == Pass::Text
        && (e.feature.compute() || e.feature == Feature::ImportExport)
        && crate::evidence::operation(
            e,
            Operation::ModelLoad,
            &["load", "model_load", "load_model"],
        )
        && text.any(&[
            "pytorchstreamreader failed",
            "failed finding central directory",
        ])
    {
        return Some(&RULES[0]);
    }
    None
}
