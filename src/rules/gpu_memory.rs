use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Backend, Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[
    Rule::new(
        "diag.oom_gpu",
        "gpu_memory",
        Confidence::Confirmed,
        Some("diag.cause.gpuMemory"),
        Remedy::Memory,
    ),
    Rule::new(
        "diag.gpu_allocation",
        "gpu_memory",
        Confidence::Likely,
        Some("diag.cause.gpuAllocation"),
        Remedy::Memory,
    ),
];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if !e.computing()
        || matches!(
            e.context.backend,
            Some(Backend::Cpu | Backend::Vulkan | Backend::Dml)
        )
    {
        return None;
    }
    match pass {
        Pass::Exception if text.exception("torch.cuda.outofmemoryerror") => Some(&RULES[0]),
        Pass::Text if text.has("cuda out of memory") => Some(&RULES[0]),
        Pass::Text if text.has("cublas_status_alloc_failed") => Some(&RULES[1]),
        _ => None,
    }
}
