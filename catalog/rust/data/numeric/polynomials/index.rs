modules! {
    "data.checked_polynomial_value@0.1.0" => "checked_polynomial_value.rs" {
        binding: stringify!(use app_components::checked_polynomial_value::checked_polynomial_value;),
        interface: "checked_polynomial_value(coefficients: &[i64], x: i64) -> Option<i128>",
        name: "Checked polynomial value",
        purpose: "Evaluate signed integer polynomial coefficients using Horner's method with checked arithmetic.",
        assumption: "Coefficients are ascending by degree; an empty coefficient sequence represents zero.",
        example: "checked_polynomial_value(&coefficients, x)",
        requires: &[],
        aliases: &["checked polynomial value"],
    }
    "data.checked_polynomial_derivative@0.1.0" => "checked_polynomial_derivative.rs" {
        binding: stringify!(use app_components::checked_polynomial_derivative::checked_polynomial_derivative;),
        interface: "checked_polynomial_derivative(coefficients: &[i64]) -> Option<Vec<i128>>",
        name: "Checked polynomial derivative",
        purpose: "Construct exact derivative coefficients for an integer polynomial.",
        assumption: "Coefficients are ascending by degree; constants and the empty polynomial have an empty derivative.",
        example: "checked_polynomial_derivative(&coefficients)",
        requires: &[],
        aliases: &["checked polynomial derivative"],
    }
    "data.finite_difference_rows@0.1.0" => "finite_difference_rows.rs" {
        binding: stringify!(use app_components::finite_difference_rows::finite_difference_rows;),
        interface: "finite_difference_rows(samples: &[i64], max_cells: usize) -> Option<Vec<Vec<i128>>>",
        name: "Finite difference rows",
        purpose: "Build successive exact finite-difference rows for an ordered integer sequence.",
        assumption: "Adjacent differences are next minus prior, retaining rows until length one; total stored cells must fit the explicit budget and allocations must be reservable; differences must fit i128.",
        example: "finite_difference_rows(&samples, max_cells)",
        requires: &[],
        aliases: &["finite difference rows"],
    }
    "data.extrapolate_difference_next@0.1.0" => "extrapolate_difference_next.rs" {
        binding: stringify!(use app_components::extrapolate_difference_next::extrapolate_difference_next;),
        interface: "extrapolate_difference_next(samples: &[i64], max_cells: usize) -> Option<i128>",
        name: "Extrapolate difference next",
        purpose: "Extrapolate one additional equally spaced sample via the terminal finite differences of the observed sequence.",
        assumption: "Produces the arithmetic extension implied by the observed finite-difference table, without assumptions about real future measurements.",
        example: "extrapolate_difference_next(&samples, max_cells)",
        requires: &["data.finite_difference_rows@0.1.0"],
        aliases: &["extrapolate difference next"],
    }
}
