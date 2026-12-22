//! Declarative cross-field validation rules over keyed integer records.
//!
//! ```rust
//! use app_components::cross_field_rules::validate_cross_field_rules;
//!
//! let record = std::collections::BTreeMap::from([("start", Some(20_i64)), ("end", Some(10))]);
//! let rules = [
//!     app_components::cross_field_rules::CrossFieldRule::LessOrEqual {
//!         left: "start",
//!         right: "end",
//!     },
//! ];
//! assert_eq!(
//!     validate_cross_field_rules(&record, &rules),
//!     vec![app_components::cross_field_rules::CrossFieldViolation {
//!         rule_index: 0,
//!         kind: app_components::cross_field_rules::ViolationKind::OrderViolated,
//!         left: &"start",
//!         right: &"end",
//!     }]
//! );
//! ```

use std::collections::BTreeMap;

/// Declarative constraint relating two fields in a keyed record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossFieldRule<K> {
    /// When both fields are present, `left <= right`.
    LessOrEqual {
        /// Left field name.
        left: K,
        /// Right field name.
        right: K,
    },
    /// When both fields are present, `left < right`.
    StrictlyLess {
        /// Left field name.
        left: K,
        /// Right field name.
        right: K,
    },
    /// Either both fields are present or both are absent.
    RequiredTogether {
        /// First field name.
        left: K,
        /// Second field name.
        right: K,
    },
    /// At most one of the two fields may be present.
    MutuallyExclusive {
        /// First field name.
        left: K,
        /// Second field name.
        right: K,
    },
}

/// Specific cross-field invariant broken by a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViolationKind {
    /// Present field values broke `LessOrEqual` or `StrictlyLess`.
    OrderViolated,
    /// Exactly one of a `RequiredTogether` pair was present.
    MissingPartner,
    /// Both fields of a `MutuallyExclusive` pair were present.
    BothPresent,
}

/// Single collected rule violation with its offending field pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrossFieldViolation<'a, K> {
    /// Zero-based position of the violated rule in `rules`.
    pub rule_index: usize,
    /// Kind of constraint violated.
    pub kind: ViolationKind,
    /// Left field of the violating rule.
    pub left: &'a K,
    /// Right field of the violating rule.
    pub right: &'a K,
}

fn check_rule<K>(
    rule_index: usize,
    rule: &CrossFieldRule<K>,
    left_val: Option<i64>,
    right_val: Option<i64>,
) -> Option<CrossFieldViolation<'_, K>> {
    match rule {
        CrossFieldRule::LessOrEqual { left, right } => match (left_val, right_val) {
            (Some(lv), Some(rv)) if lv > rv => Some(CrossFieldViolation {
                rule_index,
                kind: ViolationKind::OrderViolated,
                left,
                right,
            }),
            _ => None,
        },
        CrossFieldRule::StrictlyLess { left, right } => match (left_val, right_val) {
            (Some(lv), Some(rv)) if lv >= rv => Some(CrossFieldViolation {
                rule_index,
                kind: ViolationKind::OrderViolated,
                left,
                right,
            }),
            _ => None,
        },
        CrossFieldRule::RequiredTogether { left, right } => match (left_val, right_val) {
            (Some(_), None) | (None, Some(_)) => Some(CrossFieldViolation {
                rule_index,
                kind: ViolationKind::MissingPartner,
                left,
                right,
            }),
            (Some(_), Some(_)) | (None, None) => None,
        },
        CrossFieldRule::MutuallyExclusive { left, right } => match (left_val, right_val) {
            (Some(_), Some(_)) => Some(CrossFieldViolation {
                rule_index,
                kind: ViolationKind::BothPresent,
                left,
                right,
            }),
            _ => None,
        },
    }
}

fn rule_fields<K>(rule: &CrossFieldRule<K>) -> (&K, &K) {
    match rule {
        CrossFieldRule::LessOrEqual { left, right }
        | CrossFieldRule::StrictlyLess { left, right }
        | CrossFieldRule::RequiredTogether { left, right }
        | CrossFieldRule::MutuallyExclusive { left, right } => (left, right),
    }
}

/// Validates all `rules` against a record whose values are `Option<i64>`.
///
/// Missing keys and keys mapped to `None` are both treated as absent. Every
/// rule is evaluated without short-circuiting.
#[must_use]
pub fn validate_cross_field_rules<'a, K: Ord>(
    record: &BTreeMap<K, Option<i64>>,
    rules: &'a [CrossFieldRule<K>],
) -> Vec<CrossFieldViolation<'a, K>> {
    rules
        .iter()
        .enumerate()
        .filter_map(|(idx, rule)| {
            let (left, right) = rule_fields(rule);
            let lv = record.get(left).copied().flatten();
            let rv = record.get(right).copied().flatten();
            check_rule(idx, rule, lv, rv)
        })
        .collect()
}

/// Validates all `rules` against a dense record whose values are `i64`.
///
/// Missing keys are treated as absent. Every rule is evaluated without
/// short-circuiting.
#[must_use]
pub fn validate_dense_cross_field_rules<'a, K: Ord>(
    record: &BTreeMap<K, i64>,
    rules: &'a [CrossFieldRule<K>],
) -> Vec<CrossFieldViolation<'a, K>> {
    rules
        .iter()
        .enumerate()
        .filter_map(|(idx, rule)| {
            let (left, right) = rule_fields(rule);
            let lv = record.get(left).copied();
            let rv = record.get(right).copied();
            check_rule(idx, rule, lv, rv)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_all_rule_violations_across_optional_and_missing_keys() {
        let record = BTreeMap::from([
            ("a", Some(10_i64)),
            ("b", Some(10)),
            ("c", Some(5)),
            ("d", None),
            ("e", Some(1)),
            ("f", Some(2)),
        ]);
        let rules = [
            CrossFieldRule::LessOrEqual {
                left: "a",
                right: "b",
            },
            CrossFieldRule::StrictlyLess {
                left: "a",
                right: "b",
            },
            CrossFieldRule::LessOrEqual {
                left: "a",
                right: "c",
            },
            CrossFieldRule::RequiredTogether {
                left: "c",
                right: "d",
            },
            CrossFieldRule::RequiredTogether {
                left: "d",
                right: "absent",
            },
            CrossFieldRule::MutuallyExclusive {
                left: "e",
                right: "f",
            },
            CrossFieldRule::MutuallyExclusive {
                left: "e",
                right: "absent",
            },
        ];
        assert_eq!(
            validate_cross_field_rules(&record, &rules),
            vec![
                CrossFieldViolation {
                    rule_index: 1,
                    kind: ViolationKind::OrderViolated,
                    left: &"a",
                    right: &"b",
                },
                CrossFieldViolation {
                    rule_index: 2,
                    kind: ViolationKind::OrderViolated,
                    left: &"a",
                    right: &"c",
                },
                CrossFieldViolation {
                    rule_index: 3,
                    kind: ViolationKind::MissingPartner,
                    left: &"c",
                    right: &"d",
                },
                CrossFieldViolation {
                    rule_index: 5,
                    kind: ViolationKind::BothPresent,
                    left: &"e",
                    right: &"f",
                },
            ]
        );
    }

    #[test]
    fn validates_dense_records_and_handles_empty_records_or_rules() {
        let dense = BTreeMap::from([("min", i64::MIN), ("max", i64::MAX)]);
        let rules = [
            CrossFieldRule::StrictlyLess {
                left: "min",
                right: "max",
            },
            CrossFieldRule::RequiredTogether {
                left: "min",
                right: "max",
            },
            CrossFieldRule::MutuallyExclusive {
                left: "min",
                right: "max",
            },
        ];
        assert_eq!(
            validate_dense_cross_field_rules(&dense, &rules),
            vec![CrossFieldViolation {
                rule_index: 2,
                kind: ViolationKind::BothPresent,
                left: &"min",
                right: &"max",
            }]
        );
        let empty: BTreeMap<&str, Option<i64>> = BTreeMap::new();
        assert_eq!(validate_cross_field_rules(&empty, &[]), []);
        assert_eq!(
            validate_cross_field_rules(&empty, &[rules[0], rules[1], rules[2]]),
            []
        );
    }
}
