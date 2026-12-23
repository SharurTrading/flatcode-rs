modules! {
    "data.ordered_quantity_match@0.1.0" => "ordered_quantity_match.rs" {
        binding: stringify!(use app_components::ordered_quantity_match::ordered_quantity_match;),
        interface: "ordered_quantity_match(supply:&[u64], demand:&[u64])->QuantityMatch",
        name: "Ordered quantity match",
        purpose: "Match available integer quantities to requested quantities in caller-defined priority order.",
        assumption: "Quantities share one nonnegative unit; unmatched supply and unmet demand remain explicit; no item identity or pricing policy is inferred.",
        example: "ordered_quantity_match(&supply, &demand)",
        requires: &[],
        aliases: &["ordered quantity match"],
    }
    "data.ordered_capacity_reservation@0.1.0" => "ordered_capacity_reservation.rs" {
        binding: stringify!(use app_components::ordered_capacity_reservation::ordered_capacity_reservation;),
        interface: "ordered_capacity_reservation(capacities: &[u64], requested: u64) -> Option<Vec<u64>>",
        name: "Ordered capacity reservation",
        purpose: "Create an exact reservation plan across available capacity in caller-specified order.",
        assumption: "Each reservation is bounded by corresponding capacity; returns None if total capacity cannot meet the requested amount.",
        example: "ordered_capacity_reservation(&capacities, requested)",
        requires: &[],
        aliases: &["ordered capacity reservation"],
    }
    "data.minimum_feasible_batch_count@0.1.0" => "minimum_feasible_batch_count.rs" {
        binding: stringify!(use app_components::minimum_feasible_batch_count::minimum_feasible_batch_count;),
        interface: "minimum_feasible_batch_count(amount: u64, minimum: std::num::NonZeroU64, maximum: std::num::NonZeroU64) -> Result<Option<u64>,InvertedBatchBounds>",
        name: "Minimum feasible batch count",
        purpose: "Find the smallest number of groups permitting an exact split into group quantities within inclusive size bounds.",
        assumption: "Groups may vary within bounds; amount zero uses zero groups. Impossible splits produce a valid absent result; inverted bounds produce a typed error.",
        example: "minimum_feasible_batch_count(amount, minimum, maximum)",
        requires: &[],
        aliases: &["minimum feasible batch count"],
    }
    "data.best_fit_pool@0.1.0" => "best_fit_pool.rs" {
        binding: stringify!(use app_components::best_fit_pool::BestFitPool;),
        interface: "BestFitPool::new(&BTreeMap<u64, T>, capacity), take(minimum, eligible) -> Option<u64>, reset()",
        name: "Best fit resource pool",
        purpose: "Assign the smallest eligible resource once per round, breaking capacity ties by lowest ID.",
        assumption: "Fixed capacities, unique IDs, greedy request order. Reset between rounds. Eligibility may scan all remaining candidates.",
        example: "pool.take(job.units, |crew| fits(job, crew))",
        requires: &[],
        aliases: &["crew selection", "best fit allocation", "resource assignment"],
    }
}
