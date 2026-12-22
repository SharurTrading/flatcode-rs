modules! {
    "backend.scoped_cpu_map@0.1.0" => "scoped_cpu_map.rs" {
        binding: stringify!(use app_components::scoped_cpu_map::scoped_cpu_map;),
        interface: "scoped_cpu_map(inputs:&[T],workers:NonZeroUsize,operation:impl Fn(&T)->Result<R,E>+Sync)->Result<Vec<R>,ScopedMapError<E>>",
        name: "Scoped CPU map",
        purpose: "Evaluate independent borrowed input records on a bounded number of scoped worker threads.",
        assumption: "Output follows input order; operation failures stop their own chunk and are reported after all started threads join. External effects must be independently safe.",
        example: "scoped_cpu_map(&inputs, workers, operation)",
        requires: &[],
        aliases: &["scoped cpu map", "scoped threads"],
    }
    "backend.parallel_reduce@0.1.0" => "parallel_reduce.rs" {
        binding: stringify!(use app_components::parallel_reduce::parallel_reduce;),
        interface: "parallel_reduce(items, workers, identity, map, combine) -> Result<R, ReduceError>",
        name: "Scoped parallel reduce",
        purpose: "Map and fold chunks on scoped threads, combining partial results in chunk order.",
        assumption: "Combination order is deterministic even for non-commutative combiners. Worker panics are reported, not hidden.",
        example: "Sum or concatenate per-chunk results across cores deterministically.",
        requires: &[],
        aliases: &["parallel reduce", "scoped fold", "chunked reduce"],
    }
}
