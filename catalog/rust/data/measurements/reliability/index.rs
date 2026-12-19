modules! {
    "data.availability_duration@0.1.0" => "availability_duration.rs" {
        binding: stringify!(use app_components::availability_duration::availability_duration;),
        interface: "availability_duration(changes,start,end)->Result<AvailabilityDuration,StateDurationError>",
        name: "Observed availability duration",
        purpose: "Integrate up/down/unknown observation states over a requested half-open span with no fabricated initial state.",
        assumption: "State change times strictly increase; latest state holds until next change or end; initial span before first change unknown.",
        example: "Compute uptime and unknown duration from monitoring transitions.",
        requires: &[],
        aliases: &["uptime duration", "state duration report"],
    }
    "data.availability_bounds@0.1.0" => "availability_bounds.rs" {
        binding: stringify!(use app_components::availability_bounds::availability_bounds;),
        interface: "availability_bounds(duration:&AvailabilityDuration)->Result<Option<(u16,u16)>,BoundsOverflow>",
        name: "Availability bounds with unknown time",
        purpose: "Compute lower and upper basis-point uptime bounds when observation coverage is incomplete.",
        assumption: "Durations share units, sum must fit u64, zero span yields no rate; lower floors, upper rounds upward.",
        example: "Report uptime bounds without assuming unobserved time was up.",
        requires: &["data.availability_duration@0.1.0"],
        aliases: &["uptime uncertainty", "availability range"],
    }
    "data.incident_spans@0.1.0" => "incident_spans.rs" {
        binding: stringify!(use app_components::incident_spans::incident_spans;),
        interface: "incident_spans(changes,start,end)->Result<Vec<Range<u64>>,StateDurationError>",
        name: "Observed downtime episodes",
        purpose: "Extract unavailable intervals from ordered availability changes, closing open episodes at the report end.",
        assumption: "Strict time ordering; Unknown terminates observed downtime; report span half-open; touching repeated down changes remain one episode.",
        example: "Find observed incident durations within a reporting period.",
        requires: &["data.availability_duration@0.1.0"],
        aliases: &["downtime episodes", "incident intervals"],
    }
    "data.incident_profile@0.1.0" => "incident_profile.rs" {
        binding: stringify!(use app_components::incident_profile::incident_profile;),
        interface: "incident_profile(changes,start,end)->Result<IncidentProfile,StateDurationError>",
        name: "Observed incident summary",
        purpose: "Combine clipped incident ranges and state-duration coverage to report outage count, longest outage and measured total downtime.",
        assumption: "Strictly ordered state changes; unknown excluded; episodes clipped to report interval.",
        example: "Track outage severity and coverage together.",
        requires: &["data.availability_duration@0.1.0", "data.incident_spans@0.1.0"],
        aliases: &["incident metrics", "downtime profile"],
    }
    "data.freshness_transitions@0.1.0" => "freshness_transitions.rs" {
        binding: stringify!(use app_components::freshness_transitions::freshness_transitions;),
        interface: "freshness_transitions(heartbeats,end,max_age)->Result<Vec<Range<u64>>,FreshnessError>",
        name: "Deadline crossing diagnostics",
        purpose: "Report stale gaps between strictly ordered heartbeat ticks and a report end, with exact stale onset.",
        assumption: "Maximum age inclusive, stale begins at age plus one tick; report end exclusive; no inferred state before first heartbeat.",
        example: "Locate stale monitoring intervals after heartbeat losses.",
        requires: &[],
        aliases: &["heartbeat staleness", "stale interval"],
    }
    "data.paired_latency@0.1.0" => "paired_latency.rs" {
        binding: stringify!(use app_components::paired_latency::paired_latency;),
        interface: "paired_latency(starts,completions)->Result<LatencyPairs<K>,LatencyPairError>",
        name: "Paired request latency measurement",
        purpose: "Match completed requests to starts by unique ID, reject missing starts or impossible timestamps, retain unmatched starts.",
        assumption: "Start and completion IDs unique within each side; all timestamps use one clock; unmatched starts remain pending.",
        example: "Derive measured request durations without ignoring incomplete requests.",
        requires: &[],
        aliases: &["request start finish join", "latency pairing", "pending requests", "match starts and completions"],
    }
    "data.deadline_outcomes@0.1.0" => "deadline_outcomes.rs" {
        binding: stringify!(use app_components::deadline_outcomes::deadline_outcomes;),
        interface: "deadline_outcomes(starts,completions,observed_at,max_duration)->Result<DeadlineOutcomes,DeadlineAuditError>",
        name: "Request deadline outcome audit",
        purpose: "Pair requests and report on-time, late completed, pending, and overdue requests as of an observation deadline.",
        assumption: "Unique matched IDs, completion cannot precede start; all events at or before observation time; duration equal limit is on time.",
        example: "Measure request SLA including still-pending work.",
        requires: &["data.paired_latency@0.1.0"],
        aliases: &["deadline SLA", "overdue requests"],
    }
    "data.outcome_rate@0.1.0" => "outcome_rate.rs" {
        binding: stringify!(use app_components::outcome_rate::outcome_rate;),
        interface: "outcome_rate(sources:&[(u64,u64)])->Result<Option<u16>,RateOverflow>",
        name: "Observed success rate",
        purpose: "Combine per-source success and failure counts in widened arithmetic before calculating floor basis-point success rate.",
        assumption: "Counts non-overlapping and in common units; no observations yields absent rate.",
        example: "Aggregate service success rate across uneven traffic sources.",
        requires: &[],
        aliases: &["aggregate success rate", "weighted availability requests"],
    }
}
