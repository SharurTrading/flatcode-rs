modules! {
    "data.matrix_chain_plan@0.1.0" => "matrix_chain_plan.rs" {
        binding: stringify!(use app_components::matrix_chain_plan::matrix_chain_plan;),
        interface: "matrix_chain_plan(dimensions: &[u64], max_cells: usize) -> Result<MatrixChainPlan, ChainError>",
        name: "Optimal matrix chain order",
        purpose: "Recover a multiplication order minimizing conventional scalar multiplications for an unchanged matrix product.",
        assumption: "Positive shared dimensions, at least one matrix. Returned steps are adjacent subchains in dependency order, ties favor earliest split. Caller budgets a square table and cubic work. Checked u128 costs.",
        example: "Choose parenthesization before multiplying a chain of dense matrices with different shapes.",
        requires: &[],
        aliases: &["matrix chain multiplication", "optimal parenthesization", "minimize multiplication cost", "dynamic programming order"],
    }
}
