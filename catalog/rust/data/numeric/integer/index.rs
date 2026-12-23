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
    "data.euclidean_gcd@0.1.0" => "euclidean_gcd.rs" {
        binding: stringify!(use app_components::euclidean_gcd::euclidean_gcd;),
        interface: "euclidean_gcd(left: u64, right: u64) -> u64",
        name: "Euclidean GCD",
        purpose: "Find the greatest common divisor by reducing remainders.",
        assumption: "Zero inputs are accepted; gcd(0, 0) is defined here as zero.",
        example: "euclidean_gcd(left, right)",
        requires: &[],
        aliases: &["euclidean gcd"],
    }
    "data.checked_lcm@0.1.0" => "checked_lcm.rs" {
        binding: stringify!(use app_components::checked_lcm::checked_lcm;),
        interface: "checked_lcm(left: u64, right: u64) -> Option<u64>",
        name: "Checked LCM",
        purpose: "Find the first common positive multiple without overflowing an intermediate product.",
        assumption: "An operand of zero gives zero; an unrepresentable nonzero multiple gives None.",
        example: "checked_lcm(left, right)",
        requires: &["data.euclidean_gcd@0.1.0"],
        aliases: &["checked lcm"],
    }
    "data.align_up_checked@0.1.0" => "align_up_checked.rs" {
        proof: ("align_up_checked.verus", "exact upward alignment in integer arithmetic or rejection when the rounded offset exceeds u64"),
        binding: stringify!(use app_components::align_up_checked::align_up_checked;),
        interface: "align_up_checked(value: u64, alignment: std::num::NonZeroU64) -> Option<u64>",
        name: "Align up checked",
        purpose: "Round an offset upward to a multiple of any nonzero alignment.",
        assumption: "An already aligned offset is unchanged; returns None if rounding would overflow.",
        example: "align_up_checked(value, alignment)",
        requires: &[],
        aliases: &["align up checked"],
    }
    "data.round_ratio_half_even@0.1.0" => "round_ratio_half_even.rs" {
        binding: stringify!(use app_components::round_ratio_half_even::round_ratio_half_even;),
        interface: "round_ratio_half_even(numerator: u64, denominator: std::num::NonZeroU64) -> u64",
        name: "Round ratio half even",
        purpose: "Round a nonnegative rational value to the nearest integer, ties to even.",
        assumption: "Units must be common; compares remainder to its complement to avoid doubling overflow.",
        example: "round_ratio_half_even(numerator, denominator)",
        requires: &[],
        aliases: &["round ratio half even"],
    }
    "data.binomial_coefficient@0.1.0" => "binomial_coefficient.rs" {
        binding: stringify!(use app_components::binomial_coefficient::binomial_coefficient;),
        interface: "binomial_coefficient(n: u32, k: u32) -> Option<u64>",
        name: "Binomial coefficient",
        purpose: "Compute the number of unordered selections without building factorials.",
        assumption: "An impossible selection yields zero; returns None for an unrepresentable coefficient.",
        example: "binomial_coefficient(n, k)",
        requires: &[],
        aliases: &["binomial coefficient"],
    }
    "data.signed_floor_division@0.1.0" => "signed_floor_division.rs" {
        binding: stringify!(use app_components::signed_floor_division::signed_floor_division;),
        interface: "signed_floor_division(value: i64, divisor: std::num::NonZeroI64) -> Option<i64>",
        name: "Signed floor division",
        purpose: "Divide signed integers with rounding toward negative infinity.",
        assumption: "Accepts either divisor sign; returns None when the quotient cannot fit.",
        example: "signed_floor_division(value, divisor)",
        requires: &[],
        aliases: &["signed floor division"],
    }
    "data.checked_power_with_limit@0.1.0" => "checked_power_with_limit.rs" {
        binding: stringify!(use app_components::checked_power_with_limit::checked_power_with_limit;),
        interface: "checked_power_with_limit(base: u64, exponent: u32, limit: u64) -> Option<u64>",
        name: "Checked power with limit",
        purpose: "Raise a base to an integer power subject to a caller-supplied value ceiling.",
        assumption: "Defines base to exponent zero as one, including zero to zero.",
        example: "checked_power_with_limit(base, exponent, limit)",
        requires: &[],
        aliases: &["checked power with limit"],
    }
    "data.prime_factorization@0.1.0" => "prime_factorization.rs" {
        binding: stringify!(use app_components::prime_factorization::prime_factorization;),
        interface: "prime_factorization(mut value: u32) -> Option<Vec<(u32, u32)>>",
        name: "Prime factorization",
        purpose: "Factor a positive integer into ascending prime-exponent pairs.",
        assumption: "Zero has no finite prime factorization; one has an empty factorization.",
        example: "prime_factorization(value)",
        requires: &[],
        aliases: &["prime factorization"],
    }
}
