modules! {
    "backend.layered_setting@0.1.0" => "layered_setting.rs" {
        binding: stringify!(use app_components::layered_setting::LayeredSetting;),
        interface: "LayeredSetting<T>::Inherit, Set(value), Clear, overlay(higher), resolve(parent:Option<T>)->Option<T>",
        name: "Layered setting",
        purpose: "Represent explicit configuration inheritance, assignment and clearing as distinct generic owned states.",
        assumption: "Layer precedence is provided by the caller; a higher explicit value or clear overrides lower state, while inheritance preserves it.",
        example: "LayeredSetting::Set(value)",
        requires: &[],
        aliases: &["layered setting"],
    }
    "backend.validated_setting@0.1.0" => "validated_setting.rs" {
        binding: stringify!(use app_components::validated_setting::ValidatedSetting;),
        interface: "ValidatedSetting::new(initial, validate), get(), try_set(new_value) -> Result<T, InvalidSetting<T, E>>",
        name: "Validated setting",
        purpose: "Hold a setting that can only ever contain values its validator accepts.",
        assumption: "The initial value is validated too. A rejected update keeps the current value and returns the rejected one.",
        example: "Reject an out-of-range port setting without losing the working one.",
        requires: &[],
        aliases: &["validated setting", "checked configuration", "setting guard"],
    }
    "backend.config_diff@0.1.0" => "config_diff.rs" {
        binding: stringify!(use app_components::config_diff::diff_config;),
        interface: "diff_config(old, new) -> ConfigDiff, has_changes(old, new) -> bool",
        name: "Configuration diff",
        purpose: "Compare two sorted key-value snapshots into added, removed, and changed entries.",
        assumption: "Both inputs are sorted by unique key; the merge trusts that order.",
        example: "Report exactly what a configuration reload changed.",
        requires: &[],
        aliases: &["config diff", "configuration changes", "snapshot compare"],
    }
}
