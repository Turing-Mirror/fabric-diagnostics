use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Backend, Confidence, Evidence};

pub(super) const RULES: &[Rule] = &[
    Rule::new(
        "diag.cuda_driver_missing",
        "cuda_driver",
        Confidence::Confirmed,
        Some("diag.cause.driverMissing"),
        Remedy::Driver,
    ),
    Rule::new(
        "diag.cuda_driver_old",
        "cuda_driver",
        Confidence::Confirmed,
        Some("diag.cause.driverOld"),
        Remedy::Driver,
    ),
    Rule::new(
        "diag.torch_cpu_only",
        "cuda_driver",
        Confidence::Confirmed,
        Some("diag.cause.torchCpuOnly"),
        Remedy::Runtime,
    ),
];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    if pass != Pass::Text
        || !e.computing()
        || matches!(
            e.context.backend,
            Some(Backend::Cpu | Backend::Vulkan | Backend::Dml)
        )
    {
        return None;
    }
    if text.has("found no nvidia driver") {
        Some(&RULES[0])
    } else if text.any(&[
        "the nvidia driver on your system is too old",
        "cuda driver version is insufficient",
    ]) {
        Some(&RULES[1])
    } else if text.has("torch not compiled with cuda enabled") {
        Some(&RULES[2])
    } else {
        None
    }
}
