modules! {
    "backend.first_success@0.1.0" => "first_success.rs" {
        binding: stringify!(use app_components::first_success::first_success;),
        interface: "first_success(&I, strategies: impl IntoIterator<Item = impl FnMut(&I) -> Result<T,E>>) -> Result<StrategySuccess<T,E>,Vec<E>>",
        name: "First successful fallback with diagnostic history",
        purpose: "Try caller-provided strategies in order against the same borrowed input, return the first success with every earlier failure, or retain all failures if none succeeds.",
        assumption: "The caller guarantees that later alternatives can safely run after previous failures. No automatic rollback or repeated attempts. An empty strategy list returns an empty error vector.",
        example: "Try available import decoders while retaining their diagnostic errors for the caller.",
        requires: &[],
        aliases: &["strategy fallback", "try alternatives", "first successful result", "fallback error aggregation"],
    }
    "backend.best_success@0.1.0" => "best_success.rs" {
        binding: stringify!(use app_components::best_success::best_success;),
        interface: "best_success(&I, strategies: impl IntoIterator<Item = impl FnMut(&I) -> Result<T,E>>, score: impl FnMut(&T) -> S) -> Result<BestSuccess<T,S,E>,Vec<(usize,E)>> where S: Ord",
        name: "Best ranked successful strategy with indexed failures",
        purpose: "Evaluate each candidate, score successes once, select the greatest score with earliest-index tie-breaking, and report every failure with its original strategy index.",
        assumption: "The caller defines score ordering and guarantees every strategy can safely run since unselected strategies are also executed. An empty strategy list returns no candidate and an empty error vector.",
        example: "Evaluate different proposed schedule-generation strategies and select the successful plan with the highest caller-defined quality score.",
        requires: &[],
        aliases: &["strategy selection", "compare alternative plans", "highest scoring successful candidate", "ranked strategy", "retain candidate failures"],
    }
    "backend.quorum_value@0.1.0" => "quorum_value.rs" {
        binding: stringify!(use app_components::quorum_value::quorum_value;),
        interface: "quorum_value(values, quorum) -> Option<&T>, quorum_count(values, value) -> usize",
        name: "Quorum-agreeing value",
        purpose: "Return the first value backed by at least a quorum of replies.",
        assumption: "Suits small replica sets; the scan is quadratic. A zero quorum yields None.",
        example: "Accept a read value that two of three replicas agree on.",
        requires: &[],
        aliases: &["quorum read", "majority value", "replica agreement"],
    }
    "backend.weighted_choice@0.1.0" => "weighted_choice.rs" {
        binding: stringify!(use app_components::weighted_choice::weighted_index;),
        interface: "weighted_index(weights, random) -> Option<usize>, total_weight(weights) -> Option<u64>",
        name: "Weighted random choice",
        purpose: "Pick an index with probability proportional to its weight using caller randomness.",
        assumption: "The caller supplies a uniform random u64. Zero-weight entries are never chosen; weight overflow yields None.",
        example: "Send twice as much traffic to a canary backend.",
        requires: &[],
        aliases: &["weighted choice", "weighted random", "proportional selection"],
    }
}
