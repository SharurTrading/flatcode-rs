modules! {
    "data.weighted_occupancy@0.1.0" => "weighted_occupancy.rs" {
        overflow: Reject,
        binding: stringify!(use app_components::weighted_occupancy::weighted_occupancy;),
        interface: "weighted_occupancy(bookings: impl IntoIterator<Item=(Range<u64>, u64)>, window: Range<u64>, capacity: u64, demand: u64) -> Result<WeightedOccupancy, CapacityError>. Fields: peak: u64, first_peak: u64, blocked: Vec<Range<u64>>.",
        name: "Weighted interval occupancy",
        purpose: "Sweep quantities to find the earliest peak and maximal spans where additional demand cannot fit inside the window.",
        assumption: "Half-open, releases first. Idle peak at window start. Zero demand never blocks. app_components::weighted_occupancy::CapacityError order: InvalidWindow (empty or reversed), Reversed(index), Exceeded(tick) at first overload anywhere, even outside window or beyond u64.",
        example: "weighted_occupancy(loads, shift, capacity, demand)?",
        requires: &[],
        aliases: &["weighted sweep line", "quantity over capacity", "concurrent unit usage", "peak load and capacity"],
    }
    "data.conflict_pairs@0.1.0" => "conflict_pairs.rs" {
        binding: stringify!(use app_components::conflict_pairs::conflict_pairs;),
        interface: "conflict_pairs(ranges: &[Range<u64>]) -> Result<Vec<(usize, usize)>, InvalidRange>",
        name: "Overlapping booking pairs",
        purpose: "Identify all overlapping intervals by original row number.",
        assumption: "Half-open. Return pairs in ascending input order. Touching and empty ranges never conflict.",
        example: "conflict_pairs(&bookings)",
        requires: &["data.merge_ranges@0.1.0"],
        aliases: &["overlap detection", "booking conflicts", "collision pairs"],
    }
    "data.assign_rooms@0.1.0" => "assign_rooms.rs" {
        binding: stringify!(use app_components::assign_rooms::assign_rooms;),
        interface: "assign_rooms(bookings: &[Range<u64>]) -> Result<Vec<Option<usize>>, InvalidRange>",
        name: "Minimum meeting room allocation",
        purpose: "Assign overlapping bookings to the smallest available room number, opening a room only when required.",
        assumption: "Half-open. Ties by input position. Return zero-based rooms in original order and None for empty bookings.",
        example: "assign_rooms(&meetings)",
        requires: &["data.merge_ranges@0.1.0"],
        aliases: &["interval partition", "deterministic allocation", "minimum rooms"],
    }
    "data.occupancy_profile@0.1.0" => "occupancy_profile.rs" {
        binding: stringify!(use app_components::occupancy_profile::occupancy_profile;),
        interface: "occupancy_profile(ranges: &[Range<u64>], bounds: Range<u64>) -> Result<Vec<Occupancy>, InvalidRange>",
        name: "Concurrent interval counts",
        purpose: "Sweep clipped ranges into maximal constant occupancy segments including idle periods.",
        assumption: "Half-open bounds. Duplicate intervals count separately. No per-tick expansion.",
        example: "occupancy_profile(&reservations, day)",
        requires: &["data.clip_intervals@0.1.0", "data.merge_ranges@0.1.0"],
        aliases: &["concurrent bookings", "overlap depth", "sweep line", "capacity profile"],
    }
    "data.capacity_windows@0.1.0" => "capacity_windows.rs" {
        binding: stringify!(use app_components::capacity_windows::capacity_windows;),
        interface: "capacity_windows(busy: &[Range<u64>], bounds: Range<u64>, capacity: NonZeroUsize) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Availability below a concurrency limit",
        purpose: "Return maximal free windows where another booking would fit below a capacity limit.",
        assumption: "Each interval uses one unit. Merge adjacent periods even when the count changes. Half-open intervals.",
        example: "capacity_windows(&busy, shift, capacity)",
        requires: &["data.occupancy_profile@0.1.0", "data.merge_ranges@0.1.0"],
        aliases: &["resource capacity", "concurrent booking limit", "free windows below limit"],
    }
    "data.peak_occupancy@0.1.0" => "peak_occupancy.rs" {
        binding: stringify!(use app_components::peak_occupancy::peak_occupancy;),
        interface: "peak_occupancy(bookings: &[Range<u64>], bounds: Range<u64>) -> Result<(usize, Vec<Range<u64>>), InvalidRange>",
        name: "Peak concurrency periods",
        purpose: "Find the maximum number of overlapping bookings and every interval attaining it.",
        assumption: "Return zero and no periods for idle or empty bounds.",
        example: "peak_occupancy(&calls, shift)",
        requires: &["data.merge_ranges@0.1.0", "data.occupancy_profile@0.1.0"],
        aliases: &["peak demand", "maximum overlap", "busiest periods"],
    }
    "data.resource_calendar@0.1.0" => "resource_calendar.rs" {
        binding: stringify!(use app_components::resource_calendar::resource_calendar;),
        interface: "resource_calendar(calendars: &[&[Range<u64>]], bounds: Range<u64>, required: NonZeroUsize) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Availability by resource count",
        purpose: "Locate periods when at least a minimum number of calendars are simultaneously free.",
        assumption: "Union each calendar before counting busy resources. The set of available resources may change inside a period.",
        example: "resource_calendar(&calendars, day, required)",
        requires: &["data.merge_ranges@0.1.0", "data.capacity_windows@0.1.0"],
        aliases: &["availability quorum", "staffing coverage", "free resource count"],
    }
}
