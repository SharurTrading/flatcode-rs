modules! {
    "backend.aimd_concurrency@0.1.0" => "aimd_concurrency.rs" {
        binding: stringify!(use app_components::aimd_concurrency::AimdConcurrency;),
        interface: "AimdConcurrency::new(minimum,maximum,initial), success(), congestion(), limit()->usize",
        name: "AIMD concurrency",
        purpose: "Adjust an integer concurrency limit using additive increase and multiplicative decrease.",
        assumption: "Minimum is positive, initial lies within bounds; each success increases by one and congestion halves with floor rounding down to the configured minimum.",
        example: "AimdConcurrency::new(minimum, maximum, initial)",
        requires: &[],
        aliases: &["aimd concurrency"],
    }
}
