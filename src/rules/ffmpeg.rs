use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.ffmpeg_missing",
    "ffmpeg",
    Confidence::Confirmed,
    Some("diag.cause.audioToolMissing"),
    Remedy::Downloads,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if !e.feature.engine() {
        return None;
    }
    let executable = e
        .context
        .executable
        .as_deref()?
        .rsplit(['/', '\\'])
        .next()?
        .to_ascii_lowercase();
    if !matches!(
        executable.as_str(),
        "ffmpeg" | "ffmpeg.exe" | "ffprobe" | "ffprobe.exe"
    ) {
        return None;
    }
    match pass {
        Pass::Structured if text.os_error(e) == Some(2) => Some(&RULES[0]),
        Pass::Exception if e.os_error.is_none() && text.exception("filenotfounderror") => {
            Some(&RULES[0])
        }
        _ => None,
    }
}
