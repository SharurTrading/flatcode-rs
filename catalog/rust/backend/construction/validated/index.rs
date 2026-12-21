modules! {
    "backend.bounded_build_vec@0.1.0" => "bounded_build_vec.rs" {
        binding: stringify!(use app_components::bounded_build_vec::bounded_build_vec;),
        interface: "bounded_build_vec(count,max_count,make:FnMut(usize)->Result<T,E>)->Result<Vec<T>,BuildVecError<T,E>>",
        name: "Bounded build vec",
        purpose: "Construct a bounded ordered vector with a fallible per-position factory and recoverable partial results.",
        assumption: "Count is checked before storage reservation or factory invocation; the first factory failure terminates and preserves completed values.",
        example: "bounded_build_vec(count, max_count, make)",
        requires: &[],
        aliases: &["bounded build vec"],
    }
    "backend.batch_limits@0.1.0" => "batch_limits.rs" {
        binding: stringify!(use app_components::batch_limits::BatchLimits;),
        interface: "BatchLimits::builder(), BatchLimitsBuilder::max_items(NonZeroUsize), max_bytes(NonZeroUsize), build()->Result<BatchLimits,MissingLimit>, check(items,bytes)->Result<(),BatchLimitExceeded>",
        name: "Batch limits",
        purpose: "Build a validated batch-limits configuration requiring at least one finite item or byte bound.",
        assumption: "Either limit may be independently omitted; configured positive limits are inclusive and cannot be bypassed after build.",
        example: "BatchLimits::builder()",
        requires: &[],
        aliases: &["batch limits"],
    }
}
