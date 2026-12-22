modules! {
    "backend.fence_counter@0.1.0" => "fence_counter.rs" {
        binding: stringify!(use app_components::fence_counter::FenceCounter;),
        interface: "FenceCounter::after(last: u64), issue() -> Option<Fence>; Fence::get()",
        name: "Monotonic fencing generation source",
        purpose: "Issue unique strictly increasing nonzero generations, with explicit permanent exhaustion instead of wrapping.",
        assumption: "One authoritative source; persist last generation before external acknowledgement if identity must survive restart.",
        example: "Assign a new attempt ID whenever a worker claims ownership.",
        requires: &[],
        aliases: &["fencing tokens", "monotonic ticket generation", "ownership generation", "attempt sequence"],
    }
    "backend.lease_table@0.1.0" => "lease_table.rs" {
        binding: stringify!(use app_components::lease_table::LeaseTable;),
        interface: "LeaseTable::new(capacity, last_generation), acquire(key, now, ttl), active(&key, now), renew(&key, fence, now, ttl), release(&key, fence, now), sweep(now)",
        name: "Bounded expiring keyed leases",
        purpose: "Admit exclusive leases with increasing fences, extend or release only matching live ownership and reclaim expired entries.",
        assumption: "Single owner and common nondecreasing caller clock. Expiry exclusive. Persistence and distributed coordination outside this component.",
        example: "Reserve a resource while its worker is active, then allow takeover after expiry.",
        requires: &["backend.fence_counter@0.1.0"],
        aliases: &["expiring leases", "lease renew release", "fenced ownership", "stale lease rejection"],
    }
    "backend.fenced_value@0.1.0" => "fenced_value.rs" {
        binding: stringify!(use app_components::fenced_value::FencedValue;),
        interface: "FencedValue::new(FencedStamp, value), write(stamp, value), current()",
        name: "Fenced value with revision ordering",
        purpose: "Reject writes from old lease generations or obsolete same-generation revisions while preserving rejected payload.",
        assumption: "One trusted fencing source and monotonic revision per lease. In-memory single owner.",
        example: "Reject a late worker result after a replacement worker acquired ownership.",
        requires: &["backend.fence_counter@0.1.0"],
        aliases: &["fenced write", "stale owner rejection", "lease generation revision", "prevent stale writes"],
    }
    "backend.lease_renewal@0.1.0" => "lease_renewal.rs" {
        binding: stringify!(use app_components::lease_renewal::LeaseRenewal;),
        interface: "LeaseRenewal::new(granted_at_tick, duration_ticks, renew_before_ticks), state(now_tick) -> LeaseState, renew(now_tick), remaining_ticks(now_tick)",
        name: "Lease renewal schedule",
        purpose: "Track when a lease enters its renewal window and extend it without losing time on early renewal.",
        assumption: "Renewal extends from the old expiry, one duration per renew call. Expired leases cannot renew.",
        example: "Renew a worker lease before it lapses.",
        requires: &[],
        aliases: &["lease renewal", "renewal window", "lease expiry schedule"],
    }
    "backend.fenced_lease_manager@0.1.0" => "fenced_lease_manager.rs" {
        binding: stringify!(use app_components::fenced_lease_manager::FencedLeaseManager;),
        interface: "FencedLeaseManager::acquire(resource, holder, expires_at_tick), validate(resource, token, now_tick), release(resource, holder)",
        name: "Fenced lease manager",
        purpose: "Issue a fresh fencing token with every lease so stale holders can be rejected.",
        assumption: "Validation needs the current token and an unexpired lease for the same holder.",
        example: "Stop a paused worker from writing after its lease moved on.",
        requires: &["backend.fence_counter@0.1.0", "backend.lease_table@0.1.0"],
        aliases: &["fenced leases", "lease fencing token", "stale holder rejection"],
    }
    "backend.leader_election@0.1.0" => "leader_election.rs" {
        binding: stringify!(use app_components::leader_election::LeaderElection;),
        interface: "LeaderElection::register_voter(node), campaign(&node) -> Result<u64, ElectionError>, grant_vote(&voter, term, &candidate) -> VoteOutcome, leader()",
        name: "Term-based leader election",
        purpose: "Elect one leader per term when a strict majority of registered voters grants it votes.",
        assumption: "One vote per voter per term. Votes before the first campaign are stale.",
        example: "Pick one coordinator among replicas after a failure.",
        requires: &[],
        aliases: &["leader election", "election terms", "majority leader"],
    }
    "backend.leader_lease@0.1.0" => "leader_lease.rs" {
        binding: stringify!(use app_components::leader_lease::LeaderLease;),
        interface: "LeaderLease::new(lease_duration_ticks, renew_before_ticks), register_voter(node), campaign(&node, now), grant_vote(&voter, term, &candidate, now), heartbeat(&node, now), leader(now)",
        name: "Lease-bound leader election",
        purpose: "Elect a leader by majority and keep it in office only while it renews its lease.",
        assumption: "Rivals cannot campaign while the lease lives. Expiry steps the leader down on the next observation.",
        example: "Let a replica take over when the coordinator's heartbeats stop.",
        requires: &["backend.leader_election@0.1.0", "backend.lease_renewal@0.1.0"],
        aliases: &["leader lease", "lease based leadership", "leader heartbeat"],
    }
}
