//! Enabled diagnosis catalog. Each category owns its matching logic.
//! Unsupported hypotheses are documented, rather than installed as empty rules.

mod audio_decode;
mod audio_device;
mod cuda_arch;
mod cuda_driver;
mod dataset;
pub(crate) mod faiss;
mod ffmpeg;
mod filesystem;
mod gpu_memory;
mod installer;
mod memory;
mod models;
mod native_crash;
mod network;
mod numpy;
pub(crate) mod outcome;
mod paging;
mod port;
mod precision;
mod runtime;

use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pass {
    Structured,
    Exception,
    Text,
}

#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub code: &'static str,
    pub category: &'static str,
    pub confidence: Confidence,
    pub cause_key: Option<&'static str>,
    pub(crate) remedy: Remedy,
}

impl Rule {
    const fn new(
        code: &'static str,
        category: &'static str,
        confidence: Confidence,
        cause_key: Option<&'static str>,
        remedy: Remedy,
    ) -> Self {
        Self {
            code,
            category,
            confidence,
            cause_key,
            remedy,
        }
    }
}

pub fn catalog() -> Vec<&'static Rule> {
    [
        paging::RULES,
        filesystem::RULES,
        gpu_memory::RULES,
        memory::RULES,
        runtime::RULES,
        numpy::RULES,
        cuda_arch::RULES,
        cuda_driver::RULES,
        models::RULES,
        dataset::RULES,
        audio_decode::RULES,
        ffmpeg::RULES,
        audio_device::RULES,
        native_crash::RULES,
        port::RULES,
        precision::RULES,
        network::RULES,
        installer::RULES,
    ]
    .into_iter()
    .flatten()
    .collect()
}

type Detector = fn(&Evidence, &FailureText, Pass) -> Option<&'static Rule>;

pub(crate) fn find(e: &Evidence, text: &FailureText) -> Option<&'static Rule> {
    let detectors: &[Detector] = &[
        installer::detect,
        paging::detect,
        filesystem::detect,
        network::detect,
        port::detect,
        ffmpeg::detect,
        models::detect,
        dataset::detect,
        runtime::detect,
        native_crash::detect,
        numpy::detect,
        gpu_memory::detect,
        memory::detect,
        cuda_arch::detect,
        cuda_driver::detect,
        precision::detect,
        audio_decode::detect,
        audio_device::detect,
    ];
    // All structured failures precede exception classes, which precede bounded phrases.
    // Paging-file evidence precedes the DLL wrapper. Execution outcome is handled earlier.
    for pass in [Pass::Structured, Pass::Exception, Pass::Text] {
        for detect in detectors {
            if let Some(rule) = detect(e, text, pass) {
                return Some(rule);
            }
        }
    }
    None
}
