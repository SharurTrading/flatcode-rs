//! Difference between two sorted configuration entry lists.

use std::cmp::Ordering;

/// Borrowed added, removed, and changed entries between two configurations.
///
/// `changed` rows are `(key, old value, new value)`; the key is borrowed
/// from the old list, whose key equals the new list's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigDiff<'a, K, V> {
    /// Entries present only in the new list, in key order.
    pub added: Vec<(&'a K, &'a V)>,
    /// Entries present only in the old list, in key order.
    pub removed: Vec<(&'a K, &'a V)>,
    /// Entries in both lists whose values differ, in key order.
    pub changed: Vec<(&'a K, &'a V, &'a V)>,
}

impl<K, V> ConfigDiff<'_, K, V> {
    /// Returns whether the two configurations were identical.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }
}

/// Diffs two entry lists sorted ascending by unique key.
///
/// Both inputs must already be sorted ascending by key with no duplicate
/// keys; that precondition is documented, not checked, and unsorted input
/// yields an unspecified diff. A two-pointer merge walks both lists once.
///
/// ```
/// use app_components::config_diff::diff_config;
/// let old = [("host", "a"), ("port", "80")];
/// let new = [("host", "a"), ("port", "443"), ("tls", "on")];
/// let diff = diff_config(&old, &new);
/// assert_eq!(diff.added, [(&"tls", &"on")]);
/// assert_eq!(diff.changed, [(&"port", &"80", &"443")]);
/// assert!(diff.removed.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn diff_config<'a, K: Ord, V: PartialEq>(
    old: &'a [(K, V)],
    new: &'a [(K, V)],
) -> ConfigDiff<'a, K, V> {
    let mut diff = ConfigDiff {
        added: Vec::new(),
        removed: Vec::new(),
        changed: Vec::new(),
    };
    let mut old_index = 0_usize;
    let mut new_index = 0_usize;
    while old_index < old.len() && new_index < new.len() {
        let (Some((old_key, old_value)), Some((new_key, new_value))) =
            (old.get(old_index), new.get(new_index))
        else {
            break;
        };
        match old_key.cmp(new_key) {
            Ordering::Less => {
                diff.removed.push((old_key, old_value));
                old_index = old_index.saturating_add(1);
            }
            Ordering::Greater => {
                diff.added.push((new_key, new_value));
                new_index = new_index.saturating_add(1);
            }
            Ordering::Equal => {
                if old_value != new_value {
                    diff.changed.push((old_key, old_value, new_value));
                }
                old_index = old_index.saturating_add(1);
                new_index = new_index.saturating_add(1);
            }
        }
    }
    while let Some((key, value)) = old.get(old_index) {
        diff.removed.push((key, value));
        old_index = old_index.saturating_add(1);
    }
    while let Some((key, value)) = new.get(new_index) {
        diff.added.push((key, value));
        new_index = new_index.saturating_add(1);
    }
    diff
}

/// Returns whether two sorted configurations differ, stopping at the
/// first added, removed, or changed entry without building a diff.
///
/// The same sorted-unique-keys precondition as [`diff_config`] applies.
#[must_use]
pub fn has_changes<K: Ord, V: PartialEq>(old: &[(K, V)], new: &[(K, V)]) -> bool {
    if old.len() != new.len() {
        return true;
    }
    old.iter()
        .zip(new.iter())
        .any(|((old_key, old_value), (new_key, new_value))| {
            old_key != new_key || old_value != new_value
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_configurations_produce_an_empty_diff() {
        let entries = [("a", 1), ("b", 2)];
        let diff = diff_config(&entries, &entries);
        assert!(diff.is_empty());
        assert_eq!(diff.added, Vec::new());
        assert_eq!(diff.removed, Vec::new());
        assert_eq!(diff.changed, Vec::new());
        assert!(!has_changes(&entries, &entries));
        assert!(diff_config::<&str, i32>(&[], &[]).is_empty());
    }

    #[test]
    fn added_removed_and_changed_entries_are_separated() {
        let old = [("a", 1), ("b", 2), ("c", 3)];
        let new = [("b", 20), ("c", 3), ("d", 4)];
        let diff = diff_config(&old, &new);
        assert_eq!(diff.removed, [(&"a", &1)]);
        assert_eq!(diff.changed, [(&"b", &2, &20)]);
        assert_eq!(diff.added, [(&"d", &4)]);
        assert!(!diff.is_empty());
        assert!(has_changes(&old, &new));
    }

    #[test]
    fn empty_old_reports_everything_added_and_vice_versa() {
        let entries = [("a", 1), ("b", 2)];
        let added = diff_config(&[], &entries);
        assert_eq!(added.added, [(&"a", &1), (&"b", &2)]);
        assert!(added.removed.is_empty() && added.changed.is_empty());
        let removed = diff_config(&entries, &[]);
        assert_eq!(removed.removed, [(&"a", &1), (&"b", &2)]);
        assert!(removed.added.is_empty() && removed.changed.is_empty());
        assert!(has_changes(&[], &entries));
        assert!(has_changes(&entries, &[]));
    }

    #[test]
    fn interleaved_keys_stay_in_key_order() {
        let old = [(1, "x"), (3, "x"), (5, "x")];
        let new = [(2, "x"), (3, "y"), (4, "x")];
        let diff = diff_config(&old, &new);
        assert_eq!(diff.removed, [(&1, &"x"), (&5, &"x")]);
        assert_eq!(diff.added, [(&2, &"x"), (&4, &"x")]);
        assert_eq!(diff.changed, [(&3, &"x", &"y")]);
    }

    #[test]
    fn has_changes_detects_value_only_and_key_only_differences() {
        let old = [("a", 1), ("b", 2)];
        assert!(has_changes(&old, &[("a", 1), ("b", 3)]));
        assert!(has_changes(&old, &[("a", 1), ("c", 2)]));
        assert!(has_changes(&old, &[("a", 1)]));
        assert!(!has_changes(&old, &[("a", 1), ("b", 2)]));
    }

    #[test]
    fn same_key_same_value_is_not_a_change() {
        let old = [("timeout", 30_u64)];
        let new = [("timeout", 30_u64)];
        assert!(diff_config(&old, &new).is_empty());
        assert!(!has_changes(&old, &new));
        assert!(has_changes(&old, &[("timeout", 31_u64)]));
    }
}
