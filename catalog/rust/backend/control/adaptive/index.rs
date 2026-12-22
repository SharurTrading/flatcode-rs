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
    "backend.load_shedder@0.1.0" => "load_shedder.rs" {
        binding: stringify!(use app_components::load_shedder::should_shed;),
        interface: "should_shed(load_bp, start_shedding_bp, random) -> bool, shed_threshold_bp(load_bp, start_shedding_bp) -> u32",
        name: "Probabilistic load shedding",
        purpose: "Shed a linearly growing share of requests once load passes a caller threshold.",
        assumption: "Loads are basis points; the caller supplies uniform randomness. A start at full scale disables shedding.",
        example: "Drop low-priority requests gradually as a service saturates.",
        requires: &[],
        aliases: &["load shedding", "probabilistic shedding", "shed threshold"],
    }
}
