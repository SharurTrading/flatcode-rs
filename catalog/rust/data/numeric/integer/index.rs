modules! {
    "data.ceil_product_ratio@0.1.0" => "ceil_product_ratio.rs" {
        binding: stringify!(use app_components::ceil_product_ratio::ceil_product_ratio;),
        interface: "ceil_product_ratio(left: u64, right: u64, divisor: std::num::NonZeroU64) -> Option<u64>",
        name: "Round a scaled product up",
        purpose: "Compute the ceiling of a product divided by a nonzero divisor.",
        assumption: "Uses a widened intermediate and returns None if the rounded result exceeds u64.",
        example: "ceil_product_ratio(rate, numerator, denominator)",
        requires: &[],
        aliases: &["multiply divide ceiling", "round up fraction"],
    }
}
