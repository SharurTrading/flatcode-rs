modules! {
    "backend.least_loaded_worker@0.1.0" => "least_loaded_worker.rs" {
        binding: stringify!(use app_components::least_loaded_worker::least_loaded_worker;),
        interface: "least_loaded_worker(workers: &[(u64, NonZeroU64)], cost: NonZeroU64) -> Option<usize>",
        name: "Least loaded eligible worker",
        purpose: "Choose the worker with the lowest projected utilization after accepting a job, using exact cross-products.",
        assumption: "Loads and job cost use common units. Workers are in deterministic tie preference order and have positive capacities.",
        example: "Select a worker before dispatching a weighted job.",
        requires: &[],
        aliases: &["load balancing", "least utilization"],
    }
    "backend.job_slack@0.1.0" => "job_slack.rs" {
        proof: ("job_slack.verus", "exact feasible waiting slack or infeasible completion without timestamp overflow"),
        binding: stringify!(use app_components::job_slack::job_slack;),
        interface: "job_slack(now: u64, deadline: u64, duration: u64) -> Option<u64>",
        name: "Deadline slack calculation",
        purpose: "Calculate how much a job may wait before its deadline given its estimated execution time.",
        assumption: "All inputs use a common tick unit. Completion exactly at the deadline is allowed.",
        example: "Reject jobs whose estimated runtime cannot meet the completion deadline.",
        requires: &[],
        aliases: &["latest job start", "deadline feasibility"],
    }
    "backend.deadline_admission@0.1.0" => "deadline_admission.rs" {
        binding: stringify!(use app_components::deadline_admission::deadline_admission;),
        interface: "deadline_admission(now: u64, jobs: &[(u64,u64)]) -> Option<Vec<usize>>",
        name: "Earliest deadline admission for a serial worker",
        purpose: "Check whether all waiting jobs can still meet deadlines if processed by earliest deadline.",
        assumption: "Jobs are simultaneously available, nonpreemptive, and processed without setup costs on one worker. Duration estimates are caller supplied.",
        example: "Before accepting another job, test the proposed complete backlog.",
        requires: &["backend.job_slack@0.1.0"],
        aliases: &["earliest deadline first", "deadline scheduling feasibility"],
    }
    "backend.available_worker@0.1.0" => "available_worker.rs" {
        binding: stringify!(use app_components::available_worker::available_worker;),
        interface: "available_worker(workers: &[(u64, BTreeSet<L>)], requirements: &BTreeSet<L>, cost: NonZeroU64) -> Option<usize>",
        name: "Capability-aware best fit worker",
        purpose: "Place a job on the tightest fitting worker whose capabilities include every required label.",
        assumption: "Capabilities are exact ordered labels. Remaining capacity and cost share units. Workers are evaluated in input tie order.",
        example: "Choose an eligible runner with minimum capacity left after placement.",
        requires: &[],
        aliases: &["worker requirements", "capability matching", "best fit placement"],
    }
    "backend.reservation_peak@0.1.0" => "reservation_peak.rs" {
        binding: stringify!(use app_components::reservation_peak::reservation_peak;),
        interface: "reservation_peak(reservations: &[(u64,u64,NonZeroU64)]) -> Option<u128>",
        name: "Peak reserved capacity over time",
        purpose: "Measure simultaneous load across half-open reservation intervals without treating adjacent intervals as overlapping.",
        assumption: "All reservations have positive amounts and valid half-open tick ranges. Amounts use a common unit.",
        example: "Measure peak concurrent reserved capacity before booking a new interval.",
        requires: &[],
        aliases: &["reservation overlap", "peak capacity", "interval workload"],
    }
    "backend.reservation_book@0.1.0" => "reservation_book.rs" {
        binding: stringify!(use app_components::reservation_book::ReservationBook;),
        interface: "ReservationBook<K>::new(capacity), reserve(key,start,end,units), cancel(&key)",
        name: "Capacity-limited reservation book",
        purpose: "Admit bookings atomically by identifier and peak overlap; permit cancellation to release capacity.",
        assumption: "In-memory, single owner; identifiers are unique among active reservations. Numeric ticks and units are common.",
        example: "Book concurrent processing windows, rejecting over-capacity proposals intact.",
        requires: &["backend.reservation_peak@0.1.0"],
        aliases: &["capacity booking", "resource calendar"],
    }
    "backend.placement_spread@0.1.0" => "placement_spread.rs" {
        binding: stringify!(use app_components::placement_spread::placement_spread;),
        interface: "placement_spread(domains: &BTreeMap<K,(u64,u64)>, replicas: usize) -> Option<Vec<&K>>",
        name: "Replica placement across failure domains",
        purpose: "Assign each replica to a distinct domain while filling the least occupied eligible domains first.",
        assumption: "One resource unit per replica. Domain keys are unique. Occupancy and capacity share replica units.",
        example: "Select zones for replicas before allocating workers.",
        requires: &[],
        aliases: &["anti affinity", "spread replicas", "zone placement"],
    }
    "backend.preemption_candidates@0.1.0" => "preemption_candidates.rs" {
        binding: stringify!(use app_components::preemption_candidates::preemption_candidates;),
        interface: "preemption_candidates(jobs: &[(u64,NonZeroU64)], priority: u64, needed: u64) -> Option<Vec<usize>>",
        name: "Minimal-count priority preemption plan",
        purpose: "Select eligible lower-priority jobs to free enough capacity, minimizing the number stopped.",
        assumption: "Larger priority is more important. Caller only supplies jobs safe to interrupt. Cost units are shared.",
        example: "Determine which interruptible jobs to stop before admitting urgent work.",
        requires: &[],
        aliases: &["preemption plan", "reclaim worker capacity"],
    }
    "backend.power_of_two_choices@0.1.0" => "power_of_two_choices.rs" {
        binding: stringify!(use app_components::power_of_two_choices::pick_less_loaded;),
        interface: "pick_less_loaded(loads, first, second) -> Option<usize>, pick_among(loads, candidates) -> Option<usize>",
        name: "Power of two choices placement",
        purpose: "Pick the least loaded among a few sampled candidates instead of scanning every worker.",
        assumption: "The caller draws candidates, typically two at random, and supplies current loads. Ties keep candidate order.",
        example: "Place a job on the less loaded of two drawn workers.",
        requires: &[],
        aliases: &["power of two choices", "least loaded of two", "sampled load balancing"],
    }
}
