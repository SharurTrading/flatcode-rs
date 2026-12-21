modules! {
    "data.first_feasible_integer@0.1.0" => "first_feasible_integer.rs" {
        binding: stringify!(use app_components::first_feasible_integer::first_feasible_integer;),
        interface: "first_feasible_integer<E>(lower: u64, upper: u64, feasible: impl FnMut(u64) -> Result<bool,E>) -> Result<Option<u64>,FeasibilityError<E>>",
        name: "First feasible integer",
        purpose: "Find the smallest feasible integer in an inclusive bounded interval using a fallible monotone predicate.",
        assumption: "Feasibility must transition at most once from false to true. No feasible point produces a valid absent result; inverted bounds or predicate failure produce typed errors.",
        example: "first_feasible_integer(lower, upper, feasible)",
        requires: &[],
        aliases: &["first feasible integer"],
    }
    "data.first_unimodal_maximum@0.1.0" => "first_unimodal_maximum.rs" {
        binding: stringify!(use app_components::first_unimodal_maximum::first_unimodal_maximum;),
        interface: "first_unimodal_maximum<E, V: Ord>(lower: u64, upper: u64, mut evaluate: impl FnMut(u64) -> Result<V,E>) -> Result<Option<u64>,E>",
        name: "First unimodal maximum",
        purpose: "Locate the earliest maximum of a discrete unimodal objective on a bounded inclusive range.",
        assumption: "Objective must be strictly increasing before its maximum plateau and strictly decreasing after it; caller evaluation must be deterministic.",
        example: "first_unimodal_maximum(lower, upper, evaluate)",
        requires: &[],
        aliases: &["first unimodal maximum"],
    }
}
