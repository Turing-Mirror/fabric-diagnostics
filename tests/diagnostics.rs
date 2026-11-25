// Inline evidence below is labelled constructed. Rule fixtures carry their own labels and source notes.
use fabric_diagnostics::{
    diagnose, locales, rules, Action, Backend, Confidence, Context, Counts, Diagnostic,
    DownloadFilter, Evidence, Feature, Outcome, Precision,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Label {
    RealLog,
    UpstreamSource,
    Constructed,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Polarity {
    Positive,
    Negative,
}

#[derive(Debug, Deserialize)]
struct Expected {
    code: String,
    confidence: Confidence,
}

#[derive(Debug, Deserialize)]
struct Fixture {
    name: String,
    rule: String,
    polarity: Polarity,
    label: Label,
    source: String,
    evidence: Evidence,
    expected: Expected,
}

fn fixtures() -> Vec<Fixture> {
    serde_json::from_str(include_str!("fixtures/rules.json")).expect("valid, labelled fixture file")
}

fn keys(d: &Diagnostic) -> Vec<&str> {
    std::iter::once(d.title.key.as_str())
        .chain(d.cause.iter().map(|m| m.key.as_str()))
        .chain(d.steps.iter().map(|m| m.key.as_str()))
        .collect()
}

#[test]
fn every_enabled_rule_has_labelled_positive_and_negative_evidence() {
    let cases = fixtures();
    let catalog = rules::catalog();
    let codes: BTreeSet<_> = catalog.iter().map(|r| r.code).collect();
    assert_eq!(codes.len(), catalog.len(), "duplicate rule code");
    let mut names = BTreeSet::new();
    for case in &cases {
        assert!(names.insert(&case.name), "duplicate fixture name");
        assert!(
            codes.contains(case.rule.as_str()),
            "fixture for unregistered rule"
        );
        assert!(!case.source.trim().is_empty(), "source note is required");
        assert!(matches!(
            case.label,
            Label::RealLog | Label::UpstreamSource | Label::Constructed
        ));
        let d = diagnose(&case.evidence);
        assert_eq!(d.code, case.expected.code, "{}", case.name);
        assert_eq!(d.confidence, case.expected.confidence, "{}", case.name);
        assert_eq!(
            d.detail.text, case.evidence.text,
            "raw evidence must stay intact"
        );
        assert_eq!(d.error_id, case.evidence.error_id);
        assert!(d.is_failure());
        assert_eq!(d.steps.last().unwrap().key, "diag.step.copyAndCommunity");
        if case.polarity == Polarity::Positive {
            assert_eq!(d.code, case.rule);
        } else {
            assert_ne!(d.code, case.rule);
        }
    }
    for code in codes {
        assert!(
            cases
                .iter()
                .any(|c| c.rule == code && c.polarity == Polarity::Positive),
            "{code}: no positive sample"
        );
        assert!(
            cases
                .iter()
                .any(|c| c.rule == code && c.polarity == Polarity::Negative),
            "{code}: no negative sample"
        );
    }
}

#[test]
fn exact_v1_wire_shape_and_lowercase_feature_names() {
    let mut e = Evidence::new(Feature::RealtimeVoiceChange, "caller/error/17");
    e.stage = Some("stream".into());
    e.source_code = Some("old.message".into());
    e.job_id = Some("job-17".into());
    e.attempt = Some(2);
    e.log_ref = Some("run/17/2".into());
    e.truncated = true;
    e.text = "Unclassified failure".into();
    let d = diagnose(&e);
    let value = serde_json::to_value(&d).unwrap();
    let object = value.as_object().unwrap();
    let expected: BTreeSet<_> = [
        "schema",
        "error_id",
        "scope",
        "code",
        "source_code",
        "confidence",
        "title",
        "cause",
        "steps",
        "actions",
        "detail",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(object.keys().cloned().collect::<BTreeSet<_>>(), expected);
    assert_eq!(value["schema"], 1);
    assert_eq!(
        value["scope"],
        json!({"feature":"realtimevoicechange","stage":"stream","job_id":"job-17","attempt":2})
    );
    assert_eq!(value["cause"], Value::Null);
    assert_eq!(
        value["detail"],
        json!({"text":"Unclassified failure","log_ref":"run/17/2","truncated":true})
    );
    assert_eq!(value["source_code"], "old.message");
    let names: Vec<_> = Feature::ALL
        .into_iter()
        .map(|f| serde_json::to_value(f).unwrap())
        .collect();
    assert_eq!(
        names,
        json!([
            "training",
            "synthesis",
            "annotation",
            "separation",
            "voicechange",
            "realtimevoicechange",
            "recording",
            "tts",
            "download",
            "update",
            "provision",
            "enginestart",
            "importexport",
            "store",
            "settings",
            "other"
        ])
        .as_array()
        .unwrap()
        .to_vec()
    );
    let decoded: Diagnostic = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, d);
}

#[test]
fn action_protocol_is_closed_and_always_has_a_params_object() {
    let actions = [
        Action::OpenDownloads {
            filter: DownloadFilter::All,
        },
        Action::OpenHelp {
            section: "train".into(),
        },
        Action::StartProvision {},
        Action::EditTrainingCopy {
            job_id: "job-1".into(),
            stage: "sovits".into(),
            current: 4,
            suggested: 2,
        },
        Action::OpenDeviceSettings {},
        Action::OpenPerformanceOptions {},
        Action::OpenCommunity {},
        Action::OpenStorageCleanup {},
        Action::CopyError {},
        Action::OpenLog {},
    ];
    for action in actions {
        let value = serde_json::to_value(&action).unwrap();
        assert_eq!(value.as_object().unwrap().len(), 2);
        assert!(value["id"].is_string());
        assert!(value["params"].is_object());
        assert_eq!(serde_json::from_value::<Action>(value).unwrap(), action);
    }
    assert!(serde_json::from_value::<Action>(
        json!({"id":"run_shell","params":{"command":"anything"}})
    )
    .is_err());
    assert!(serde_json::from_value::<Action>(
        json!({"id":"copy_error","params":{"command":"anything"}})
    )
    .is_err());
}

fn oom(stage: &str) -> Evidence {
    Evidence {
        feature: Feature::Training,
        stage: Some(stage.into()),
        text: "torch.cuda.OutOfMemoryError: CUDA out of memory".into(),
        job_id: Some("failed-job".into()),
        error_id: "failed-job/2/oom".into(),
        context: Context {
            backend: Some(Backend::Cuda),
            ..Context::default()
        },
        ..Evidence::default()
    }
}

#[test]
fn batch_recommendation_uses_only_the_effective_batch_for_the_failed_stage() {
    for batch in [
        None,
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(u32::MAX),
    ] {
        let mut e = oom("sovits");
        e.source_params.insert("batch".into(), json!(99));
        e.context.batch = batch.map(|n| BTreeMap::from([("sovits".into(), n)]));
        let d = diagnose(&e);
        let edit = d.actions.iter().find_map(|a| match a {
            Action::EditTrainingCopy {
                job_id,
                stage,
                current,
                suggested,
            } => Some((job_id, stage, *current, *suggested)),
            _ => None,
        });
        if let Some(current) = batch.filter(|n| *n > 1) {
            let (job_id, stage, actual, suggested) = edit.expect("editable known batch");
            assert_eq!(job_id, "failed-job");
            assert_eq!(stage, "sovits");
            assert_eq!(actual, current);
            assert_eq!(suggested, (current / 2).max(1));
            let step = d
                .steps
                .iter()
                .find(|s| s.key == "diag.step.reduceBatchGsv")
                .unwrap();
            assert_eq!(step.params["current"], current);
            assert_eq!(step.params["suggested"], suggested);
            assert!(keys(&d).contains(&"diag.step.submitEdited"));
        } else {
            assert!(edit.is_none(), "unknown, zero or one must never be reduced");
            assert!(!keys(&d).contains(&"diag.step.reduceBatchGsv"));
        }
    }
    let mut wrong_stage = oom("sovits");
    wrong_stage.context.batch = Some(BTreeMap::from([("gpt".into(), 8)]));
    assert!(!diagnose(&wrong_stage)
        .actions
        .iter()
        .any(|a| matches!(a, Action::EditTrainingCopy { .. })));
    for stage in ["gpt", "train"] {
        let mut e = oom(stage);
        e.context.batch = Some(BTreeMap::from([(stage.into(), 3)]));
        let d = diagnose(&e);
        let key = if stage == "train" {
            "diag.step.reduceBatchRvc"
        } else {
            "diag.step.reduceBatchGsv"
        };
        assert!(keys(&d).contains(&key));
    }
    let mut no_job = oom("sovits");
    no_job.job_id = None;
    no_job.context.batch = Some(BTreeMap::from([("sovits".into(), 4)]));
    let d = diagnose(&no_job);
    assert!(
        keys(&d).contains(&"diag.step.reduceBatchGsv"),
        "manual steps still work"
    );
    assert!(!d
        .actions
        .iter()
        .any(|a| matches!(a, Action::EditTrainingCopy { .. })));
}

#[test]
fn stale_other_stage_and_non_error_text_never_become_current_oom() {
    let old_log = "torch.cuda.OutOfMemoryError: CUDA out of memory";
    let mut e = Evidence::new(Feature::Training, "new-attempt");
    e.stage = Some("gpt".into());
    e.text = "The current worker exited without an explanation.".into();
    e.log_ref = Some(format!("old-log-not-read/{old_log}"));
    assert_eq!(
        diagnose(&e).code,
        "diag.unknown",
        "log_ref is opaque and is never read"
    );
    e.text = old_log.into();
    e.context.text_stage = Some("sovits".into());
    assert_eq!(diagnose(&e).code, "diag.unknown", "wrong text provenance");
    e.context.text_stage = None;
    e.text = format!("[stage=sovits]\n{old_log}\n[stage=gpt]\nThe current step failed.");
    assert_eq!(
        diagnose(&e).code,
        "diag.unknown",
        "tagged other-stage blocks are ignored"
    );
    e.text = format!("[stage=gpt]\n{old_log}");
    assert_eq!(diagnose(&e).code, "diag.oom_gpu");
    for prefix in [
        "INFO: ",
        "WARNING: ",
        "[WARN] ",
        "filename: ",
        "path: ",
        "request: ",
        "input=",
    ] {
        e.text = format!("{prefix}{old_log}\nThe current step failed.");
        assert_eq!(
            diagnose(&e).code,
            "diag.unknown",
            "metadata or warning: {prefix}"
        );
    }
}

#[test]
fn startup_without_json_and_root_error_precedence() {
    let mut e = Evidence::new(Feature::EngineStart, "startup-before-json");
    e.text =
        "OSError: [WinError 1455] Error loading a required DLL or one of its dependencies.".into();
    assert_eq!(diagnose(&e).code, "diag.paging_file");
    e.os_error = Some(5);
    assert_eq!(
        diagnose(&e).code,
        "diag.access_denied",
        "structured root error outranks conflicting text"
    );
    let mut gpu = oom("sovits");
    gpu.os_error = Some(112);
    assert_eq!(
        diagnose(&gpu).code,
        "diag.disk_full",
        "structured write failure outranks a raw GPU phrase"
    );
    gpu.os_error = None;
    gpu.context.backend = Some(Backend::Cpu);
    assert_eq!(
        diagnose(&gpu).code,
        "diag.unknown",
        "actual CPU operation contradicts CUDA text"
    );
    gpu.context.backend = None;
    gpu.text = "The subprocess exited.".into();
    gpu.source_code = Some("train.oom".into());
    gpu.exit_code = Some(1);
    assert_eq!(
        diagnose(&gpu).code,
        "diag.unknown",
        "legacy OOM heuristic is not proof"
    );
}

#[test]
fn explicit_success_cancellation_and_partial_counts_are_distinct() {
    let mut e = Evidence::new(Feature::EngineStart, "faiss-fallback");
    e.text = "Could not load library with AVX2 support due to: ImportError: DLL load failed\nSuccessfully loaded faiss.".into();
    e.exit_code = Some(0);
    e.context.outcome = Some(Outcome::Succeeded);
    let d = diagnose(&e);
    assert_eq!(d.code, "diag.recovered");
    assert!(!d.is_failure());
    assert!(d.actions.is_empty() && d.steps.is_empty());
    e.context.outcome = Some(Outcome::Cancelled);
    e.text = "A cancelled job may still have old error text in its slice.".into();
    let cancelled = diagnose(&e);
    assert_eq!(cancelled.code, "diag.cancelled");
    assert!(!cancelled.is_failure());
    assert!(cancelled.steps.is_empty());
    e.context.outcome = Some(Outcome::Partial);
    e.context.counts = Some(Counts {
        total: 7,
        succeeded: 4,
        failed: 2,
        skipped: 1,
    });
    e.context.retry_safe = Some(false);
    let partial = diagnose(&e);
    assert_eq!(partial.code, "diag.partial_failure");
    assert!(partial.is_failure());
    assert_eq!(
        partial.title.params,
        serde_json::from_value(json!({"total":7,"succeeded":4,"failed":2,"skipped":1})).unwrap()
    );
    assert!(!keys(&partial).contains(&"diag.step.retryFailed"));
    e.context.outcome = Some(Outcome::Succeeded);
    assert_eq!(
        diagnose(&e).code,
        "diag.partial_failure",
        "failure counts override inconsistent aggregate success"
    );
}

#[test]
fn unknown_titles_cover_every_feature_and_training_stage_without_leaking_scripts() {
    for feature in Feature::ALL {
        let mut e = Evidence::new(feature, "unknown");
        e.text = "raw traceback and exit code 1".into();
        e.exit_code = Some(1);
        let d = diagnose(&e);
        assert_eq!(d.code, "diag.unknown");
        assert_eq!(d.confidence, Confidence::Unknown);
        assert!(d.cause.is_none());
        assert!(d.title.key.starts_with("diag.title."));
        assert!(d.title.params.is_empty());
        assert_eq!(
            keys(&d).contains(&"diag.step.retry"),
            feature == Feature::Download
        );
    }
    for (stage, key) in [
        ("sovits", "diag.title.trainingSovits"),
        ("gpt", "diag.title.trainingGpt"),
        ("format", "diag.title.trainingFormat"),
        ("prepare", "diag.title.trainingPrepare"),
    ] {
        let mut e = Evidence::new(Feature::Training, stage);
        e.stage = Some(stage.into());
        assert_eq!(diagnose(&e).title.key, key);
    }
    let mut e = Evidence::new(Feature::Training, "unknown-stage");
    e.stage = Some("s1_train.py".into());
    assert_eq!(diagnose(&e).title.key, "diag.title.training");
    e.context.retry_safe = Some(true);
    assert!(keys(&diagnose(&e)).contains(&"diag.step.retry"));
    e.context.retry_safe = Some(false);
    e.job_id = Some("failed-job".into());
    assert!(!keys(&diagnose(&e)).contains(&"diag.step.retry"));
}

#[test]
fn network_statuses_and_signatures_do_not_use_the_old_shortcuts() {
    for text in ["HTTP 404", "status 404", "status: 404", "http status=404"] {
        let mut e = Evidence::new(Feature::Download, "http-status");
        e.text = text.into();
        assert_eq!(diagnose(&e).code, "diag.http_not_found", "{text}");
        e.http_status = Some(403);
        assert_eq!(diagnose(&e).code, "diag.http_auth");
    }
    let mut e = Evidence::new(Feature::Download, "file-signature");
    e.text = "signature verification failed".into();
    assert_eq!(
        diagnose(&e).code,
        "diag.unknown",
        "ambiguous TLS/file signature"
    );
    e.context.operation = Some(fabric_diagnostics::Operation::VerifyResource);
    assert_eq!(diagnose(&e).code, "diag.download_hash");
    e.context.operation = None;
    e.text = "error sending request".into();
    assert_eq!(diagnose(&e).code, "diag.unknown");
    for (status, code) in [
        (401, "diag.http_auth"),
        (410, "diag.http_not_found"),
        (408, "diag.network_timeout"),
        (429, "diag.http_rate_limit"),
        (500, "diag.http_server"),
    ] {
        e.http_status = Some(status);
        assert_eq!(diagnose(&e).code, code);
    }
}

#[test]
fn unproven_library_gpu_and_path_hypotheses_stay_disabled() {
    for text in [
        "ModuleNotFoundError: No module named 'fairseq'",
        "fairseq dataclass configuration failed",
        "Illegal byte sequence",
        "File could not be opened: F:/中文/model.pth",
        "GTX 1650 and fp16",
        "WASAPI ASIO PortAudio",
    ] {
        let mut e = Evidence::new(Feature::EngineStart, "unproven");
        e.text = text.into();
        e.context.precision = Some(Precision::Fp16);
        assert_eq!(diagnose(&e).code, "diag.unknown", "{text}");
    }
}

fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split('{')
        .skip(1)
        .filter_map(|s| s.split_once('}').map(|(key, _)| key))
        .collect()
}

#[test]
fn every_recipe_key_exists_in_every_nonempty_locale_and_parameters_match() {
    let required = locales::required_keys();
    let catalogs: Vec<_> = locales::CATALOGS
        .iter()
        .map(|(name, contents)| {
            (
                *name,
                serde_json::from_str::<BTreeMap<String, String>>(contents)
                    .expect("flat string catalog"),
            )
        })
        .collect();
    let reference = &catalogs[0].1;
    let reference_keys: BTreeSet<_> = reference.keys().map(String::as_str).collect();
    assert_eq!(
        reference_keys, required,
        "catalog and all recipe branches must agree"
    );
    for (name, catalog) in &catalogs {
        assert_eq!(
            catalog.keys().map(String::as_str).collect::<BTreeSet<_>>(),
            required,
            "{name}"
        );
        for (key, text) in catalog {
            assert!(!text.trim().is_empty(), "{name}/{key}");
            assert_eq!(
                placeholders(text),
                placeholders(&reference[key]),
                "{name}/{key}"
            );
        }
    }
    let en = &catalogs.iter().find(|(n, _)| *n == "en-US").unwrap().1;
    for (name, catalog) in &catalogs {
        if !matches!(*name, "zh-CN" | "en-US") {
            assert_ne!(catalog, en, "{name} is still an English placeholder");
        }
    }
    for text in reference.values() {
        assert!(
            !text.contains(['—', '–', '·', '-']),
            "plain Chinese without dashes or middle dots"
        );
        for forbidden in [
            "Traceback",
            "RuntimeError",
            "batch_size",
            "DLL",
            "CUDA",
            "NumPy",
            "faiss",
            "退出码",
            "s1_train",
        ] {
            assert!(
                !text.contains(forbidden),
                "technical details belong outside primary copy"
            );
        }
    }
    for fixture in fixtures() {
        let d = diagnose(&fixture.evidence);
        for m in std::iter::once(&d.title)
            .chain(d.cause.iter())
            .chain(d.steps.iter())
        {
            for placeholder in placeholders(&reference[&m.key]) {
                assert!(
                    m.params.contains_key(placeholder),
                    "{} missing {placeholder}",
                    m.key
                );
            }
        }
    }
}

#[test]
fn recovered_faiss_dll_error_does_not_override_the_later_failure() {
    // upstream_source: RVC-Fabric/Runtime/Lib/site-packages/faiss/loader.py.
    // The enclosing terminal operation and later failure are constructed.
    let recovered = "INFO: Could not load library with AVX2 support due to:\nImportError('DLL load failed')\nINFO: Loading faiss.\nINFO: Successfully loaded faiss.";
    let mut e = Evidence::new(Feature::EngineStart, "failed-after-faiss-recovery");
    e.context.outcome = Some(Outcome::Failed);
    e.context.backend = Some(Backend::Cuda);
    e.text = format!(
        "{recovered}\nRuntimeError: no kernel image is available for execution on the device"
    );
    assert_eq!(diagnose(&e).code, "diag.gpu_unsupported");
    e.text = format!("{recovered}\nThe subsequent startup step failed.");
    assert_eq!(
        diagnose(&e).code,
        "diag.unknown",
        "recovered DLL failure must stay excluded"
    );
    e.text =
        "INFO: Could not load library with AVX2 support due to:\nImportError('DLL load failed')"
            .into();
    assert_eq!(
        diagnose(&e).code,
        "diag.dll_load",
        "without recovery, retain the import evidence"
    );
}

#[test]
fn successful_http_response_does_not_hide_failed_file_verification() {
    let mut e = Evidence::new(Feature::Download, "verification-after-http");
    e.http_status = Some(200);
    e.text = "sha256 mismatch".into();
    assert_eq!(diagnose(&e).code, "diag.download_hash");
    e.text = "HTTP 4040 and status: 4290".into();
    assert_eq!(diagnose(&e).code, "diag.unknown");
    e.http_status = None;
    for text in [
        "HTTP 404.5",
        "operation failed (os error 5.0)",
        "WinError 1455x",
    ] {
        e.text = text.into();
        assert_eq!(
            diagnose(&e).code,
            "diag.unknown",
            "whole numbers only: {text}"
        );
    }
}

#[test]
fn compute_errors_cannot_override_an_explicit_audio_device_operation() {
    let mut e = Evidence::new(Feature::RealtimeVoiceChange, "audio-open");
    e.stage = Some("device_open".into());
    e.context.operation = Some(fabric_diagnostics::Operation::DeviceOpen);
    e.context.backend = Some(Backend::Cuda);
    e.text = "A previous component reported CUDA out of memory\nPortAudioError: Device unavailable"
        .into();
    assert_eq!(diagnose(&e).code, "diag.device_unavailable");
}
