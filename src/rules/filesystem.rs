use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence, Operation};

pub(super) const RULES: &[Rule] = &[
    Rule::new(
        "diag.disk_full",
        "filesystem",
        Confidence::Confirmed,
        Some("diag.cause.diskFull"),
        Remedy::Disk,
    ),
    Rule::new(
        "diag.file_locked",
        "filesystem",
        Confidence::Confirmed,
        Some("diag.cause.fileLocked"),
        Remedy::Locked,
    ),
    Rule::new(
        "diag.access_denied",
        "filesystem",
        Confidence::Confirmed,
        Some("diag.cause.accessDenied"),
        Remedy::Permission,
    ),
];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if e.context.operation == Some(Operation::DeviceOpen) {
        return None;
    }
    if pass == Pass::Structured {
        return match text.os_error(e) {
            Some(112 | 39) => Some(&RULES[0]),
            Some(32 | 33) => Some(&RULES[1]),
            Some(5) => Some(&RULES[2]),
            _ => None,
        };
    }
    if pass != Pass::Text || e.os_error.is_some() {
        return None;
    }
    if text.any(&["no space left on device", "not enough space on the disk"]) {
        Some(&RULES[0])
    } else if text.has("being used by another process") {
        Some(&RULES[1])
    } else if text.any(&["access is denied", "permission denied"]) {
        Some(&RULES[2])
    } else {
        None
    }
}
