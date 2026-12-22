//! Classify differences between ordered field schemas as compatible, warning, or breaking.
//!
//! ```rust
//! use app_components::schema_compatibility::compare_schemas;
//! type FieldSpec<N, T> = app_components::schema_compatibility::FieldSpec<N, T>;
//!
//! let old = [
//!     FieldSpec {
//!         name: "id",
//!         type_tag: "u64",
//!         required: true,
//!         has_default: false,
//!     },
//!     FieldSpec {
//!         name: "note",
//!         type_tag: "str",
//!         required: false,
//!         has_default: false,
//!     },
//! ];
//! let new = [
//!     FieldSpec {
//!         name: "id",
//!         type_tag: "u64",
//!         required: true,
//!         has_default: false,
//!     },
//!     FieldSpec {
//!         name: "note",
//!         type_tag: "str",
//!         required: true,
//!         has_default: false,
//!     },
//! ];
//! assert!(matches!(
//!     compare_schemas(&old, &new),
//!     Ok(report) if report.overall == app_components::schema_compatibility::Compatibility::Breaking
//!         && report.differences[0].reason == app_components::schema_compatibility::ChangeReason::MadeRequiredWithoutDefault
//! ));
//! ```

use std::{
    collections::{BTreeMap, btree_map::Entry},
    error::Error,
    fmt,
};

/// Ordered field declaration describing identity, type, nullability, and default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldSpec<N, T> {
    /// Stable field identifier unique within a schema.
    pub name: N,
    /// Caller-defined type identifier compared for exact equality.
    pub type_tag: T,
    /// Whether records must supply a value for this field.
    pub required: bool,
    /// Whether missing values fall back to a schema default.
    pub has_default: bool,
}

/// Severity classification of a schema change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Compatibility {
    /// Safe change preserving compatibility across readers and writers.
    Compatible,
    /// Potentially disruptive change that callers should review.
    Warning,
    /// Incompatible change expected to break existing readers or writers.
    Breaking,
}

/// Specific reason a field change received its [`Compatibility`] rating.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeReason {
    /// Optional field added to the new schema.
    AddedOptional,
    /// Required field added with a default fallback.
    AddedRequiredWithDefault,
    /// Required field added without a default fallback.
    AddedRequiredWithoutDefault,
    /// Optional field removed from the new schema.
    RemovedOptional,
    /// Required field removed from the new schema.
    RemovedRequired,
    /// Field type tag changed.
    TypeChanged,
    /// Field changed from optional to required with a default fallback.
    MadeRequiredWithDefault,
    /// Field changed from optional to required without a default fallback.
    MadeRequiredWithoutDefault,
    /// Field changed from required to optional.
    MadeOptional,
    /// Default fallback removed from a field that remains required.
    DefaultRemoved,
    /// Default fallback added to a field.
    DefaultAdded,
    /// Shared field changed relative order between old and new schemas.
    Reordered,
}

/// One classified difference for a named field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaDifference<'a, N> {
    /// Name of the affected field.
    pub field: &'a N,
    /// Severity classification for this difference.
    pub compatibility: Compatibility,
    /// Exact reason this difference was emitted.
    pub reason: ChangeReason,
}

/// Complete compatibility report between an old and new schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaReport<'a, N> {
    /// Worst compatibility level across all differences (`Compatible` if empty).
    pub overall: Compatibility,
    /// All field-level differences detected.
    pub differences: Vec<SchemaDifference<'a, N>>,
}

/// Which side of a schema comparison contained a duplicate field name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaSide {
    /// Previous baseline schema.
    Old,
    /// Candidate replacement schema.
    New,
}

/// Error returned when an input schema declares duplicate field names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DuplicateFieldError<'a, N> {
    /// Schema containing the duplicate.
    pub side: SchemaSide,
    /// Repeated field name.
    pub field: &'a N,
    /// Zero-based index of the first declaration.
    pub first_index: usize,
    /// Zero-based index of the duplicate declaration.
    pub duplicate_index: usize,
}

impl<N: fmt::Display> fmt::Display for DuplicateFieldError<'_, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let side = match self.side {
            SchemaSide::Old => "old",
            SchemaSide::New => "new",
        };
        write!(
            f,
            "duplicate field '{}' in {side} schema at indices {} and {}",
            self.field, self.first_index, self.duplicate_index
        )
    }
}

impl<N: fmt::Display + fmt::Debug> Error for DuplicateFieldError<'_, N> {}

type SchemaIndex<'a, N, T> = BTreeMap<&'a N, (usize, &'a FieldSpec<N, T>)>;

fn index_schema<'a, N: Ord, T>(
    schema: &'a [FieldSpec<N, T>],
    side: SchemaSide,
) -> Result<SchemaIndex<'a, N, T>, DuplicateFieldError<'a, N>> {
    let mut index: BTreeMap<&'a N, (usize, &'a FieldSpec<N, T>)> = BTreeMap::new();
    for (pos, spec) in schema.iter().enumerate() {
        match index.entry(&spec.name) {
            Entry::Occupied(occupied) => {
                return Err(DuplicateFieldError {
                    side,
                    field: &spec.name,
                    first_index: occupied.get().0,
                    duplicate_index: pos,
                });
            }
            Entry::Vacant(vacant) => {
                vacant.insert((pos, spec));
            }
        }
    }
    Ok(index)
}

fn push_diff<'a, N>(
    diffs: &mut Vec<SchemaDifference<'a, N>>,
    overall: &mut Compatibility,
    field: &'a N,
    compatibility: Compatibility,
    reason: ChangeReason,
) {
    if compatibility > *overall {
        *overall = compatibility;
    }
    diffs.push(SchemaDifference {
        field,
        compatibility,
        reason,
    });
}

fn compare_shared_field<'a, N, T: Eq>(
    old_spec: &FieldSpec<N, T>,
    new_spec: &'a FieldSpec<N, T>,
    diffs: &mut Vec<SchemaDifference<'a, N>>,
    overall: &mut Compatibility,
) {
    if old_spec.type_tag != new_spec.type_tag {
        push_diff(
            diffs,
            overall,
            &new_spec.name,
            Compatibility::Breaking,
            ChangeReason::TypeChanged,
        );
    }
    match (old_spec.required, new_spec.required) {
        (false, true) => {
            let (compat, reason) = if new_spec.has_default {
                (
                    Compatibility::Warning,
                    ChangeReason::MadeRequiredWithDefault,
                )
            } else {
                (
                    Compatibility::Breaking,
                    ChangeReason::MadeRequiredWithoutDefault,
                )
            };
            push_diff(diffs, overall, &new_spec.name, compat, reason);
        }
        (true, false) => {
            push_diff(
                diffs,
                overall,
                &new_spec.name,
                Compatibility::Compatible,
                ChangeReason::MadeOptional,
            );
        }
        (true, true) | (false, false) => {}
    }
    match (old_spec.has_default, new_spec.has_default) {
        (true, false) if old_spec.required && new_spec.required => {
            push_diff(
                diffs,
                overall,
                &new_spec.name,
                Compatibility::Warning,
                ChangeReason::DefaultRemoved,
            );
        }
        (false, true) => {
            push_diff(
                diffs,
                overall,
                &new_spec.name,
                Compatibility::Compatible,
                ChangeReason::DefaultAdded,
            );
        }
        (true | false, false) | (true, true) => {}
    }
}

/// Compares `old_schema` against `new_schema` and reports every compatibility
/// difference, including relative reordering among shared fields.
///
/// Inserting or removing fields without changing the relative order of the
/// remaining shared fields does not trigger [`ChangeReason::Reordered`].
///
/// # Errors
/// Returns [`DuplicateFieldError`] if either schema repeats a field name.
pub fn compare_schemas<'a, N: Ord, T: Eq>(
    old_schema: &'a [FieldSpec<N, T>],
    new_schema: &'a [FieldSpec<N, T>],
) -> Result<SchemaReport<'a, N>, DuplicateFieldError<'a, N>> {
    let old_index = index_schema(old_schema, SchemaSide::Old)?;
    let new_index = index_schema(new_schema, SchemaSide::New)?;
    let mut diffs = Vec::new();
    let mut overall = Compatibility::Compatible;

    for old_spec in old_schema {
        if !new_index.contains_key(&old_spec.name) {
            let (compat, reason) = if old_spec.required {
                (Compatibility::Breaking, ChangeReason::RemovedRequired)
            } else {
                (Compatibility::Warning, ChangeReason::RemovedOptional)
            };
            push_diff(&mut diffs, &mut overall, &old_spec.name, compat, reason);
        }
    }

    let old_shared_rank: BTreeMap<&'a N, usize> = old_schema
        .iter()
        .filter(|spec| new_index.contains_key(&spec.name))
        .enumerate()
        .map(|(rank, spec)| (&spec.name, rank))
        .collect();
    let mut new_shared_rank: usize = 0;

    for new_spec in new_schema {
        if let Some(&(_, old_spec)) = old_index.get(&new_spec.name) {
            if let Some(&expected_rank) = old_shared_rank.get(&new_spec.name)
                && expected_rank != new_shared_rank
            {
                push_diff(
                    &mut diffs,
                    &mut overall,
                    &new_spec.name,
                    Compatibility::Warning,
                    ChangeReason::Reordered,
                );
            }
            new_shared_rank = new_shared_rank.saturating_add(1);
            compare_shared_field(old_spec, new_spec, &mut diffs, &mut overall);
        } else {
            let (compat, reason) = if !new_spec.required {
                (Compatibility::Compatible, ChangeReason::AddedOptional)
            } else if new_spec.has_default {
                (
                    Compatibility::Warning,
                    ChangeReason::AddedRequiredWithDefault,
                )
            } else {
                (
                    Compatibility::Breaking,
                    ChangeReason::AddedRequiredWithoutDefault,
                )
            };
            push_diff(&mut diffs, &mut overall, &new_spec.name, compat, reason);
        }
    }

    Ok(SchemaReport {
        overall,
        differences: diffs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_additions_removals_type_default_and_required_changes() {
        fn field(
            name: &'static str,
            type_tag: &'static str,
            required: bool,
            has_default: bool,
        ) -> FieldSpec<&'static str, &'static str> {
            FieldSpec {
                name,
                type_tag,
                required,
                has_default,
            }
        }

        let old = [
            field("id", "u64", true, false),
            field("count", "i32", true, true),
            field("old_opt", "str", false, false),
            field("old_req", "str", true, false),
        ];
        let new = [
            FieldSpec {
                name: "id",
                type_tag: "u64",
                required: true,
                has_default: false,
            },
            FieldSpec {
                name: "count",
                type_tag: "i64",
                required: true,
                has_default: false,
            },
            FieldSpec {
                name: "extra_opt",
                type_tag: "bool",
                required: false,
                has_default: false,
            },
            FieldSpec {
                name: "extra_req_def",
                type_tag: "u8",
                required: true,
                has_default: true,
            },
            FieldSpec {
                name: "extra_req",
                type_tag: "u8",
                required: true,
                has_default: false,
            },
        ];
        let report = compare_schemas(&old, &new).unwrap();
        assert_eq!(report.overall, Compatibility::Breaking);
        let reasons: Vec<(&str, Compatibility, ChangeReason)> = report
            .differences
            .iter()
            .map(|d| (*d.field, d.compatibility, d.reason))
            .collect();
        assert_eq!(
            reasons,
            vec![
                (
                    "old_opt",
                    Compatibility::Warning,
                    ChangeReason::RemovedOptional
                ),
                (
                    "old_req",
                    Compatibility::Breaking,
                    ChangeReason::RemovedRequired
                ),
                ("count", Compatibility::Breaking, ChangeReason::TypeChanged),
                (
                    "count",
                    Compatibility::Warning,
                    ChangeReason::DefaultRemoved
                ),
                (
                    "extra_opt",
                    Compatibility::Compatible,
                    ChangeReason::AddedOptional
                ),
                (
                    "extra_req_def",
                    Compatibility::Warning,
                    ChangeReason::AddedRequiredWithDefault
                ),
                (
                    "extra_req",
                    Compatibility::Breaking,
                    ChangeReason::AddedRequiredWithoutDefault
                ),
            ]
        );
    }

    #[test]
    fn distinguishes_relative_reordering_from_field_insertion() {
        let a = FieldSpec {
            name: "a",
            type_tag: "u8",
            required: true,
            has_default: false,
        };
        let b = FieldSpec {
            name: "b",
            type_tag: "u8",
            required: true,
            has_default: false,
        };
        let mid = FieldSpec {
            name: "mid",
            type_tag: "u8",
            required: false,
            has_default: false,
        };
        let base = [a, b];
        let with_mid = [a, mid, b];
        let inserted = compare_schemas(&base, &with_mid).unwrap();
        assert_eq!(inserted.overall, Compatibility::Compatible);
        assert_eq!(
            inserted.differences,
            vec![SchemaDifference {
                field: &"mid",
                compatibility: Compatibility::Compatible,
                reason: ChangeReason::AddedOptional,
            }]
        );
        let reordered = [b, a];
        let swapped = compare_schemas(&base, &reordered).unwrap();
        assert_eq!(swapped.overall, Compatibility::Warning);
        assert_eq!(
            swapped.differences,
            vec![
                SchemaDifference {
                    field: &"b",
                    compatibility: Compatibility::Warning,
                    reason: ChangeReason::Reordered,
                },
                SchemaDifference {
                    field: &"a",
                    compatibility: Compatibility::Warning,
                    reason: ChangeReason::Reordered,
                },
            ]
        );
    }

    #[test]
    fn rejects_duplicate_field_names_and_accepts_empty_schemas() {
        let dup = [
            FieldSpec {
                name: "x",
                type_tag: "u8",
                required: false,
                has_default: false,
            },
            FieldSpec {
                name: "x",
                type_tag: "u16",
                required: false,
                has_default: false,
            },
        ];
        let err = compare_schemas(&dup, &[]).unwrap_err();
        assert_eq!(err.side, SchemaSide::Old);
        assert_eq!(err.first_index, 0);
        assert_eq!(err.duplicate_index, 1);
        assert_eq!(
            err.to_string(),
            "duplicate field 'x' in old schema at indices 0 and 1"
        );
        let empty = compare_schemas::<&str, &str>(&[], &[]).unwrap();
        assert_eq!(empty.overall, Compatibility::Compatible);
        assert_eq!(empty.differences, []);
    }
}
