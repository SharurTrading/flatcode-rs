modules! {
    "backend.generation_barrier@0.1.0" => "generation_barrier.rs" {
        binding: stringify!(use app_components::generation_barrier::GenerationBarrier;),
        interface: "GenerationBarrier<K>::new(participants), arrive(generation,member)->Result<bool,BarrierError>, advance()->Result<u64,BarrierError>",
        name: "Generation barrier",
        purpose: "Track named participant arrivals in reusable, explicitly numbered barrier phases.",
        assumption: "Expected participants are fixed for the barrier lifetime; stale, unknown and repeated arrivals are rejected; phase can advance only after all participants arrive.",
        example: "GenerationBarrier::new(participants)",
        requires: &[],
        aliases: &["generation barrier"],
    }
    "backend.unanimous_preparation@0.1.0" => "unanimous_preparation.rs" {
        binding: stringify!(use app_components::unanimous_preparation::UnanimousPreparation;),
        interface: "UnanimousPreparation<K>::new(participants), vote(member,prepared)->Result<Decision,VoteError>, decision()->Decision",
        name: "Unanimous preparation",
        purpose: "Track a fixed group's preparation votes and produce an irrevocable commit or abort decision.",
        assumption: "Every distinct participant must vote prepared before commit. Any negative vote aborts. This component models a local decision only; delivery and persistence belong to the caller.",
        example: "UnanimousPreparation::new(participants)",
        requires: &[],
        aliases: &["unanimous preparation"],
    }
    "backend.two_phase_commit@0.1.0" => "two_phase_commit.rs" {
        binding: stringify!(use app_components::two_phase_commit::TwoPhaseCommit;),
        interface: "TwoPhaseCommit::add_participant(key), begin(vote_deadline_tick), vote(&key, commit) -> VoteOutcome, decision(now_tick) -> Decision",
        name: "Two-phase commit votes",
        purpose: "Collect participant votes and latch commit only on unanimous yes before a deadline.",
        assumption: "Any no-vote aborts immediately. Passing the deadline with votes outstanding aborts; exactly at it is still undecided.",
        example: "Commit a distributed update only when every shard votes yes.",
        requires: &[],
        aliases: &["two-phase commit", "2pc voting", "unanimous commit"],
    }
    "backend.barrier_coordinator@0.1.0" => "barrier_coordinator.rs" {
        binding: stringify!(use app_components::barrier_coordinator::BarrierCoordinator;),
        interface: "BarrierCoordinator::new(parties, deadline_tick), arrive(now_tick) -> BarrierState, state(now), reset(new_deadline, now)",
        name: "Deadline barrier coordinator",
        purpose: "Release when the counted parties arrive, or expire the generation at a deadline.",
        assumption: "Arrivals after the deadline do not count. Reset starts a new generation only once finished.",
        example: "Start a phase when all workers check in on time.",
        requires: &[],
        aliases: &["deadline barrier", "arrival barrier", "phase barrier"],
    }
    "backend.consensus_log@0.1.0" => "consensus_log.rs" {
        binding: stringify!(use app_components::consensus_log::ConsensusLog;),
        interface: "ConsensusLog::new(), register_node(node), begin_term(term, leader), append(entry) -> u64, record_ack(&node, up_to_index), commit_index(), truncate_after(index)",
        name: "Replicated consensus log",
        purpose: "Track term-stamped entries and per-node match indexes so commit means a strict majority holds the entry.",
        assumption: "Single-log replica view; callers check leadership before appending. The registered leader auto-acks.",
        example: "Apply a state-machine entry once most replicas store it.",
        requires: &[],
        aliases: &["consensus log", "raft log", "majority commit"],
    }
}
