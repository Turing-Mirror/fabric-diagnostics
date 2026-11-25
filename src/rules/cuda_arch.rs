use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Backend, Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[Rule::new(
    "diag.gpu_unsupported",
    "cuda_arch",
    Confidence::Confirmed,
    Some("diag.cause.gpuArchitecture"),
    Remedy::Runtime,
)];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if !e.computing()
        || matches!(
            e.context.backend,
            Some(Backend::Cpu | Backend::Vulkan | Backend::Dml)
        )
    {
        return None;
    }
    (pass == Pass::Text && text.has("no kernel image is available")).then_some(&RULES[0])
}
