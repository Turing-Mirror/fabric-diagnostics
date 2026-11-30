use crate::{
    Action, Confidence, Detail, Diagnostic, DownloadFilter, Evidence, Feature, Map, Message, Scope,
};
use serde_json::json;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Remedy {
    Paging,
    Disk,
    Locked,
    Permission,
    Memory,
    Runtime,
    Driver,
    Model,
    ModelArchive,
    Downloads,
    Dataset,
    AudioFile,
    SampleRate,
    Devices,
    Engine,
    Port,
    Redownload,
    Network,
    Tls,
    RefreshResource,
    Access,
    Wait,
    MicPermission,
    Vbcable,
}

pub(crate) const EXTRA_KEYS: &[&str] = &[
    "diag.cause.unknown",
    "diag.title.cancelled",
    "diag.title.recovered",
    "diag.title.partial",
    "diag.title.partialCounts",
    "diag.step.retry",
    "diag.step.failedItems",
    "diag.step.retryFailed",
    "diag.step.copyAndCommunity",
    "diag.step.closeApps",
    "diag.step.reduceBatchRvc",
    "diag.step.reduceBatchGsv",
    "diag.step.submitEdited",
    "diag.step.trainHelp",
    "diag.step.clearDiskKnown",
    "diag.step.clearDisk",
    "diag.step.modelLocal",
    "diag.step.refreshUpdate",
];

impl Remedy {
    pub(crate) fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Paging => &[
                "diag.step.closeApps",
                "diag.step.pagingOpen",
                "diag.step.paging",
            ],
            Self::Disk => &["diag.step.clearDisk", "diag.step.clearDiskKnown"],
            Self::Locked => &["diag.step.closeFile"],
            Self::Permission => &["diag.step.permission"],
            Self::Memory => &[
                "diag.step.closeApps",
                "diag.step.reduceBatchRvc",
                "diag.step.reduceBatchGsv",
                "diag.step.submitEdited",
                "diag.step.trainHelp",
            ],
            Self::Runtime => &["diag.step.runtime"],
            Self::Driver => &["diag.step.driver", "diag.step.engineHelp"],
            Self::Model => &["diag.step.downloads", "diag.step.modelLocal"],
            Self::ModelArchive => &["diag.step.modelArchive"],
            Self::Downloads => &["diag.step.downloads"],
            Self::Dataset => &["diag.step.dataset"],
            Self::AudioFile => &["diag.step.audioFile"],
            Self::SampleRate => &["diag.step.devices", "diag.step.sampleRate"],
            Self::Devices => &["diag.step.devices"],
            Self::MicPermission => &["diag.step.micPermission", "diag.step.devices"],
            Self::Vbcable => &["diag.step.vbcableRetry"],
            Self::Engine => &["diag.step.engineHelp"],
            Self::Port => &["diag.step.port"],
            Self::Redownload => &["diag.step.redownload"],
            Self::Network => &["diag.step.network"],
            Self::Tls => &["diag.step.tls", "diag.step.network"],
            Self::RefreshResource => &["diag.step.refreshResource", "diag.step.refreshUpdate"],
            Self::Access => &["diag.step.access"],
            Self::Wait => &["diag.step.wait"],
        }
    }
}

pub(crate) fn title_key(feature: Feature, stage: Option<&str>) -> &'static str {
    if feature == Feature::Training {
        match stage.map(str::to_ascii_lowercase).as_deref() {
            Some("sovits") => return "diag.title.trainingSovits",
            Some("gpt") => return "diag.title.trainingGpt",
            Some("format") => return "diag.title.trainingFormat",
            Some("prepare") => return "diag.title.trainingPrepare",
            _ => {}
        }
    }
    match feature {
        Feature::Training => "diag.title.training",
        Feature::Synthesis => "diag.title.synthesis",
        Feature::Annotation => "diag.title.annotation",
        Feature::Separation => "diag.title.separation",
        Feature::VoiceChange => "diag.title.voicechange",
        Feature::RealtimeVoiceChange => "diag.title.realtimevoicechange",
        Feature::Recording => "diag.title.recording",
        Feature::Tts => "diag.title.tts",
        Feature::Download => "diag.title.download",
        Feature::Update => "diag.title.update",
        Feature::Provision if stage.is_some_and(|s| s.eq_ignore_ascii_case("vbcable")) => {
            "diag.title.provisionVbcable"
        }
        Feature::Provision => "diag.title.provision",
        Feature::EngineStart => "diag.title.enginestart",
        Feature::ImportExport => "diag.title.importexport",
        Feature::Store => "diag.title.store",
        Feature::Settings => "diag.title.settings",
        Feature::Other => "diag.title.other",
    }
}

pub(crate) fn base(e: &Evidence) -> Diagnostic {
    let mut title = Message::new(title_key(e.feature, e.stage.as_deref()));
    if let Some(counts) = &e.context.counts {
        title.params = params(json!({
            "total": counts.total, "succeeded": counts.succeeded,
            "failed": counts.failed, "skipped": counts.skipped
        }));
    }
    Diagnostic {
        schema: 1,
        error_id: e.error_id.clone(),
        scope: Scope {
            feature: e.feature,
            stage: e.stage.clone(),
            job_id: e.job_id.clone(),
            attempt: e.attempt,
        },
        code: "diag.unknown".into(),
        source_code: e.source_code.clone(),
        confidence: Confidence::Unknown,
        title,
        cause: None,
        steps: Vec::new(),
        actions: Vec::new(),
        detail: Detail {
            text: e.text.clone(),
            log_ref: e.log_ref.clone(),
            truncated: e.truncated,
        },
    }
}

fn params(value: serde_json::Value) -> Map {
    match value {
        serde_json::Value::Object(map) => map,
        _ => unreachable!("recipe parameters are object literals"),
    }
}

fn help(e: &Evidence) -> Action {
    Action::OpenHelp {
        section: if e.feature == Feature::Training {
            "train"
        } else {
            ""
        }
        .into(),
    }
}

fn download(e: &Evidence) -> Action {
    Action::OpenDownloads {
        filter: if e.source_is(&["train.rmvpe_missing", "train.mute_missing"]) {
            DownloadFilter::Train
        } else {
            DownloadFilter::All
        },
    }
}

fn step(d: &mut Diagnostic, key: &'static str) {
    d.steps.push(Message::new(key));
}

pub(crate) fn apply(remedy: Remedy, e: &Evidence, d: &mut Diagnostic) {
    match remedy {
        Remedy::Memory => {
            step(d, "diag.step.closeApps");
            let stage = e.stage.as_deref().map(str::to_ascii_lowercase);
            let batch = stage
                .as_deref()
                .and_then(|stage| e.context.batch.as_ref()?.get(stage).copied());
            if e.feature == Feature::Training && e.stage_is(&["train", "sovits", "gpt"]) {
                if let (Some(stage), Some(current)) = (stage, batch.filter(|n| *n > 1)) {
                    let suggested = (current / 2).max(1);
                    let mut message = Message::new(if stage == "train" {
                        "diag.step.reduceBatchRvc"
                    } else {
                        "diag.step.reduceBatchGsv"
                    });
                    message.params = params(json!({"current": current, "suggested": suggested}));
                    d.steps.push(message);
                    step(d, "diag.step.submitEdited");
                    if let Some(job_id) = e.job_id.as_ref().filter(|id| !id.is_empty()) {
                        d.actions.push(Action::EditTrainingCopy {
                            job_id: job_id.clone(),
                            stage,
                            current,
                            suggested,
                        });
                    }
                } else {
                    step(d, "diag.step.trainHelp");
                }
            }
            d.actions.push(help(e));
        }
        Remedy::Paging => {
            step(d, "diag.step.closeApps");
            step(d, "diag.step.pagingOpen");
            step(d, "diag.step.paging");
            d.actions.push(Action::OpenPerformanceOptions {});
        }
        Remedy::Disk => {
            let disk = e.context.target_disk_path.as_deref().and_then(|path| {
                let bytes = path.as_bytes();
                (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
                    .then(|| path[..2].to_ascii_uppercase())
            });
            if let Some(disk) = disk {
                let mut message = Message::new("diag.step.clearDiskKnown");
                message.params = params(json!({"disk": disk}));
                d.steps.push(message);
                d.actions.push(Action::OpenStorageCleanup {});
            } else {
                step(d, "diag.step.clearDisk");
            }
        }
        Remedy::Locked => step(d, "diag.step.closeFile"),
        Remedy::Permission => step(d, "diag.step.permission"),
        Remedy::Runtime => {
            step(d, "diag.step.runtime");
            d.actions.push(Action::StartProvision {});
        }
        Remedy::Driver => {
            step(d, "diag.step.engineHelp");
            step(d, "diag.step.driver");
            d.actions.push(help(e));
        }
        Remedy::Model => {
            if e.context.resource_id.is_some() {
                step(d, "diag.step.downloads");
                d.actions.push(download(e));
            } else {
                step(d, "diag.step.modelLocal");
                d.actions.push(help(e));
            }
        }
        Remedy::ModelArchive => {
            step(d, "diag.step.modelArchive");
            d.actions.push(Action::OpenHelp {
                section: "train".into(),
            });
        }
        Remedy::Downloads => {
            step(d, "diag.step.downloads");
            d.actions.push(download(e));
        }
        Remedy::Dataset => {
            step(d, "diag.step.dataset");
            d.actions.push(help(e));
        }
        Remedy::AudioFile => step(d, "diag.step.audioFile"),
        Remedy::SampleRate => {
            step(d, "diag.step.devices");
            step(d, "diag.step.sampleRate");
            d.actions.push(Action::OpenDeviceSettings {});
        }
        Remedy::Devices => {
            step(d, "diag.step.devices");
            d.actions.push(Action::OpenDeviceSettings {});
        }
        Remedy::Engine => {
            step(d, "diag.step.engineHelp");
            d.actions.push(help(e));
        }
        Remedy::Port => step(d, "diag.step.port"),
        Remedy::Redownload => step(d, "diag.step.redownload"),
        Remedy::Network => step(d, "diag.step.network"),
        Remedy::Tls => {
            step(d, "diag.step.tls");
            step(d, "diag.step.network");
        }
        Remedy::RefreshResource => step(
            d,
            if e.feature == Feature::Update {
                "diag.step.refreshUpdate"
            } else {
                "diag.step.refreshResource"
            },
        ),
        Remedy::Access => step(d, "diag.step.access"),
        Remedy::MicPermission => {
            step(d, "diag.step.micPermission");
            step(d, "diag.step.devices");
            d.actions.push(Action::OpenDeviceSettings {});
        }
        Remedy::Vbcable => step(d, "diag.step.vbcableRetry"),
        Remedy::Wait => step(d, "diag.step.wait"),
    }
}

pub(crate) fn support(e: &Evidence, d: &mut Diagnostic) {
    step(d, "diag.step.copyAndCommunity");
    d.actions.push(Action::CopyError {});
    d.actions.push(Action::OpenCommunity {});
    if e.log_ref.is_some() {
        d.actions.push(Action::OpenLog {});
    }
}

pub(crate) fn required_keys() -> BTreeSet<&'static str> {
    let mut keys: BTreeSet<_> = EXTRA_KEYS.iter().copied().collect();
    for feature in Feature::ALL {
        keys.insert(title_key(feature, None));
    }
    for stage in ["sovits", "gpt", "format", "prepare"] {
        keys.insert(title_key(Feature::Training, Some(stage)));
    }
    keys.insert(title_key(Feature::Provision, Some("vbcable")));
    for rule in crate::rules::catalog() {
        if let Some(cause) = rule.cause_key {
            keys.insert(cause);
        }
        keys.extend(rule.remedy.keys().iter().copied());
    }
    keys.extend(crate::locales::ACTION_KEYS.iter().copied());
    keys
}
