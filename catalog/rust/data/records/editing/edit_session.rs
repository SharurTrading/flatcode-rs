//! Draft editing and stable selection over an ordered collection owned by the caller.

/// A record with a stable identity.
///
/// Cloning must produce an independent snapshot of editable data. For example,
/// sharing a mutable quantity between clones would let a draft bypass validation.
/// Equality must compare every field that applying a draft can overwrite. Each
/// record must equal itself, which excludes ordinary floating-point NaN values.
/// Supply pure validators that leave records and external state unchanged.
pub trait EditableRecord: Clone + PartialEq {
    /// Returns the record's identity, which must be unique within a collection.
    fn id(&self) -> u64;
}

struct Selection<T> {
    original: T,
    draft: T,
}

/// Maintains a selected record and a draft independently of the caller's collection.
///
/// Changes to the draft are committed only by a successful validated apply.
pub struct EditSession<T> {
    selection: Option<Selection<T>>,
}

impl<T> Default for EditSession<T> {
    fn default() -> Self {
        Self { selection: None }
    }
}

impl<T: EditableRecord> EditSession<T> {
    /// Follows the selected identity and refreshes the snapshots when clean.
    ///
    /// A dirty draft survives external changes or deletion until applied or discarded.
    pub fn sync(&mut self, records: &[T]) {
        if !self.dirty() {
            self.discard(records);
        }
    }

    /// Returns the identity of the selected original record.
    #[must_use]
    pub fn selected(&self) -> Option<u64> {
        self.selection
            .as_ref()
            .map(|selection| selection.original.id())
    }

    /// Borrows the current draft, if a record is selected.
    #[must_use]
    pub fn draft(&self) -> Option<&T> {
        self.selection.as_ref().map(|selection| &selection.draft)
    }

    /// Borrows the draft for editing without changing the collection.
    pub fn draft_mut(&mut self) -> Option<&mut T> {
        self.selection
            .as_mut()
            .map(|selection| &mut selection.draft)
    }

    /// Returns whether the draft has changed since the selected snapshot was taken.
    #[must_use]
    pub fn dirty(&self) -> bool {
        self.selection.as_ref().is_some_and(|selection| {
            selection.draft.id() != selection.original.id() || selection.draft != selection.original
        })
    }

    /// Returns whether the selected snapshot has changed or disappeared in the collection.
    #[must_use]
    pub fn conflict(&self, records: &[T]) -> bool {
        self.selection.as_ref().is_some_and(|selection| {
            records
                .iter()
                .find(|record| record.id() == selection.original.id())
                != Some(&selection.original)
        })
    }

    /// Selects an existing record by identity.
    ///
    /// Returns false if the identity is absent or a dirty draft prevents switching.
    pub fn select(&mut self, records: &[T], id: u64) -> bool {
        let Some(record) = records.iter().find(|record| record.id() == id) else {
            return false;
        };
        if self.dirty() {
            return self.selected() == Some(id);
        }
        self.load(Some(record));
        true
    }

    /// Replaces the draft and original with the current selected record.
    ///
    /// If that record is missing, selects the first record or clears the selection.
    pub fn discard(&mut self, records: &[T]) {
        let selected = self.selected();
        let record = records.iter().find(|record| Some(record.id()) == selected);
        self.load(record.or_else(|| records.first()));
    }

    /// Commits a changed draft after a pure validator accepts it.
    /// Returns false when there are no changes to apply.
    ///
    /// # Errors
    ///
    /// Returns an error if the draft changes identity, the original is stale or missing,
    /// or validation rejects the draft. The collection and session stay unchanged on error.
    pub fn apply(
        &mut self,
        records: &mut [T],
        validate: impl FnOnce(&T) -> Result<(), String>,
    ) -> Result<bool, String> {
        let Some(selection) = self.selection.as_mut() else {
            return Ok(false);
        };
        let id = selection.original.id();
        if selection.draft.id() != id {
            return Err("The draft changes the record identity".to_owned());
        }
        let Some(record) = records.iter_mut().find(|record| record.id() == id) else {
            return Err("The selected record no longer exists".to_owned());
        };
        if *record != selection.original {
            return Err("The selected record has changed".to_owned());
        }
        if selection.draft == selection.original {
            return Ok(false);
        }
        validate(&selection.draft)?;
        record.clone_from(&selection.draft);
        selection.original.clone_from(&selection.draft);
        Ok(true)
    }

    /// Appends a caller-validated record and selects it.
    ///
    /// # Errors
    ///
    /// Returns the supplied record intact if its identity already exists or a dirty draft
    /// prevents insertion.
    pub fn insert(&mut self, records: &mut Vec<T>, record: T) -> Result<(), T> {
        if self.dirty() || records.iter().any(|existing| existing.id() == record.id()) {
            return Err(record);
        }
        self.load(Some(&record));
        records.push(record);
        Ok(())
    }

    /// Removes a clean, unchanged selection and selects its successor or predecessor.
    ///
    /// Returns the removed record, or None if removal is unavailable.
    pub fn remove(&mut self, records: &mut Vec<T>) -> Option<T> {
        let index = self.clean_index(records)?;
        let removed = records.remove(index);
        self.load(records.get(index).or_else(|| records.last()));
        Some(removed)
    }

    /// Moves a clean, unchanged selection by an offset, preserving other records' order.
    ///
    /// Returns false if the selection is unavailable, the offset is zero, or the destination
    /// is out of range.
    pub fn move_by(&mut self, records: &mut [T], offset: isize) -> bool {
        if offset == 0 {
            return false;
        }
        let Some(index) = self.clean_index(records) else {
            return false;
        };
        let Some(target) = index
            .checked_add_signed(offset)
            .filter(|&target| target < records.len())
        else {
            return false;
        };
        if index < target {
            records[index..=target].rotate_left(1);
        } else {
            records[target..=index].rotate_right(1);
        }
        true
    }

    fn clean_index(&self, records: &[T]) -> Option<usize> {
        let selection = self.selection.as_ref()?;
        if self.dirty() {
            return None;
        }
        records.iter().position(|record| {
            record.id() == selection.original.id() && *record == selection.original
        })
    }

    fn load(&mut self, record: Option<&T>) {
        let Some(record) = record else {
            self.selection = None;
            return;
        };
        if self.selected() == Some(record.id()) && !self.dirty() && self.draft() == Some(record) {
            return;
        }
        self.selection = Some(Selection {
            original: record.clone(),
            draft: record.clone(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Record {
        id: u64,
        value: i32,
    }

    impl EditableRecord for Record {
        fn id(&self) -> u64 {
            self.id
        }
    }

    const fn record(id: u64, value: i32) -> Record {
        Record { id, value }
    }

    fn session_with_selection(records: &[Record]) -> EditSession<Record> {
        let mut session = EditSession::default();
        session.sync(records);
        session
    }

    #[test]
    fn clean_sync_follows_identity_and_refreshes_after_external_changes() {
        let mut records = vec![record(1, 10), record(2, 20)];
        let mut session = session_with_selection(&[]);
        assert_eq!(session.selected(), None);
        session.sync(&records);
        assert_eq!(session.selected(), Some(1));

        records.swap(0, 1);
        records[1].value = 11;
        session.sync(&records);
        assert_eq!(session.selected(), Some(1));
        assert_eq!(session.draft(), Some(&record(1, 11)));
        assert!(!session.dirty());

        records.pop();
        session.sync(&records);
        assert_eq!(session.selected(), Some(2));
        records.clear();
        session.sync(&records);
        assert_eq!(session.selected(), None);
        assert_eq!(session.draft(), None);
    }

    #[test]
    fn dirty_sync_preserves_draft_through_external_change_and_deletion() -> Result<(), String> {
        let mut records = vec![record(1, 10), record(2, 20)];
        let mut session = session_with_selection(&records);
        session.draft_mut().ok_or("missing draft")?.value = 99;
        records[0].value = 11;
        session.sync(&records);
        assert!(session.conflict(&records));
        assert!(session.dirty());
        assert_eq!(session.draft(), Some(&record(1, 99)));
        assert!(!session.select(&records, 2));
        assert!(session.select(&records, 1));
        assert!(session.apply(&mut records, |_| Ok(())).is_err());
        assert_eq!(records, [record(1, 11), record(2, 20)]);

        records.remove(0);
        session.sync(&records);
        assert!(session.conflict(&records));
        assert_eq!(session.selected(), Some(1));
        assert_eq!(session.draft(), Some(&record(1, 99)));
        assert!(!session.select(&records, 1));
        assert!(session.apply(&mut records, |_| Ok(())).is_err());
        assert_eq!(records, [record(2, 20)]);

        session.discard(&records);
        assert_eq!(session.selected(), Some(2));
        assert_eq!(session.draft(), Some(&record(2, 20)));
        assert!(!session.dirty());
        assert!(!session.conflict(&records));
        Ok(())
    }

    #[test]
    fn rejected_quantity_edits_stay_in_the_independent_draft() {
        use std::cell::Cell;

        #[derive(Clone, PartialEq)]
        struct Part {
            id: u64,
            quantity: Cell<u32>,
        }

        impl EditableRecord for Part {
            fn id(&self) -> u64 {
                self.id
            }
        }

        let mut parts = [Part {
            id: 1,
            quantity: Cell::new(12),
        }];
        let mut session = EditSession::default();
        session.sync(&parts);
        session.draft_mut().unwrap().quantity.set(0);
        assert_eq!(parts[0].quantity.get(), 12);
        assert!(session.dirty());

        let result = session.apply(&mut parts, |part| {
            if part.quantity.get() == 0 {
                return Err("Quantity must be positive".to_owned());
            }
            Ok(())
        });
        assert_eq!(result.unwrap_err(), "Quantity must be positive");
        assert_eq!(parts[0].quantity.get(), 12);
        assert_eq!(session.draft().unwrap().quantity.get(), 0);
        session.discard(&parts);
        assert_eq!(session.draft().unwrap().quantity.get(), 12);
    }

    #[test]
    fn apply_validates_without_committing_an_invalid_draft() -> Result<(), String> {
        let mut records = [record(1, 10), record(2, 20)];
        let mut session = session_with_selection(&records);
        assert_eq!(
            session.apply(&mut records, |_| Err("unexpected validation".to_owned())),
            Ok(false)
        );

        session.draft_mut().ok_or("missing draft")?.id = 2;
        assert!(session.apply(&mut records, |_| Ok(())).is_err());
        assert_eq!(records, [record(1, 10), record(2, 20)]);
        assert_eq!(session.selected(), Some(1));
        assert_eq!(session.draft(), Some(&record(2, 10)));

        session.draft_mut().ok_or("missing draft")?.id = 1;
        session.draft_mut().ok_or("missing draft")?.value = -1;
        let error = "value must be nonnegative".to_owned();
        assert_eq!(
            session.apply(&mut records, |_| Err(error.clone())),
            Err(error)
        );
        assert_eq!(records, [record(1, 10), record(2, 20)]);
        assert!(session.dirty());

        session.draft_mut().ok_or("missing draft")?.value = 33;
        records.swap(0, 1);
        assert_eq!(
            session.apply(&mut records, |draft| {
                assert_eq!(draft, &record(1, 33));
                Ok(())
            }),
            Ok(true)
        );
        assert_eq!(records, [record(2, 20), record(1, 33)]);
        assert_eq!(session.selected(), Some(1));
        assert!(!session.dirty());
        assert!(!session.conflict(&records));
        Ok(())
    }

    #[test]
    fn insert_remove_and_move_preserve_order_and_reject_unavailable_changes() -> Result<(), String>
    {
        let mut records = vec![record(1, 10), record(2, 20), record(3, 30)];
        let mut session = session_with_selection(&records);
        assert_eq!(
            session.insert(&mut records, record(2, 99)),
            Err(record(2, 99))
        );
        assert!(!session.select(&records, 99));
        assert!(!session.move_by(&mut records, 0));
        assert!(!session.move_by(&mut records, isize::MIN));
        assert!(!session.move_by(&mut records, isize::MAX));

        session.draft_mut().ok_or("missing draft")?.value = 11;
        assert_eq!(
            session.insert(&mut records, record(4, 40)),
            Err(record(4, 40))
        );
        assert_eq!(session.remove(&mut records), None);
        assert!(!session.move_by(&mut records, 1));
        assert_eq!(records, [record(1, 10), record(2, 20), record(3, 30)]);
        session.discard(&records);

        assert!(session.move_by(&mut records, 2));
        assert_eq!(records, [record(2, 20), record(3, 30), record(1, 10)]);
        assert_eq!(session.selected(), Some(1));
        assert!(session.move_by(&mut records, -1));
        assert_eq!(records, [record(2, 20), record(1, 10), record(3, 30)]);

        assert_eq!(session.remove(&mut records), Some(record(1, 10)));
        assert_eq!(session.selected(), Some(3));
        assert_eq!(session.remove(&mut records), Some(record(3, 30)));
        assert_eq!(session.selected(), Some(2));

        assert_eq!(session.insert(&mut records, record(4, 40)), Ok(()));
        assert_eq!(records, [record(2, 20), record(4, 40)]);
        assert_eq!(session.selected(), Some(4));
        assert_eq!(session.remove(&mut records), Some(record(4, 40)));
        assert_eq!(session.remove(&mut records), Some(record(2, 20)));
        assert_eq!(session.draft(), None);
        assert_eq!(session.selected(), None);
        Ok(())
    }

    #[test]
    fn clean_stale_selection_cannot_remove_or_move_changed_record() {
        let mut records = vec![record(1, 10), record(2, 20)];
        let mut session = session_with_selection(&records);
        records[0].value = 11;
        assert!(session.conflict(&records));
        assert!(session.apply(&mut records, |_| Ok(())).is_err());
        assert_eq!(session.remove(&mut records), None);
        assert!(!session.move_by(&mut records, 1));
        assert_eq!(records, [record(1, 11), record(2, 20)]);
        session.sync(&records);
        assert_eq!(session.remove(&mut records), Some(record(1, 11)));
    }

    #[test]
    fn clean_sync_does_not_clone_unchanged_records() {
        use std::{cell::Cell, rc::Rc};

        struct CountedRecord {
            clones: Rc<Cell<usize>>,
        }

        impl Clone for CountedRecord {
            fn clone(&self) -> Self {
                self.clones.set(self.clones.get().saturating_add(1));
                Self {
                    clones: Rc::clone(&self.clones),
                }
            }
        }

        impl PartialEq for CountedRecord {
            fn eq(&self, _other: &Self) -> bool {
                true
            }
        }

        impl EditableRecord for CountedRecord {
            fn id(&self) -> u64 {
                1
            }
        }

        let clones = Rc::new(Cell::new(0));
        let records = [CountedRecord {
            clones: Rc::clone(&clones),
        }];
        let mut session = EditSession::default();
        session.sync(&records);
        let initial_count = clones.get();
        assert_eq!(initial_count, 2);
        for _ in 0..10 {
            session.sync(&records);
            assert!(!session.dirty());
        }
        assert_eq!(clones.get(), initial_count);
    }

    #[derive(Clone, Copy)]
    enum Action {
        Edit,
        Apply,
        Discard,
        Select,
        Insert,
        Remove,
        Move,
        ExternalChange,
        ExternalDelete,
    }

    fn exercise(
        action: Action,
        session: &mut EditSession<Record>,
        records: &mut Vec<Record>,
    ) -> Result<(), String> {
        match action {
            Action::Edit => {
                if let Some(draft) = session.draft_mut() {
                    draft.value = 99;
                }
            }
            Action::Apply => {
                let before = records.clone();
                if session.apply(records, |_| Ok(())).is_err() {
                    assert_eq!(*records, before);
                }
            }
            Action::Discard => session.discard(records),
            Action::Select => {
                let selected = session.selected();
                if !session.select(records, 2) {
                    assert_eq!(session.selected(), selected);
                }
            }
            Action::Insert => {
                let before = records.clone();
                if session.insert(records, record(3, 30)).is_err() {
                    assert_eq!(*records, before);
                }
            }
            Action::Remove => {
                let before = records.clone();
                if session.remove(records).is_none() {
                    assert_eq!(*records, before);
                }
            }
            Action::Move => {
                let before = records.clone();
                if !session.move_by(records, 1) {
                    assert_eq!(*records, before);
                }
            }
            Action::ExternalChange => {
                if let Some(first) = records.first_mut() {
                    first.value = 42;
                }
            }
            Action::ExternalDelete => {
                records.pop();
            }
        }

        let ids: std::collections::HashSet<_> = records.iter().map(EditableRecord::id).collect();
        assert_eq!(ids.len(), records.len());
        if session.dirty() {
            let draft = session
                .draft()
                .cloned()
                .ok_or("dirty session has no draft")?;
            let selected = session.selected();
            session.sync(records);
            assert_eq!(session.selected(), selected);
            assert_eq!(session.draft(), Some(&draft));
            assert!(session.dirty());
        } else {
            session.sync(records);
            if let Some(selected) = session.selected() {
                assert_eq!(
                    session.draft(),
                    records.iter().find(|record| record.id == selected)
                );
            } else {
                assert_eq!(records.as_slice(), []);
                assert_eq!(session.draft(), None);
            }
            assert!(!session.conflict(records));
        }
        Ok(())
    }

    #[test]
    fn sequences_preserve_identity_and_synchronization_invariants() -> Result<(), String> {
        let actions = [
            Action::Edit,
            Action::Apply,
            Action::Discard,
            Action::Select,
            Action::Insert,
            Action::Remove,
            Action::Move,
            Action::ExternalChange,
            Action::ExternalDelete,
        ];
        for first in actions {
            for second in actions {
                for third in actions {
                    for fourth in actions {
                        let mut records = vec![record(1, 10), record(2, 20)];
                        let mut session = session_with_selection(&records);
                        for action in [first, second, third, fourth] {
                            exercise(action, &mut session, &mut records)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
