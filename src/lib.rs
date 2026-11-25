#![doc = include_str!("../README.md")]
//! Pure diagnostics: collect current-attempt evidence before localization.
//! This crate performs no I/O and never executes the actions it recommends.

mod evidence;
pub mod locales;
mod recipes;
pub mod rules;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Map = serde_json::Map<String, serde_json::Value>;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Feature {
    Training,
    Synthesis,
    Annotation,
    Separation,
    VoiceChange,
    RealtimeVoiceChange,
    Recording,
    Tts,
    Download,
    Update,
    Provision,
    EngineStart,
    ImportExport,
    Store,
    Settings,
    #[default]
    Other,
}

impl Feature {
    pub const ALL: [Self; 16] = [
        Self::Training,
        Self::Synthesis,
        Self::Annotation,
        Self::Separation,
        Self::VoiceChange,
        Self::RealtimeVoiceChange,
        Self::Recording,
        Self::Tts,
        Self::Download,
        Self::Update,
        Self::Provision,
        Self::EngineStart,
        Self::ImportExport,
        Self::Store,
        Self::Settings,
        Self::Other,
    ];

    pub(crate) fn engine(self) -> bool {
        matches!(
            self,
            Self::Training
                | Self::Synthesis
                | Self::Annotation
                | Self::Separation
                | Self::VoiceChange
                | Self::RealtimeVoiceChange
                | Self::Recording
                | Self::Tts
                | Self::Provision
                | Self::EngineStart
        )
    }

    pub(crate) fn compute(self) -> bool {
        matches!(
            self,
            Self::Training
                | Self::Synthesis
                | Self::Annotation
                | Self::Separation
                | Self::VoiceChange
                | Self::RealtimeVoiceChange
                | Self::Tts
                | Self::EngineStart
        )
    }

    pub(crate) fn network(self) -> bool {
        matches!(
            self,
            Self::Download | Self::Update | Self::Provision | Self::Store
        )
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    Cuda,
    Cpu,
    Vulkan,
    Dml,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Precision {
    Fp16,
    Bf16,
    Fp32,
}

/// The failed operation, not a guess based on a file extension.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    DependencyImport,
    ModelLoad,
    AudioDecode,
    DeviceOpen,
    SocketBind,
    FileRead,
    FileWrite,
    Download,
    VerifyResource,
    Extract,
    Train,
}

/// Caller-owned terminal state. Success means the operation, not merely a process, succeeded.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Failed,
    Succeeded,
    Cancelled,
    Partial,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct Counts {
    pub total: u64,
    pub succeeded: u64,
    pub failed: u64,
    pub skipped: u64,
}

/// All values are optional. None means unknown, never a guessed default.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Context {
    pub backend: Option<Backend>,
    pub precision: Option<Precision>,
    /// Effective batch sizes keyed by canonical stage: sovits, gpt, train.
    pub batch: Option<BTreeMap<String, u32>>,
    pub device_names: Option<Vec<String>>,
    pub sample_rate: Option<u32>,
    pub target_disk_path: Option<String>,
    pub resource_id: Option<String>,
    pub operation: Option<Operation>,
    /// Provenance of the supplied text. A mismatch with Evidence.stage excludes that text.
    pub text_stage: Option<String>,
    pub outcome: Option<Outcome>,
    pub counts: Option<Counts>,
    /// Only true if a user-triggered retry exists and is safe for this operation.
    pub retry_safe: Option<bool>,
    /// Actual executable being spawned; used to distinguish missing ffmpeg from missing input.
    pub executable: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Evidence {
    pub feature: Feature,
    pub stage: Option<String>,
    pub source_code: Option<String>,
    pub source_params: Map,
    /// Untranslated error chain plus this attempt's log slice, never a whole historical log.
    pub text: String,
    pub exit_code: Option<i32>,
    pub os_error: Option<i32>,
    pub http_status: Option<u16>,
    pub context: Context,
    pub error_id: String,
    pub job_id: Option<String>,
    pub attempt: Option<u32>,
    pub log_ref: Option<String>,
    /// Whether the caller already truncated text; diagnose itself never truncates evidence.
    pub truncated: bool,
}

impl Evidence {
    pub fn new(feature: Feature, error_id: impl Into<String>) -> Self {
        Self {
            feature,
            error_id: error_id.into(),
            ..Self::default()
        }
    }

    pub(crate) fn stage_is(&self, stages: &[&str]) -> bool {
        self.stage
            .as_deref()
            .is_some_and(|s| stages.iter().any(|x| s.eq_ignore_ascii_case(x)))
    }

    pub(crate) fn source_is(&self, codes: &[&str]) -> bool {
        self.source_code.as_deref().is_some_and(|s| {
            let code = s.strip_prefix("msg.").unwrap_or(s);
            codes.contains(&code)
        })
    }

    pub(crate) fn computing(&self) -> bool {
        self.feature.compute()
            && !matches!(
                self.context.operation,
                Some(
                    Operation::DeviceOpen
                        | Operation::SocketBind
                        | Operation::FileRead
                        | Operation::FileWrite
                        | Operation::Download
                        | Operation::VerifyResource
                        | Operation::Extract
                )
            )
    }

    pub(crate) fn retry_safe(&self) -> bool {
        self.context.retry_safe.unwrap_or(
            self.feature == Feature::Download
                || (self.feature == Feature::Training && self.job_id.is_some()),
        )
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Confirmed,
    Likely,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Message {
    pub key: String,
    pub params: Map,
}

impl Message {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            params: Map::new(),
        }
    }
}

/// Adjacent tagging preserves the exact v1 {id, params} shape, including empty params.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(
    tag = "id",
    content = "params",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Action {
    OpenDownloads {
        filter: DownloadFilter,
    },
    OpenHelp {
        section: String,
    },
    StartProvision {},
    EditTrainingCopy {
        job_id: String,
        stage: String,
        current: u32,
        suggested: u32,
    },
    OpenDeviceSettings {},
    OpenPerformanceOptions {},
    OpenCommunity {},
    OpenStorageCleanup {},
    CopyError {},
    OpenLog {},
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadFilter {
    All,
    Train,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Scope {
    pub feature: Feature,
    pub stage: Option<String>,
    pub job_id: Option<String>,
    pub attempt: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Detail {
    pub text: String,
    pub log_ref: Option<String>,
    pub truncated: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Diagnostic {
    pub schema: u8,
    pub error_id: String,
    pub scope: Scope,
    pub code: String,
    pub source_code: Option<String>,
    pub confidence: Confidence,
    pub title: Message,
    pub cause: Option<Message>,
    pub steps: Vec<Message>,
    pub actions: Vec<Action>,
    pub detail: Detail,
}

impl Diagnostic {
    /// The v1 wire shape has no severity field; these two codes are non-failure outcomes.
    pub fn is_failure(&self) -> bool {
        !matches!(self.code.as_str(), "diag.cancelled" | "diag.recovered")
    }
}

/// Diagnose current-attempt evidence, without reading logs or changing execution state.
pub fn diagnose(e: &Evidence) -> Diagnostic {
    let text = evidence::FailureText::new(e);
    if let Some(outcome) = rules::outcome::diagnose_outcome(e, &text) {
        return outcome;
    }
    let mut diagnostic = recipes::base(e);
    if let Some(rule) = rules::find(e, &text) {
        diagnostic.code = rule.code.into();
        diagnostic.confidence = rule.confidence;
        diagnostic.cause = rule.cause_key.map(Message::new);
        recipes::apply(rule.remedy, e, &mut diagnostic);
    } else if e.retry_safe() {
        diagnostic.steps.push(Message::new("diag.step.retry"));
    }
    recipes::support(e, &mut diagnostic);
    diagnostic
}
