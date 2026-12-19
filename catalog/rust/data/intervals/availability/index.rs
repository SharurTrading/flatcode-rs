modules! {
    "data.availability@0.1.0" => "availability.rs" {
        binding: stringify!(use app_components::availability::availability;),
        interface: "availability(busy: &[Range<u64>], bounds: Range<u64>) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Free intervals",
        purpose: "Find every maximal free gap between busy intervals within a window.",
        assumption: "Half-open, sorted output. Any reversed input is invalid.",
        example: "Find unused time in one schedule.",
        requires: &["data.coverage@0.1.0", "data.merge_ranges@0.1.0"],
        aliases: &["calendar gaps", "complement", "free time", "idle periods"],
    }
    "data.available_slots@0.1.0" => "available_slots.rs" {
        binding: stringify!(use app_components::available_slots::available_slots;),
        interface: "available_slots(busy: &[Range<u64>], bounds: Range<u64>, duration: NonZeroU64) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Free intervals by duration",
        purpose: "Find maximal gaps long enough for a minimum duration in one busy schedule.",
        assumption: "Half-open intervals. Reject reversed ranges. Keeps entire gaps, in start order.",
        example: "Find free slots that fit a meeting.",
        requires: &["data.availability@0.1.0", "data.merge_ranges@0.1.0"],
        aliases: &[
            "minimum length",
            "available time slots",
            "booking",
            "free windows",
        ],
    }
    "data.common_availability@0.1.0" => "common_availability.rs" {
        binding: stringify!(use app_components::common_availability::common_availability;),
        interface: "common_availability(calendars: &[&[Range<u64>]], bounds: Range<u64>) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Shared free time",
        purpose: "Find sorted maximal free gaps across multiple busy calendars inside a window.",
        assumption: "Half-open. Any reversed input is invalid. Zero calendars leave all nonempty bounds free.",
        example: "Call common_availability(&[&team, &room], start..end) then choose suitable gaps.",
        requires: &["data.availability@0.1.0", "data.merge_ranges@0.1.0"],
        aliases: &[
            "calendar intersection",
            "shared availability",
            "free gaps across calendars",
            "half open intervals",
            "shared free interval",
            "busy intervals",
            "overlapping schedules",
            "mutual availability",
            "common free slots",
            "multiple schedules",
            "meeting times",
            "busy ranges",
        ],
    }
}
