modules! {
    "data.unsigned_ratio@0.1.0" => "unsigned_ratio.rs" {
        binding: stringify!(use app_components::unsigned_ratio::UnsignedRatio;),
        interface: "UnsignedRatio::new(numerator:u64,denominator:NonZeroU64), numerator(), denominator(), checked_add(other), checked_mul(other), cmp(other)",
        name: "Unsigned ratio",
        purpose: "Represent a canonical nonnegative rational number with exact checked arithmetic.",
        assumption: "Denominator is positive. Zero is canonicalized to denominator one. Operations return None when the reduced result exceeds u64 representation.",
        example: "UnsignedRatio::new(numerator, denominator)",
        requires: &["data.euclidean_gcd@0.1.0"],
        aliases: &["unsigned ratio", "reduced fraction"],
    }
    "data.bounded_denominator_ratio@0.1.0" => "bounded_denominator_ratio.rs" {
        binding: stringify!(use app_components::bounded_denominator_ratio::bounded_denominator_ratio;),
        interface: "bounded_denominator_ratio(numerator: u64, denominator: std::num::NonZeroU64, max_denominator: std::num::NonZeroU64) -> Option<(u64,u64)>",
        name: "Bounded denominator ratio",
        purpose: "Approximate a nonnegative rational by a closest rational with denominator at most the requested bound.",
        assumption: "Uses convergents and the final bounded semiconvergent; equal errors prefer the smaller denominator.",
        example: "bounded_denominator_ratio(numerator, denominator, max_denominator)",
        requires: &[],
        aliases: &["bounded denominator ratio"],
    }
}
