modules! {
    "data.fractional_rate_accumulator@0.1.0" => "fractional_rate_accumulator.rs" {
        binding: stringify!(use app_components::fractional_rate_accumulator::FractionalRateAccumulator;),
        interface: "FractionalRateAccumulator::new(numerator,denominator:NonZeroU64), advance(ticks)->Option<u64>, remainder()->u64",
        name: "Fractional rate accumulator",
        purpose: "Accumulate an exact rational rate over integer time increments while carrying fractional remainder.",
        assumption: "Rate units are numerator per denominator ticks; emitted whole units are truncated and the remainder persists between calls; if whole units exceed u64 the prior remainder is preserved and None is returned.",
        example: "FractionalRateAccumulator::new(numerator, denominator)",
        requires: &[],
        aliases: &["fractional rate accumulator"],
    }
    "data.integer_exponential_smoother@0.1.0" => "integer_exponential_smoother.rs" {
        binding: stringify!(use app_components::integer_exponential_smoother::IntegerExponentialSmoother;),
        interface: "IntegerExponentialSmoother::new(weight,denominator:NonZeroU32), observe(sample:i64)->i64, value()->Option<i64>",
        name: "Integer exponential smoother",
        purpose: "Maintain an exponentially weighted integer measurement with an exact rational smoothing coefficient.",
        assumption: "Weight lies between zero and denominator inclusive; first observation initializes the state; weighted blends truncate toward zero.",
        example: "IntegerExponentialSmoother::new(weight, denominator)",
        requires: &[],
        aliases: &["integer exponential smoother"],
    }
    "data.stream_window_sum@0.1.0" => "stream_window_sum.rs" {
        binding: stringify!(use app_components::stream_window_sum::StreamWindowSum;),
        interface: "StreamWindowSum::new(capacity:NonZeroUsize), push(sample:i64), sum()->i128, count()->usize, is_full()->bool",
        name: "Stream window sum",
        purpose: "Maintain the exact sum of a fixed-count rolling window over incoming signed observations.",
        assumption: "Each new value moves the window by one; early windows include only received samples.",
        example: "StreamWindowSum::new(capacity)",
        requires: &[],
        aliases: &["stream window sum"],
    }
}
