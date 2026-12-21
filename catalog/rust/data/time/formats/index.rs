modules! {
    "data.parse_elapsed_hms@0.1.0" => "parse_elapsed_hms.rs" {
        binding: stringify!(use app_components::parse_elapsed_hms::parse_elapsed_hms;),
        interface: "parse_elapsed_hms(text: &str) -> Option<u64>",
        name: "Parse elapsed hms",
        purpose: "Parse elapsed time in hours:MM:SS notation without resetting at a day boundary.",
        assumption: "Hours contain one or more ASCII digits; minute and second fields contain exactly two digits in 00..59.",
        example: "parse_elapsed_hms(&text)",
        requires: &[],
        aliases: &["parse elapsed hms"],
    }
    "data.format_elapsed_hms@0.1.0" => "format_elapsed_hms.rs" {
        binding: stringify!(use app_components::format_elapsed_hms::format_elapsed_hms;),
        interface: "format_elapsed_hms(seconds: u64) -> String",
        name: "Format elapsed hms",
        purpose: "Format elapsed seconds with unbounded hours and two-digit minute and second components.",
        assumption: "Does not reset hours at midnight.",
        example: "format_elapsed_hms(seconds)",
        requires: &[],
        aliases: &["format elapsed hms"],
    }
    "data.clock_time@0.1.0" => "clock_time.rs" {
        binding: stringify!(use app_components::clock_time::ClockTime;),
        interface: "ClockTime::try_from(u32), FromStr, Display, seconds()",
        name: "Clock time",
        purpose: "Represent a validated time of day with exact seconds-since-midnight storage and canonical clock text.",
        assumption: "Valid time lies before 86400 seconds; parsing requires ASCII HH:MM:SS fields; leap seconds and timezone semantics are outside this representation.",
        example: "ClockTime::try_from(seconds)",
        requires: &[],
        aliases: &["clock time"],
    }
}
