modules! {
    "data.clip_intervals@0.1.0" => "clip_intervals.rs" {
        binding: stringify!(use app_components::clip_intervals::clip_intervals;),
        interface: "clip_intervals(ranges: &[Range<u64>], bounds: Range<u64>) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Clip intervals to a window",
        purpose: "Intersect each half-open range with bounds independently and drop empty overlaps.",
        assumption: "Preserve input order, duplicates and overlaps. Validate all ranges, including those outside the window.",
        example: "clip_intervals(&bookings, shift)",
        requires: &["data.merge_ranges@0.1.0"],
        aliases: &["clip individual intervals", "trim ranges", "window clipping", "unmerged"],
    }
    "data.intersect_schedules@0.1.0" => "intersect_schedules.rs" {
        binding: stringify!(use app_components::intersect_schedules::intersect_schedules;),
        interface: "intersect_schedules(left: &[Range<u64>], right: &[Range<u64>]) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Common working intervals",
        purpose: "Intersect the unions of two unsorted sets of allowed ranges.",
        assumption: "Half-open. Merge overlaps and touching ranges before finding maximal intersections.",
        example: "intersect_schedules(&staff, &office)",
        requires: &["data.merge_ranges@0.1.0"],
        aliases: &["overlapping availability", "common opening hours", "interval intersection"],
    }
    "data.subtract_intervals@0.1.0" => "subtract_intervals.rs" {
        binding: stringify!(use app_components::subtract_intervals::subtract_intervals;),
        interface: "subtract_intervals(allowed: &[Range<u64>], blocked: &[Range<u64>]) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Subtract blocked ranges",
        purpose: "Remove blocked spans from a set of allowed intervals and return maximal remaining gaps.",
        assumption: "Half-open sets in arbitrary order. Touching fragments coalesce.",
        example: "subtract_intervals(&hours, &breaks)",
        requires: &["data.merge_ranges@0.1.0", "data.intersect_schedules@0.1.0", "data.availability@0.1.0"],
        aliases: &["subtract ranges", "blackout periods", "calendar exceptions"],
    }
    "data.bridge_gaps@0.1.0" => "bridge_gaps.rs" {
        binding: stringify!(use app_components::bridge_gaps::bridge_gaps;),
        interface: "bridge_gaps(intervals: &[Range<u64>], tolerance: u64) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Coalesce nearby intervals",
        purpose: "Merge ranges separated by no more than a caller supplied gap.",
        assumption: "The resulting envelope includes the bridged idle time. Empty intervals are ignored.",
        example: "bridge_gaps(&activity, tolerance)",
        requires: &["data.merge_ranges@0.1.0"],
        aliases: &["sessionize intervals", "idle gap tolerance", "nearby spans"],
    }
    "data.interval_membership@0.1.0" => "interval_membership.rs" {
        binding: stringify!(use app_components::interval_membership::interval_membership;),
        interface: "interval_membership(intervals: &[Range<u64>], points: &[u64]) -> Result<Vec<bool>, InvalidRange>",
        name: "Batch point membership",
        purpose: "Classify timestamps by membership in the union of unsorted intervals.",
        assumption: "Membership includes starts and excludes ends. Return booleans in timestamp order.",
        example: "interval_membership(&active, &times)",
        requires: &["data.merge_ranges@0.1.0"],
        aliases: &["point in interval", "active at timestamp", "range membership"],
    }
}
