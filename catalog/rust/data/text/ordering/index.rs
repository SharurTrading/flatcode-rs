modules! {
    "data.natural_ascii_cmp@0.1.0" => "natural_ascii_cmp.rs" {
        binding: stringify!(use app_components::natural_ascii_cmp::natural_ascii_cmp;),
        interface: "natural_ascii_cmp(left: &str, right: &str) -> std::cmp::Ordering",
        name: "Natural ASCII cmp",
        purpose: "Compare strings with ASCII numeric runs ordered by numeric magnitude without parsing into fixed-width integers.",
        assumption: "Non-digit runs compare by raw UTF-8 byte order; equal numeric values prefer shorter digit runs.",
        example: "natural_ascii_cmp(&left, &right)",
        requires: &[],
        aliases: &["natural ascii cmp"],
    }
    "data.first_available_numbered_label@0.1.0" => "first_available_numbered_label.rs" {
        binding: stringify!(use app_components::first_available_numbered_label::first_available_numbered_label;),
        interface: "first_available_numbered_label(base: &str, separator: &str, existing: &[&str], max_suffix: u64) -> Option<String>",
        name: "First available numbered label",
        purpose: "Choose a deterministic unused label using an optional positive numeric suffix.",
        assumption: "An unused base label wins immediately; otherwise suffix search is bounded by `max_suffix`; comparisons are exact.",
        example: "first_available_numbered_label(&base, &separator, &existing, max_suffix)",
        requires: &[],
        aliases: &["first available numbered label"],
    }
}
