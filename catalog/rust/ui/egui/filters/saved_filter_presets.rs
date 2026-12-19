//! Named, stable identity filter snapshots.
use std::collections::BTreeMap;
/// One named saved configuration.
#[derive(Debug, PartialEq, Eq)]
pub struct SavedPreset<T> {
    /// Visible preset label.
    pub label: String,
    /// Caller-owned query or filter specification.
    pub filter: T,
}
/// Collection of user-named filter configurations, ordered by identity.
#[derive(Debug)]
pub struct SavedFilterPresets<T> {
    entries: BTreeMap<u64, SavedPreset<T>>,
    active: Option<u64>,
}
impl<T> Default for SavedFilterPresets<T> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
            active: None,
        }
    }
}
impl<T> SavedFilterPresets<T> {
    /// Stores a named snapshot, returning the previous one for the same ID.
    pub fn save(&mut self, id: u64, preset: SavedPreset<T>) -> Option<SavedPreset<T>> {
        self.entries.insert(id, preset)
    }
    /// Removes a preset, returning its snapshot.
    pub fn remove(&mut self, id: u64) -> Option<SavedPreset<T>> {
        if self.active == Some(id) {
            self.active = None;
        }
        self.entries.remove(&id)
    }
    /// Activates an existing preset and borrows its configuration for the host to apply.
    pub fn select(&mut self, id: u64) -> Option<&T> {
        let preset = self.entries.get(&id)?;
        self.active = Some(id);
        Some(&preset.filter)
    }

    /// Current preset identity, if any.
    #[must_use]
    pub const fn active(&self) -> Option<u64> {
        self.active
    }

    /// Whether the active preset matches the current filter.
    #[must_use]
    pub fn matches_active(&self, current: &T) -> bool
    where
        T: PartialEq,
    {
        self.active
            .and_then(|id| self.entries.get(&id))
            .is_some_and(|preset| &preset.filter == current)
    }

    /// Borrows a saved query configuration.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<&SavedPreset<T>> {
        self.entries.get(&id)
    }
    /// Iterates over saved identities and configurations.
    pub fn entries(&self) -> impl Iterator<Item = (u64, &SavedPreset<T>)> {
        self.entries.iter().map(|(id, preset)| (*id, preset))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_preset_detects_query_edits_and_removal_clears_identity() {
        let mut saved = SavedFilterPresets::default();
        saved.save(
            9,
            SavedPreset {
                label: "Drafts".into(),
                filter: "draft",
            },
        );
        assert_eq!(saved.select(9), Some(&"draft"));
        assert!(saved.matches_active(&"draft"));
        assert!(!saved.matches_active(&"pending"));
        assert_eq!(saved.select(3), None);
        assert_eq!(saved.active(), Some(9));
        saved.remove(9);
        assert_eq!(saved.active(), None);
        assert!(!saved.matches_active(&"draft"));
    }

    #[test]
    fn same_name_preserves_independent_ids_and_replacement_returns_prior_snapshot() {
        let mut saved = SavedFilterPresets::default();
        saved.save(
            1,
            SavedPreset {
                label: "Review".into(),
                filter: "draft",
            },
        );
        saved.save(
            2,
            SavedPreset {
                label: "Review".into(),
                filter: "complete",
            },
        );
        assert_eq!(
            saved
                .save(
                    1,
                    SavedPreset {
                        label: "Review".into(),
                        filter: "pending"
                    }
                )
                .unwrap()
                .filter,
            "draft"
        );
        assert_eq!(saved.get(2).unwrap().filter, "complete");
        assert_eq!(saved.remove(1).unwrap().filter, "pending");
        assert_eq!(saved.entries().map(|(id, _)| id).collect::<Vec<_>>(), [2]);
    }
}
