//! Merge sparse field-level patches with explicit touch and untouch semantics.
//!
//! Unlike full-snapshot merges where an unchanged field is silently overwritten
//! by a peer's edit, sparse patches treat key absence as untouched and explicit
//! key presence (`Some(value)` to set, `None` to clear) as an intentional edit.
//! When both sides explicitly touch the same field with different target values,
//! a conflict is reported even if one side reasserted the base value.
//!
//! ```rust
//! use app_components::field_level_patch_merge::merge_field_patches;
//! use app_components::field_level_patch_merge::{FieldConflict, apply_field_patch};
//! use std::collections::BTreeMap;
//!
//! let base = BTreeMap::from([("title", "draft"), ("owner", "alice")]);
//! let local = BTreeMap::from([("title", Some("final"))]);
//! let remote = BTreeMap::from([("owner", None)]);
//! let merged = merge_field_patches(&base, &local, &remote);
//! assert_eq!(merged.conflicts, BTreeMap::<&&str, FieldConflict<'_, &str>>::new());
//! assert_eq!(
//!     apply_field_patch(&base, &merged.merged_patch),
//!     BTreeMap::from([("title", "final")])
//! );
//! ```

use std::collections::{BTreeMap, BTreeSet};

/// Conflicting explicit edits to the same field from local and remote patches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldConflict<'a, V> {
    /// Base value before either patch, or `None` if the field was absent.
    pub base: Option<&'a V>,
    /// Explicit local target (`Some(v)` sets, `None` clears).
    pub local: Option<&'a V>,
    /// Explicit remote target (`Some(v)` sets, `None` clears).
    pub remote: Option<&'a V>,
}

/// Result of merging two sparse field patches against a common base snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldPatchMerge<'a, K, V> {
    /// Non-conflicting touched fields to apply; untouched keys are omitted.
    pub merged_patch: BTreeMap<&'a K, Option<&'a V>>,
    /// Fields explicitly touched by both patches with differing target values.
    pub conflicts: BTreeMap<&'a K, FieldConflict<'a, V>>,
}

impl<'a, K: Ord, V> FieldPatchMerge<'a, K, V> {
    /// Combines non-conflicting merged entries with caller-supplied conflict
    /// resolutions into a single complete patch.
    ///
    /// # Errors
    /// Returns the sorted set of conflict keys missing from `resolutions`.
    pub fn resolve_conflicts(
        &self,
        resolutions: &'a BTreeMap<K, Option<V>>,
    ) -> Result<BTreeMap<&'a K, Option<&'a V>>, BTreeSet<&'a K>> {
        let missing: BTreeSet<&'a K> = self
            .conflicts
            .keys()
            .copied()
            .filter(|key| !resolutions.contains_key(*key))
            .collect();
        if !missing.is_empty() {
            return Err(missing);
        }
        let mut combined = BTreeMap::new();
        for (&key, &val) in &self.merged_patch {
            combined.insert(key, val);
        }
        for &key in self.conflicts.keys() {
            if let Some(choice) = resolutions.get(key) {
                combined.insert(key, choice.as_ref());
            }
        }
        Ok(combined)
    }
}

/// Merges two sparse field patches (`local` and `remote`) referencing `base`.
///
/// Keys absent from both patches stay untouched and are omitted from
/// `merged_patch`. Keys touched by only one patch adopt that patch's target.
/// Keys touched by both patches resolve when targets match and produce a
/// [`FieldConflict`] otherwise.
#[must_use]
pub fn merge_field_patches<'a, K: Ord, V: Eq>(
    base: &'a BTreeMap<K, V>,
    local: &'a BTreeMap<K, Option<V>>,
    remote: &'a BTreeMap<K, Option<V>>,
) -> FieldPatchMerge<'a, K, V> {
    let touched: BTreeSet<&'a K> = local.keys().chain(remote.keys()).collect();
    let mut merged_patch = BTreeMap::new();
    let mut conflicts = BTreeMap::new();

    for key in touched {
        match (local.get(key), remote.get(key)) {
            (Some(l_target), None) => {
                merged_patch.insert(key, l_target.as_ref());
            }
            (None, Some(r_target)) => {
                merged_patch.insert(key, r_target.as_ref());
            }
            (Some(l_target), Some(r_target)) if l_target == r_target => {
                merged_patch.insert(key, l_target.as_ref());
            }
            (Some(l_target), Some(r_target)) => {
                conflicts.insert(
                    key,
                    FieldConflict {
                        base: base.get(key),
                        local: l_target.as_ref(),
                        remote: r_target.as_ref(),
                    },
                );
            }
            (None, None) => {}
        }
    }

    FieldPatchMerge {
        merged_patch,
        conflicts,
    }
}

/// Applies a sparse field patch onto a cloned copy of `base`.
///
/// Entries with `Some(v)` insert or overwrite the field; entries with `None`
/// remove it. Fields absent from `patch` remain unchanged.
#[must_use]
pub fn apply_field_patch<'a, K: Ord + Clone, V: Clone>(
    base: &BTreeMap<K, V>,
    patch: &BTreeMap<&'a K, Option<&'a V>>,
) -> BTreeMap<K, V> {
    let mut out = base.clone();
    for (&key, &target) in patch {
        if let Some(value) = target {
            out.insert(key.clone(), value.clone());
        } else {
            out.remove(key);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_untouched_fields_out_of_patch_and_merges_disjoint_touches() {
        let base = BTreeMap::from([("a", 1), ("b", 2), ("c", 3)]);
        let local = BTreeMap::from([("a", Some(10)), ("d", Some(4))]);
        let remote = BTreeMap::from([("b", None), ("e", None)]);
        let merged = merge_field_patches(&base, &local, &remote);
        assert_eq!(
            merged.merged_patch,
            BTreeMap::from([
                (&"a", Some(&10)),
                (&"b", None),
                (&"d", Some(&4)),
                (&"e", None),
            ])
        );
        assert_eq!(merged.conflicts, BTreeMap::new());
        assert_eq!(
            apply_field_patch(&base, &merged.merged_patch),
            BTreeMap::from([("a", 10), ("c", 3), ("d", 4)])
        );
    }

    #[test]
    fn flags_divergent_explicit_touches_even_when_one_matches_base() {
        let base = BTreeMap::from([("a", 1), ("b", 2)]);
        let local = BTreeMap::from([("a", Some(1)), ("b", Some(20))]);
        let remote = BTreeMap::from([("a", Some(9)), ("b", Some(20))]);
        let merged = merge_field_patches(&base, &local, &remote);
        assert_eq!(merged.merged_patch, BTreeMap::from([(&"b", Some(&20))]));
        assert_eq!(
            merged.conflicts,
            BTreeMap::from([(
                &"a",
                FieldConflict {
                    base: Some(&1),
                    local: Some(&1),
                    remote: Some(&9),
                }
            )])
        );
    }

    #[test]
    fn resolves_conflicts_only_when_every_conflict_key_is_supplied() {
        let base = BTreeMap::from([("a", 1), ("b", 2)]);
        let local = BTreeMap::from([("a", Some(10)), ("b", None)]);
        let remote = BTreeMap::from([("a", Some(20)), ("b", Some(30))]);
        let merged = merge_field_patches(&base, &local, &remote);
        let partial = BTreeMap::from([("a", Some(15))]);
        assert_eq!(
            merged.resolve_conflicts(&partial),
            Err(BTreeSet::from([&"b"]))
        );
        let full = BTreeMap::from([("a", Some(15)), ("b", None)]);
        let combined = merged.resolve_conflicts(&full).unwrap();
        assert_eq!(
            apply_field_patch(&base, &combined),
            BTreeMap::from([("a", 15)])
        );
    }

    #[test]
    fn handles_empty_base_and_empty_patches_and_matching_clears() {
        let base = BTreeMap::<&str, i32>::new();
        let empty = BTreeMap::<&str, Option<i32>>::new();
        let merged = merge_field_patches(&base, &empty, &empty);
        assert_eq!(merged.merged_patch, BTreeMap::new());
        assert_eq!(merged.conflicts, BTreeMap::new());
        let both_clear = BTreeMap::from([("x", None)]);
        let same = merge_field_patches(&base, &both_clear, &both_clear);
        assert_eq!(same.merged_patch, BTreeMap::from([(&"x", None)]));
        assert_eq!(same.conflicts, BTreeMap::new());
    }
}
