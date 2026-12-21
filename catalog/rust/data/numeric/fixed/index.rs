modules! {
    "data.interpolate_integer_endpoints@0.1.0" => "interpolate_integer_endpoints.rs" {
        binding: stringify!(use app_components::interpolate_integer_endpoints::interpolate_integer_endpoints;),
        interface: "interpolate_integer_endpoints(start_tick: u64, end_tick: u64, query: u64, start_value: i32, end_value: i32) -> Option<i32>",
        name: "Interpolate integer endpoints",
        purpose: "Interpolate an integer value between two tick-indexed endpoints using exact widened arithmetic.",
        assumption: "Ticks must be strictly ascending and query must be inclusive within them; fractions truncate toward zero in the interpolated delta.",
        example: "interpolate_integer_endpoints(start_tick, end_tick, query, start_value, end_value)",
        requires: &[],
        aliases: &["interpolate integer endpoints"],
    }
    "data.fixed_dot_product@0.1.0" => "fixed_dot_product.rs" {
        binding: stringify!(use app_components::fixed_dot_product::fixed_dot_product;),
        interface: "fixed_dot_product(left: &[i32], right: &[i32], denominator: std::num::NonZeroU64) -> Option<i64>",
        name: "Fixed dot product",
        purpose: "Calculate the dot product of signed integer vectors then scale by a positive denominator.",
        assumption: "Requires matching lengths; all inputs use compatible fixed units; division truncates toward zero.",
        example: "fixed_dot_product(&left, &right, denominator)",
        requires: &[],
        aliases: &["fixed dot product"],
    }
    "data.linear_regression_integer_moments@0.1.0" => "linear_regression_integer_moments.rs" {
        binding: stringify!(use app_components::linear_regression_integer_moments::linear_regression_integer_moments;),
        interface: "linear_regression_integer_moments(points: &[(i32, i32)]) -> Option<(i128, i128)>",
        name: "Linear regression integer moments",
        purpose: "Return numerator and positive denominator of the exact least-squares slope.",
        assumption: "Requires at least two distinct x positions; repeated x values otherwise count normally; checked accumulations reject unrepresentable moments.",
        example: "linear_regression_integer_moments(&points)",
        requires: &[],
        aliases: &["linear regression integer moments"],
    }
    "data.rescale_range@0.1.0" => "rescale_range.rs" {
        binding: stringify!(use app_components::rescale_range::rescale_range;),
        interface: "rescale_range(value: i32, source: (i32, i32), destination: (i32, i32)) -> Option<i32>",
        name: "Rescale range",
        purpose: "Map an integer value from an ascending bounded source range into an ascending or descending destination range.",
        assumption: "Source must be strictly increasing and value within it; output truncates the interpolated delta toward zero.",
        example: "rescale_range(value, source, destination)",
        requires: &[],
        aliases: &["rescale range"],
    }
    "data.decimal_ratio_digits@0.1.0" => "decimal_ratio_digits.rs" {
        binding: stringify!(use app_components::decimal_ratio_digits::decimal_ratio_digits;),
        interface: "decimal_ratio_digits(numerator: u64, denominator: std::num::NonZeroU64, digits: usize, max_digits: usize) -> Option<(u64, Vec<u8>)>",
        name: "Decimal ratio digits",
        purpose: "Expand an unsigned rational quantity into a whole part and bounded decimal digits without floating-point arithmetic.",
        assumption: "Returns exactly the requested number of fractional digits, truncating without rounding; precision must fit the explicit budget and allocation must be reservable.",
        example: "decimal_ratio_digits(numerator, denominator, digits, max_digits)",
        requires: &[],
        aliases: &["decimal ratio digits"],
    }
    "data.signed_modular_distance@0.1.0" => "signed_modular_distance.rs" {
        binding: stringify!(use app_components::signed_modular_distance::signed_modular_distance;),
        interface: "signed_modular_distance(from: u32, to: u32, modulus: std::num::NonZeroU32) -> Option<i64>",
        name: "Signed modular distance",
        purpose: "Find the shortest signed displacement between two positions on a modular axis.",
        assumption: "Positions must be below modulus; ties at half a turn choose the positive direction.",
        example: "signed_modular_distance(from, to, modulus)",
        requires: &[],
        aliases: &["signed modular distance"],
    }
}
