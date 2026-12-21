modules! {
    "backend.earliest_deadline_schedule@0.1.0" => "earliest_deadline_schedule.rs" {
        binding: stringify!(use app_components::earliest_deadline_schedule::earliest_deadline_schedule;),
        interface: "earliest_deadline_schedule(jobs: &[(u64, u64)], origin: u64) -> Option<(Vec<usize>, Vec<usize>)>",
        name: "Earliest deadline schedule",
        purpose: "Schedule initially available nonpreemptive jobs in ascending deadline order and report missed deadlines.",
        assumption: "Each job is `(duration, absolute_deadline)`; equal deadlines preserve input order; completion equal to deadline is accepted.",
        example: "earliest_deadline_schedule(&jobs, origin)",
        requires: &[],
        aliases: &["earliest deadline schedule"],
    }
    "backend.weighted_completion_order@0.1.0" => "weighted_completion_order.rs" {
        binding: stringify!(use app_components::weighted_completion_order::weighted_completion_order;),
        interface: "weighted_completion_order(jobs: &[(u64, std::num::NonZeroU64)]) -> Vec<usize>",
        name: "Weighted completion order",
        purpose: "Order initially available nonpreemptive jobs by ascending processing-time-to-weight ratio.",
        assumption: "Each job is (duration, positive weight); ratio ties preserve input order.",
        example: "weighted_completion_order(&jobs)",
        requires: &[],
        aliases: &["weighted completion order"],
    }
    "backend.two_machine_johnson_order@0.1.0" => "two_machine_johnson_order.rs" {
        binding: stringify!(use app_components::two_machine_johnson_order::two_machine_johnson_order;),
        interface: "two_machine_johnson_order(jobs: &[(u64, u64)]) -> Vec<usize>",
        name: "Two machine johnson order",
        purpose: "Sequence jobs that must pass through the same two machines in the same order to minimize makespan.",
        assumption: "Each job supplies processing durations on the first and second machine; all jobs are available initially; ties are deterministic.",
        example: "two_machine_johnson_order(&jobs)",
        requires: &[],
        aliases: &["two machine johnson order"],
    }
    "backend.two_machine_completion_times@0.1.0" => "two_machine_completion_times.rs" {
        binding: stringify!(use app_components::two_machine_completion_times::two_machine_completion_times;),
        interface: "two_machine_completion_times(jobs: &[(u64, u64)], order: &[usize]) -> Option<Vec<(u64, u64)>>",
        name: "Two machine completion times",
        purpose: "Calculate completion times for a supplied two-machine flow-shop order.",
        assumption: "Every job passes through machine one followed by machine two; order must be a complete permutation; both machines start at tick zero.",
        example: "two_machine_completion_times(&jobs, &order)",
        requires: &["data.inverse_permutation@0.1.0"],
        aliases: &["two machine completion times"],
    }
}
