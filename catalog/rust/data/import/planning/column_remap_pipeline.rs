//! Declarative column remap pipeline for renaming, reordering, defaulting, and dropping columns.
//!
//! ```rust
//! use app_components::column_remap_pipeline::ColumnRemapPipeline;
//! type ColumnTransform = app_components::column_remap_pipeline::ColumnTransform;
//!
//! let rules = [
//!     ColumnTransform::Map {
//!         source: "uid".to_owned(),
//!         target: "user_id".to_owned(),
//!     },
//!     ColumnTransform::MapOrDefault {
//!         source: "region".to_owned(),
//!         target: "region".to_owned(),
//!         default: "unknown".to_owned(),
//!     },
//!     ColumnTransform::Drop { source: "legacy".to_owned() },
//! ];
//! let pipeline = ColumnRemapPipeline::new(&["legacy", "uid", "extra"], &rules);
//! assert!(matches!(
//!     pipeline,
//!     Ok(plan)
//!         if plan.target_headers() == ["user_id", "region"]
//!             && plan.dropped_sources() == ["legacy"]
//!             && plan.unused_sources() == ["extra"]
//! ));
//! ```

use crate::header_index::{HeaderIndex, HeaderIndexError};
use std::collections::BTreeSet;

/// One declarative transform step in a [`ColumnRemapPipeline`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColumnTransform {
    /// Copy an existing source column to `target`.
    Map {
        /// Exact source column name.
        source: String,
        /// Exact output column name.
        target: String,
    },
    /// Copy `source` if present in the source header, otherwise emit `default`.
    MapOrDefault {
        /// Optional exact source column name.
        source: String,
        /// Exact output column name.
        target: String,
        /// Constant fallback emitted when `source` is absent.
        default: String,
    },
    /// Emit a constant column regardless of source headers.
    Constant {
        /// Exact output column name.
        target: String,
        /// Constant value emitted for every row.
        value: String,
    },
    /// Explicitly drop an existing source column.
    Drop {
        /// Exact source column name to drop.
        source: String,
    },
}

/// Errors raised while planning or applying a [`ColumnRemapPipeline`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColumnRemapError {
    /// Source headers failed validation.
    InvalidSourceHeaders(HeaderIndexError),
    /// Rules produced no output columns.
    EmptyOutput,
    /// Output column name was empty.
    BlankTarget {
        /// Zero-based index into the supplied `rules` slice.
        step: usize,
    },
    /// Output column name was declared more than once.
    DuplicateTarget {
        /// Repeated output column name.
        target: String,
    },
    /// Required or dropped source column was not found in `source_headers`.
    MissingSource {
        /// Missing source column name.
        source: String,
        /// Zero-based index into the supplied `rules` slice.
        step: usize,
    },
    /// A source column was both dropped and referenced by another rule, or dropped twice.
    ConflictingSourceRule {
        /// Conflicting source column name.
        source: String,
    },
    /// An input row's cell count did not match `source_headers.len()`.
    RowWidthMismatch {
        /// Expected source column count.
        expected: usize,
        /// Actual cell count in the input row.
        actual: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum OutputPlan {
    Copy(usize),
    Constant(String),
}

/// Compiled schema transform validating unique targets and tracking dropped/unused source columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnRemapPipeline {
    source_width: usize,
    target_headers: Vec<String>,
    plan: Vec<OutputPlan>,
    dropped_sources: Vec<String>,
    unused_sources: Vec<String>,
}

struct BuildState {
    seen_targets: BTreeSet<String>,
    mapped_indices: BTreeSet<usize>,
    dropped_indices: BTreeSet<usize>,
    target_headers: Vec<String>,
    plan: Vec<OutputPlan>,
}

fn validate_target(
    seen_targets: &mut BTreeSet<String>,
    target: &str,
    step: usize,
) -> Result<(), ColumnRemapError> {
    if target.is_empty() {
        return Err(ColumnRemapError::BlankTarget { step });
    }
    if !seen_targets.insert(target.to_owned()) {
        return Err(ColumnRemapError::DuplicateTarget {
            target: target.to_owned(),
        });
    }
    Ok(())
}

fn apply_rule(
    state: &mut BuildState,
    index: &HeaderIndex,
    rule: &ColumnTransform,
    step: usize,
) -> Result<(), ColumnRemapError> {
    match rule {
        ColumnTransform::Map { source, target } => {
            validate_target(&mut state.seen_targets, target, step)?;
            let col = index
                .column(source)
                .ok_or_else(|| ColumnRemapError::MissingSource {
                    source: source.clone(),
                    step,
                })?;
            if state.dropped_indices.contains(&col) {
                return Err(ColumnRemapError::ConflictingSourceRule {
                    source: source.clone(),
                });
            }
            state.mapped_indices.insert(col);
            state.target_headers.push(target.clone());
            state.plan.push(OutputPlan::Copy(col));
        }
        ColumnTransform::MapOrDefault {
            source,
            target,
            default,
        } => {
            validate_target(&mut state.seen_targets, target, step)?;
            if let Some(col) = index.column(source) {
                if state.dropped_indices.contains(&col) {
                    return Err(ColumnRemapError::ConflictingSourceRule {
                        source: source.clone(),
                    });
                }
                state.mapped_indices.insert(col);
                state.plan.push(OutputPlan::Copy(col));
            } else {
                state.plan.push(OutputPlan::Constant(default.clone()));
            }
            state.target_headers.push(target.clone());
        }
        ColumnTransform::Constant { target, value } => {
            validate_target(&mut state.seen_targets, target, step)?;
            state.target_headers.push(target.clone());
            state.plan.push(OutputPlan::Constant(value.clone()));
        }
        ColumnTransform::Drop { source } => {
            let col = index
                .column(source)
                .ok_or_else(|| ColumnRemapError::MissingSource {
                    source: source.clone(),
                    step,
                })?;
            if state.mapped_indices.contains(&col) || !state.dropped_indices.insert(col) {
                return Err(ColumnRemapError::ConflictingSourceRule {
                    source: source.clone(),
                });
            }
        }
    }
    Ok(())
}

impl ColumnRemapPipeline {
    /// Compiles a declarative transform against exact `source_headers`.
    ///
    /// # Errors
    /// Returns [`ColumnRemapError`] on invalid source headers, blank or duplicate
    /// targets, missing source columns, conflicting drop rules, or zero output columns.
    pub fn new(
        source_headers: &[&str],
        rules: &[ColumnTransform],
    ) -> Result<Self, ColumnRemapError> {
        let index =
            HeaderIndex::new(source_headers).map_err(ColumnRemapError::InvalidSourceHeaders)?;
        let mut state = BuildState {
            seen_targets: BTreeSet::new(),
            mapped_indices: BTreeSet::new(),
            dropped_indices: BTreeSet::new(),
            target_headers: Vec::new(),
            plan: Vec::new(),
        };

        for (step, rule) in rules.iter().enumerate() {
            apply_rule(&mut state, &index, rule, step)?;
        }
        if state.target_headers.is_empty() {
            return Err(ColumnRemapError::EmptyOutput);
        }

        let mut dropped_sources = Vec::new();
        let mut unused_sources = Vec::new();
        for (col, &name) in source_headers.iter().enumerate() {
            if state.dropped_indices.contains(&col) {
                dropped_sources.push(name.to_owned());
            } else if !state.mapped_indices.contains(&col) {
                unused_sources.push(name.to_owned());
            }
        }

        Ok(Self {
            source_width: index.width(),
            target_headers: state.target_headers,
            plan: state.plan,
            dropped_sources,
            unused_sources,
        })
    }

    /// Output column names in transformed order.
    #[must_use]
    pub fn target_headers(&self) -> &[String] {
        &self.target_headers
    }

    /// Explicitly dropped source column names in original source order.
    #[must_use]
    pub fn dropped_sources(&self) -> &[String] {
        &self.dropped_sources
    }

    /// Source column names neither mapped nor explicitly dropped, in original source order.
    #[must_use]
    pub fn unused_sources(&self) -> &[String] {
        &self.unused_sources
    }

    /// Transforms one exact-width source row into target column order.
    ///
    /// # Errors
    /// Returns [`ColumnRemapError::RowWidthMismatch`] if `row.len()` differs from source width.
    pub fn apply_row(&self, row: &[&str]) -> Result<Vec<String>, ColumnRemapError> {
        if row.len() != self.source_width {
            return Err(ColumnRemapError::RowWidthMismatch {
                expected: self.source_width,
                actual: row.len(),
            });
        }
        Ok(self
            .plan
            .iter()
            .map(|item| match item {
                OutputPlan::Copy(col) => row[*col].to_owned(),
                OutputPlan::Constant(value) => value.clone(),
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renames_reorders_defaults_drops_and_reports_unused_columns() {
        let rules = [
            ColumnTransform::Constant {
                target: "source".to_owned(),
                value: "csv".to_owned(),
            },
            ColumnTransform::MapOrDefault {
                source: "country".to_owned(),
                target: "country".to_owned(),
                default: "US".to_owned(),
            },
            ColumnTransform::MapOrDefault {
                source: "name".to_owned(),
                target: "full_name".to_owned(),
                default: "fallback".to_owned(),
            },
            ColumnTransform::Map {
                source: "id".to_owned(),
                target: "user_id".to_owned(),
            },
            ColumnTransform::Drop {
                source: "legacy".to_owned(),
            },
        ];
        let pipeline = ColumnRemapPipeline::new(&["id", "legacy", "name", "unused"], &rules)
            .expect("valid rules");
        assert_eq!(
            pipeline.target_headers(),
            ["source", "country", "full_name", "user_id"]
        );
        assert_eq!(pipeline.dropped_sources(), ["legacy"]);
        assert_eq!(pipeline.unused_sources(), ["unused"]);
        assert_eq!(
            pipeline.apply_row(&["7", "old", "Ada", "ignored"]),
            Ok(vec![
                "csv".to_owned(),
                "US".to_owned(),
                "Ada".to_owned(),
                "7".to_owned(),
            ])
        );
    }

    #[test]
    fn rejects_duplicate_and_blank_targets_and_empty_output() {
        assert_eq!(
            ColumnRemapPipeline::new(
                &["a"],
                &[ColumnTransform::Drop {
                    source: "a".to_owned()
                }]
            ),
            Err(ColumnRemapError::EmptyOutput)
        );
        assert_eq!(
            ColumnRemapPipeline::new(
                &["a"],
                &[ColumnTransform::Map {
                    source: "a".to_owned(),
                    target: String::new(),
                }]
            ),
            Err(ColumnRemapError::BlankTarget { step: 0 })
        );
        assert_eq!(
            ColumnRemapPipeline::new(
                &["a"],
                &[
                    ColumnTransform::Map {
                        source: "a".to_owned(),
                        target: "x".to_owned(),
                    },
                    ColumnTransform::Constant {
                        target: "x".to_owned(),
                        value: "v".to_owned(),
                    },
                ]
            ),
            Err(ColumnRemapError::DuplicateTarget {
                target: "x".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_missing_sources_conflicting_drops_and_ragged_rows() {
        assert_eq!(
            ColumnRemapPipeline::new(
                &["a"],
                &[ColumnTransform::Map {
                    source: "b".to_owned(),
                    target: "x".to_owned(),
                }]
            ),
            Err(ColumnRemapError::MissingSource {
                source: "b".to_owned(),
                step: 0,
            })
        );
        assert_eq!(
            ColumnRemapPipeline::new(
                &["a"],
                &[
                    ColumnTransform::Map {
                        source: "a".to_owned(),
                        target: "x".to_owned(),
                    },
                    ColumnTransform::Drop {
                        source: "a".to_owned(),
                    },
                ]
            ),
            Err(ColumnRemapError::ConflictingSourceRule {
                source: "a".to_owned(),
            })
        );
        assert_eq!(
            ColumnRemapPipeline::new(
                &["a"],
                &[
                    ColumnTransform::Drop {
                        source: "a".to_owned(),
                    },
                    ColumnTransform::Drop {
                        source: "a".to_owned(),
                    },
                ]
            ),
            Err(ColumnRemapError::ConflictingSourceRule {
                source: "a".to_owned(),
            })
        );
        let pipeline = ColumnRemapPipeline::new(
            &["a", "b"],
            &[ColumnTransform::Map {
                source: "a".to_owned(),
                target: "a".to_owned(),
            }],
        )
        .expect("valid plan");
        assert_eq!(
            pipeline.apply_row(&["only_one"]),
            Err(ColumnRemapError::RowWidthMismatch {
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn rejects_invalid_source_headers() {
        assert_eq!(
            ColumnRemapPipeline::new(
                &["a", "a"],
                &[ColumnTransform::Constant {
                    target: "x".to_owned(),
                    value: "1".to_owned(),
                }]
            ),
            Err(ColumnRemapError::InvalidSourceHeaders(
                HeaderIndexError::Duplicate {
                    name: "a".to_owned(),
                    first: 0,
                    repeated: 1,
                }
            ))
        );
    }
}
