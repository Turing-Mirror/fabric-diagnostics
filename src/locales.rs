//! Flat locale catalogs for merging into an application's existing i18n resources.
//! Only zh-CN is translated. The other seven catalogs intentionally contain English placeholders.

use std::collections::BTreeSet;

pub const CATALOGS: [(&str, &str); 8] = [
    ("zh-CN", include_str!("../locales/zh-CN.json")),
    ("zh-TW", include_str!("../locales/zh-TW.json")),
    ("en-US", include_str!("../locales/en-US.json")),
    ("ja-JP", include_str!("../locales/ja-JP.json")),
    ("ko-KR", include_str!("../locales/ko-KR.json")),
    ("es-ES", include_str!("../locales/es-ES.json")),
    ("fr-FR", include_str!("../locales/fr-FR.json")),
    ("ru-RU", include_str!("../locales/ru-RU.json")),
];

pub const ACTION_KEYS: [&str; 10] = [
    "diag.action.open_downloads",
    "diag.action.open_help",
    "diag.action.start_provision",
    "diag.action.edit_training_copy",
    "diag.action.open_device_settings",
    "diag.action.open_performance_options",
    "diag.action.open_community",
    "diag.action.open_storage_cleanup",
    "diag.action.copy_error",
    "diag.action.open_log",
];

/// Includes every possible recipe branch, including keys not present in the current diagnosis.
pub fn required_keys() -> BTreeSet<&'static str> {
    crate::recipes::required_keys()
}
