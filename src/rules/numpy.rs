use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.numpy_abi",
    "numpy",
    Confidence::Confirmed,
    Some("diag.cause.dependencyVersions"),
    Remedy::Runtime,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if !e.feature.engine() {
        return None;
    }
    let signature = text.any(&["_array_api not found", "numpy.dtype size changed"]);
    match pass {
        Pass::Exception
            if signature
                && (text.exception("attributeerror")
                    || text.exception("valueerror")
                    || text.exception("importerror")) =>
        {
            Some(&RULES[0])
        }
        Pass::Text if signature => Some(&RULES[0]),
        _ => None,
    }
}
