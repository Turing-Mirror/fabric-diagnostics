use super::{Pass, Rule};
use crate::evidence::FailureText;
use crate::recipes::Remedy;
use crate::{Confidence, Evidence, Feature, Operation};

pub(super) const RULES: &[Rule] = &[
    Rule::new(
        "diag.sample_rate",
        "audio_device",
        Confidence::Confirmed,
        Some("diag.cause.sampleRate"),
        Remedy::SampleRate,
    ),
    Rule::new(
        "diag.audio_channels",
        "audio_device",
        Confidence::Confirmed,
        Some("diag.cause.channels"),
        Remedy::Devices,
    ),
    Rule::new(
        "diag.device_missing",
        "audio_device",
        Confidence::Confirmed,
        Some("diag.cause.deviceMissing"),
        Remedy::Devices,
    ),
    Rule::new(
        "diag.device_unavailable",
        "audio_device",
        Confidence::Likely,
        Some("diag.cause.deviceUnavailable"),
        Remedy::Devices,
    ),
    Rule::new(
        "diag.mic_permission",
        "audio_device",
        Confidence::Likely,
        Some("diag.cause.micPermission"),
        Remedy::MicPermission,
    ),
    Rule::new(
        "diag.audio_host",
        "audio_device",
        Confidence::Unknown,
        None,
        Remedy::Devices,
    ),
];

pub(super) fn detect(e: &Evidence, text: &FailureText, pass: Pass) -> Option<&'static Rule> {
    let feature = matches!(
        e.feature,
        Feature::Recording | Feature::RealtimeVoiceChange | Feature::EngineStart
    ) || (e.feature == Feature::VoiceChange && e.stage_is(&["record"]));
    if pass != Pass::Text
        || !feature
        || !crate::evidence::operation(
            e,
            Operation::DeviceOpen,
            &["record", "devices", "device_open", "stream", "audio"],
        )
    {
        return None;
    }
    if text.has("invalid sample rate") {
        Some(&RULES[0])
    } else if text.has("invalid number of channels") {
        Some(&RULES[1])
    } else if text.has("invalid device") {
        Some(&RULES[2])
    } else if text.has("device unavailable") {
        Some(&RULES[3])
    } else if text.any(&["e_accessdenied", "0x80070005", "access is denied"]) {
        // WASAPI returns E_ACCESSDENIED when Windows privacy settings block
        // desktop apps from the microphone.
        Some(&RULES[4])
    } else if text.any(&["audclnt_e_device_in_use", "mmsyserr_allocated"]) {
        Some(&RULES[3])
    } else if text.has("unanticipated host error") {
        Some(&RULES[5])
    } else {
        None
    }
}
