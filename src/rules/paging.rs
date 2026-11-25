use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.paging_file",
    "paging",
    Confidence::Confirmed,
    Some("diag.cause.paging"),
    Remedy::Paging,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    let matched = match pass {
        Pass::Structured => text.os_error(e) == Some(1455),
        Pass::Text if e.os_error.is_none() => text.any(&[
            "paging file is too small",
            "页面文件太小",
            "error_commitment_limit",
        ]),
        _ => false,
    };
    matched.then_some(&RULES[0])
}
