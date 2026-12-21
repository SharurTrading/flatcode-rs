modules! {
    "backend.monotonic_tick_source@0.1.0" => "monotonic_tick_source.rs" {
        binding: stringify!(use app_components::monotonic_tick_source::MonotonicTickSource;),
        interface: "MonotonicTickSource<F>::new(source), read()->Result<u64,TickError<E>>, last()->Option<u64>, into_source()",
        name: "Monotonic tick source",
        purpose: "Read caller-injected ticks while rejecting time regression without advancing the last accepted observation.",
        assumption: "Ticks use a caller-defined common unit; equal consecutive ticks are valid; source failures and regressions remain distinguishable.",
        example: "MonotonicTickSource::new(source)",
        requires: &[],
        aliases: &["monotonic tick source"],
    }
}
