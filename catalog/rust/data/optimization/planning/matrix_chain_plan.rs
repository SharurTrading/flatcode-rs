//! Minimum scalar-operation order for a compatible matrix chain.

/// Failure to plan the matrix multiplications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainError {
    /// The chain needs at least two dimensions.
    EmptyChain,
    /// A matrix dimension is zero.
    ZeroDimension(usize),
    /// The square table exceeds the configured cell budget or index range.
    TableLimit,
    /// Even the cheapest multiplication plan exceeds `u128`.
    CostOverflow,
}

/// One matrix multiplication over two adjacent input subchains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainStep {
    /// First original matrix in the left operand.
    pub start: usize,
    /// First original matrix in the right operand.
    pub split: usize,
    /// Exclusive end of the right operand.
    pub end: usize,
}

/// A minimum-cost evaluation order.
#[derive(Debug, PartialEq, Eq)]
pub struct MatrixChainPlan {
    /// Scalar multiplications, assuming conventional matrix multiplication.
    pub scalar_multiplications: u128,
    /// Evaluation order, with intermediate operands prepared before use.
    pub steps: Vec<ChainStep>,
}

#[derive(Clone, Copy)]
struct Cell {
    cost: u128,
    split: Option<usize>,
}

/// Plans a sequence of conventional matrix multiplications with minimum scalar cost.
///
/// Matrix `i` has dimensions `dimensions[i] × dimensions[i+1]`, so adjacent
/// matrices are compatible by construction. A single matrix needs no operations.
/// Ties prefer the lowest split index in each subchain. The caller budgets
/// a square table of matrix count, with cubic work in matrix count.
///
/// # Errors
/// Rejects empty chains, zero dimensions, a table outside the cell budget or
/// index range, and a minimum total cost that cannot fit in `u128`.
pub fn matrix_chain_plan(
    dimensions: &[u64],
    max_cells: usize,
) -> Result<MatrixChainPlan, ChainError> {
    if dimensions.len() < 2 {
        return Err(ChainError::EmptyChain);
    }
    if let Some(index) = dimensions.iter().position(|&dimension| dimension == 0) {
        return Err(ChainError::ZeroDimension(index));
    }
    let matrices = dimensions.len().saturating_sub(1);
    if matrices
        .checked_mul(matrices)
        .ok_or(ChainError::TableLimit)?
        > max_cells
    {
        return Err(ChainError::TableLimit);
    }

    let mut table = vec![vec![None; matrices]; matrices];
    for (i, row) in table.iter_mut().enumerate() {
        row[i] = Some(Cell {
            cost: 0,
            split: None,
        });
    }
    for length in 2..=matrices {
        for start in 0..=matrices.saturating_sub(length) {
            let end = start.saturating_add(length).saturating_sub(1);
            let best = (start..end)
                .filter_map(|split| {
                    let right_start = split.saturating_add(1);
                    let scalar = u128::from(dimensions[start])
                        .checked_mul(u128::from(dimensions[right_start]))?
                        .checked_mul(u128::from(dimensions[end.saturating_add(1)]))?;
                    let cost = table[start][split]?
                        .cost
                        .checked_add(table[right_start][end]?.cost)?
                        .checked_add(scalar)?;
                    Some(Cell {
                        cost,
                        split: Some(split),
                    })
                })
                .min_by_key(|cell| cell.cost);
            table[start][end] = best;
        }
    }

    let last = matrices.saturating_sub(1);
    let scalar_multiplications = table[0][last].ok_or(ChainError::CostOverflow)?.cost;
    let mut pending = vec![(0, last, false)];
    let mut steps = Vec::new();
    while let Some((start, end, operands_ready)) = pending.pop() {
        let Some(split) = table[start][end].ok_or(ChainError::CostOverflow)?.split else {
            continue;
        };
        let right_start = split.saturating_add(1);
        if operands_ready {
            steps.push(ChainStep {
                start,
                split: right_start,
                end: end.saturating_add(1),
            });
        } else {
            pending.extend([
                (start, end, true),
                (right_start, end, false),
                (start, split, false),
            ]);
        }
    }
    Ok(MatrixChainPlan {
        scalar_multiplications,
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_the_cheaper_association_and_emits_operands_before_their_use() {
        assert_eq!(
            matrix_chain_plan(&[30, 35, 15, 5, 10, 20, 25], 36),
            Ok(MatrixChainPlan {
                scalar_multiplications: 15125,
                steps: vec![
                    ChainStep {
                        start: 1,
                        split: 2,
                        end: 3
                    },
                    ChainStep {
                        start: 0,
                        split: 1,
                        end: 3
                    },
                    ChainStep {
                        start: 3,
                        split: 4,
                        end: 5
                    },
                    ChainStep {
                        start: 3,
                        split: 5,
                        end: 6
                    },
                    ChainStep {
                        start: 0,
                        split: 3,
                        end: 6
                    },
                ],
            })
        );
    }

    #[test]
    fn equal_cost_associations_prefer_the_lowest_split_index() {
        assert_eq!(
            matrix_chain_plan(&[2, 2, 2, 2], 9),
            Ok(MatrixChainPlan {
                scalar_multiplications: 16,
                steps: vec![
                    ChainStep {
                        start: 1,
                        split: 2,
                        end: 3
                    },
                    ChainStep {
                        start: 0,
                        split: 1,
                        end: 3
                    }
                ],
            })
        );
    }

    #[test]
    fn overflowing_candidates_do_not_hide_a_representable_optimum() {
        assert_eq!(
            matrix_chain_plan(&[u64::MAX, 1, u64::MAX, 1], 9),
            Ok(MatrixChainPlan {
                scalar_multiplications: u128::from(u64::MAX).saturating_mul(2),
                steps: vec![
                    ChainStep {
                        start: 1,
                        split: 2,
                        end: 3
                    },
                    ChainStep {
                        start: 0,
                        split: 1,
                        end: 3
                    }
                ],
            })
        );
    }

    #[test]
    fn rejects_overflow_when_every_plan_is_unrepresentable() {
        assert_eq!(
            matrix_chain_plan(&[u64::MAX, u64::MAX, u64::MAX], 4),
            Err(ChainError::CostOverflow)
        );
    }

    #[test]
    fn single_matrix_requires_no_multiplication() {
        assert_eq!(
            matrix_chain_plan(&[4, 8], 1),
            Ok(MatrixChainPlan {
                scalar_multiplications: 0,
                steps: vec![]
            })
        );
    }

    #[test]
    fn rejects_missing_or_zero_dimensions_and_small_table_budget() {
        assert_eq!(matrix_chain_plan(&[], 0), Err(ChainError::EmptyChain));
        assert_eq!(matrix_chain_plan(&[5], 1), Err(ChainError::EmptyChain));
        assert_eq!(
            matrix_chain_plan(&[2, 0, 3], 4),
            Err(ChainError::ZeroDimension(1))
        );
        assert_eq!(
            matrix_chain_plan(&[2, 2, 3], 3),
            Err(ChainError::TableLimit)
        );
    }

    #[test]
    fn compares_every_parenthesization_of_small_three_matrix_chains() {
        for a in 1..=3_u64 {
            for b in 1..=3_u64 {
                for c in 1..=3_u64 {
                    for d in 1..=3_u64 {
                        let left = a
                            .saturating_mul(b)
                            .saturating_mul(c)
                            .saturating_add(a.saturating_mul(c).saturating_mul(d));
                        let right = b
                            .saturating_mul(c)
                            .saturating_mul(d)
                            .saturating_add(a.saturating_mul(b).saturating_mul(d));
                        let plan = matrix_chain_plan(&[a, b, c, d], 9).expect("small dimensions");
                        assert_eq!(plan.scalar_multiplications, u128::from(left.min(right)));
                    }
                }
            }
        }
    }
}
