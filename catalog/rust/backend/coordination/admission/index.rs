modules! {
    "backend.resource_claims@0.1.0" => "resource_claims.rs" {
        binding: stringify!(use app_components::resource_claims::ResourceClaims;),
        interface: "ResourceClaims<K,R>::new(capacities), reserve(key, quantities), release(&key), available(&resource)",
        name: "Atomic resource budget reservations",
        purpose: "Reserve vectors of resource quantities against total limits; release all claims for an identity.",
        assumption: "Exclusive mutable owner; resource types and claim identity are exact ordered keys; units per resource unchanged.",
        example: "Reserve CPU slots and memory units together before starting a job.",
        requires: &[],
        aliases: &["multi resource quota", "resource reservation"],
    }
    "backend.admission_hysteresis@0.1.0" => "admission_hysteresis.rs" {
        binding: stringify!(use app_components::admission_hysteresis::AdmissionHysteresis;),
        interface: "AdmissionHysteresis::new(low,high) -> Option<Self>, observe(load) -> bool",
        name: "Hysteretic load admission",
        purpose: "Open at a lower threshold and close at a higher threshold, retaining state between them.",
        assumption: "Caller chooses distinct low and high load boundaries in same unit; single owner.",
        example: "Prevent repeated admission toggling near saturation.",
        requires: &[],
        aliases: &["load hysteresis", "backpressure threshold"],
    }
    "backend.quota_rollover@0.1.0" => "quota_rollover.rs" {
        binding: stringify!(use app_components::quota_rollover::QuotaRollover;),
        interface: "QuotaRollover::new(allowance,carry_cap,period) -> Option<Self>, spend(period,amount) -> bool, remaining()",
        name: "Fixed-period quota with unused allowance rollover",
        purpose: "Accrue only the immediately preceding period's unspent allowance, within a configured carry cap.",
        assumption: "Period IDs increase monotonically. Allowance plus cap must fit u64; single owner.",
        example: "Grant limited carryover across monthly or daily quotas.",
        requires: &[],
        aliases: &["quota carryover", "period budget"],
    }
    "backend.keyed_waitlist@0.1.0" => "keyed_waitlist.rs" {
        binding: stringify!(use app_components::keyed_waitlist::KeyedWaitlist;),
        interface: "KeyedWaitlist<K>::new(capacity), join(key), admit_next(), cancel(&key)",
        name: "Bounded unique FIFO admission waitlist",
        purpose: "Maintain FIFO fairness while deduplicating waiting identities, supporting explicit cancellation.",
        assumption: "Single owner; key identifies one pending request; caller owns payloads.",
        example: "Queue clients for a limited admission slot without duplicate waiting entries.",
        requires: &[],
        aliases: &["admission wait list", "unique FIFO waiters"],
    }
    "backend.reserved_capacity@0.1.0" => "reserved_capacity.rs" {
        binding: stringify!(use app_components::reserved_capacity::reserved_capacity;),
        interface: "reserved_capacity(total:u64,reserved:u64,used:u64,requested:u64,privileged:bool) -> Option<bool>",
        name: "Protect reserved capacity for urgent classes",
        purpose: "Admit ordinary jobs only outside the reserved capacity, while allowing privileged work to use all available units.",
        assumption: "Caller supplies current occupied units and urgent flag; all amounts use same units.",
        example: "Reserve part of a shared resource budget for urgent work.",
        requires: &[],
        aliases: &["priority reserve", "capacity headroom"],
    }
    "backend.group_admission@0.1.0" => "group_admission.rs" {
        binding: stringify!(use app_components::group_admission::GroupAdmission;),
        interface: "GroupAdmission<K,G>::new(total,per_group), begin(key,group), complete(&key), is_idle()",
        name: "Keyed group concurrency cap",
        purpose: "Admit unique job identities under both total and per-group concurrency caps while keeping completion accounting exact.",
        assumption: "Fixed positive caps; exclusive owner; identity unique among active jobs; caller must not reuse identity until stale completions impossible.",
        example: "Limit concurrent jobs globally and per tenant.",
        requires: &[],
        aliases: &["per tenant concurrency", "group capacity"],
    }
    "backend.draining_group@0.1.0" => "draining_group.rs" {
        binding: stringify!(use app_components::draining_group::DrainingGroup;),
        interface: "DrainingGroup<K,G>::new(total,per_group), begin(key,group), close(), complete(&key), drained()",
        name: "Drainable group admission",
        purpose: "Combine active group constraints with a permanent close-to-new-work transition and observable drained state.",
        assumption: "Single owner; caller uses unique job identities until stale completions impossible.",
        example: "Stop accepting work on shutdown and wait for already admitted jobs to finish.",
        requires: &["backend.group_admission@0.1.0"],
        aliases: &["graceful drain", "draining admission"],
    }
    "backend.quota_distribution@0.1.0" => "quota_distribution.rs" {
        binding: stringify!(use app_components::quota_distribution::quota_distribution;),
        interface: "quota_distribution(demands:&[u64],capacity:u64) -> Vec<u64>",
        name: "Fair capacity distribution among demands",
        purpose: "Distribute a fixed number of resource units across requester demands by equal share, assigning remainder in caller order.",
        assumption: "All demand amounts share unit; input index determines tie order; exclusive planning snapshot.",
        example: "Allocate available execution slots without exceeding each requester demand.",
        requires: &[],
        aliases: &["max min allocation", "fair share quota"],
    }
    "backend.admission_queue@0.1.0" => "admission_queue.rs" {
        binding: stringify!(use app_components::admission_queue::AdmissionQueue;),
        interface: "AdmissionQueue::new(max_active, max_waiters), enter(key, now_tick), leave(&key), expire_waiters(now, max_wait_ticks)",
        name: "Admission queue with waiters",
        purpose: "Admit up to a concurrency cap and queue the rest with wait expiry and promotion on leave.",
        assumption: "Promotion takes the longest-waiting waiter. Expired waiters leave only via expire_waiters.",
        example: "Queue requests fairly instead of rejecting at a hard cap.",
        requires: &[],
        aliases: &["admission queue", "waiting room", "queued admission"],
    }
    "backend.reservation_scheduler@0.1.0" => "reservation_scheduler.rs" {
        binding: stringify!(use app_components::reservation_scheduler::ReservationScheduler;),
        interface: "ReservationScheduler::new(), reserve(resource, start, end) -> Result<ReservationOutcome, ScheduleReservationError>, cancel(id), is_free(&resource, start, end)",
        name: "Reservation scheduler with waitlist",
        purpose: "Book half-open ranges per resource, waitlist conflicts, and promote on cancellation.",
        assumption: "One booking at a time per resource. Reservation ids are never reused.",
        example: "Queue room bookings and backfill cancellations.",
        requires: &["backend.reservation_book@0.1.0"],
        aliases: &["reservation scheduler", "booking waitlist", "waitlist promotion"],
    }
    "backend.distributed_semaphore@0.1.0" => "distributed_semaphore.rs" {
        binding: stringify!(use app_components::distributed_semaphore::DistributedSemaphore;),
        interface: "DistributedSemaphore::new(permits), try_acquire(holder, now, ttl) -> AcquireOutcome, release(&holder), renew(&holder, now, ttl), available(now)",
        name: "Expiring-permit distributed semaphore",
        purpose: "Grant bounded permits under expiring leases so a crashed holder cannot block admission forever.",
        assumption: "Each holder holds at most one permit; reacquiring refreshes it.",
        example: "Let at most three workers rebuild an index at once.",
        requires: &[],
        aliases: &["distributed semaphore", "leased permits", "expiring semaphore"],
    }
}
