//! Borrow an arbitrary number of distinct source elements mutably in caller-specified order without unsafe code.

/// Invalid dynamic selection of mutable elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutSelectionError {
    /// Selection count exceeds caller budget.
    Budget,
    /// Temporary selection storage cannot be allocated.
    Capacity,
    /// A source index lies outside the slice.
    Outside {
        /// Position within requested selection.
        selection: usize,
        /// Invalid source index.
        source: usize,
    },
    /// One source index is requested at multiple positions.
    Duplicate(usize),
}

/// Mutably borrowed distinct source elements in request order.
pub struct DisjointMutSelection<'a, T> {
    selected: Vec<(usize, &'a mut T)>,
}

impl<'a, T> DisjointMutSelection<'a, T> {
    /// Validate the selection and borrow every requested item.
    ///
    /// # Errors
    /// Reports exceeded budget, storage allocation failure, unknown positions and repeated indices.
    pub fn new(
        source: &'a mut [T],
        indexes: &[usize],
        max_indexes: usize,
    ) -> Result<Self, MutSelectionError> {
        if indexes.len() > max_indexes {
            return Err(MutSelectionError::Budget);
        }
        let mut ordered = Vec::new();
        ordered
            .try_reserve_exact(indexes.len())
            .map_err(|_| MutSelectionError::Capacity)?;
        for (selection, &index) in indexes.iter().enumerate() {
            if index >= source.len() {
                return Err(MutSelectionError::Outside {
                    selection,
                    source: index,
                });
            }
            ordered.push((index, selection));
        }
        ordered.sort_unstable();
        if let Some(pair) = ordered.windows(2).find(|pair| pair[0].0 == pair[1].0) {
            return Err(MutSelectionError::Duplicate(pair[0].0));
        }
        let mut selected = Vec::new();
        selected
            .try_reserve_exact(indexes.len())
            .map_err(|_| MutSelectionError::Capacity)?;
        let mut remaining = source;
        let mut start = 0_usize;
        for (index, selection) in ordered {
            let skip = index.checked_sub(start).ok_or(MutSelectionError::Outside {
                selection,
                source: index,
            })?;
            let (_, tail) =
                remaining
                    .split_at_mut_checked(skip)
                    .ok_or(MutSelectionError::Outside {
                        selection,
                        source: index,
                    })?;
            let (value, rest) = tail.split_first_mut().ok_or(MutSelectionError::Outside {
                selection,
                source: index,
            })?;
            selected.push((selection, value));
            remaining = rest;
            start = index.checked_add(1).ok_or(MutSelectionError::Outside {
                selection,
                source: index,
            })?;
        }
        selected.sort_unstable_by_key(|(selection, _)| *selection);
        Ok(Self { selected })
    }

    /// Mutably iterate selected items in original request order.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.selected.iter_mut().map(|(_, value)| &mut **value)
    }

    /// Consume the selection and yield the original mutable references.
    pub fn into_values(self) -> impl Iterator<Item = &'a mut T> {
        self.selected.into_iter().map(|(_, value)| value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_distinct_mutable_items_in_caller_order() {
        let mut values = [String::from("a"), String::from("b"), String::from("c")];
        {
            let selection = DisjointMutSelection::new(&mut values, &[2, 0], 2).expect("distinct");
            let mut refs = selection.into_values();
            let first = refs.next().expect("first");
            let second = refs.next().expect("second");
            first.push('1');
            second.push('2');
            assert_eq!(refs.next(), None);
        }
        assert_eq!(
            values,
            [String::from("a2"), String::from("b"), String::from("c1")]
        );
    }

    #[test]
    fn rejects_malformed_selection_before_exposing_references() {
        let mut values = [1, 2, 3];
        assert_eq!(
            DisjointMutSelection::new(&mut values, &[1, 1], 2).err(),
            Some(MutSelectionError::Duplicate(1))
        );
        assert_eq!(
            DisjointMutSelection::new(&mut values, &[0, 3], 2).err(),
            Some(MutSelectionError::Outside {
                selection: 1,
                source: 3
            })
        );
        assert_eq!(
            DisjointMutSelection::new(&mut values, &[0, 1], 1).err(),
            Some(MutSelectionError::Budget)
        );
        assert_eq!(values, [1, 2, 3]);
    }

    #[test]
    fn handles_empty_selection_and_mutation_through_iteration() {
        let mut values = [1, 2, 3];
        {
            let mut selection = DisjointMutSelection::new(&mut values, &[], 0).expect("empty");
            assert_eq!(selection.iter_mut().next(), None);
        }
        {
            let mut selection = DisjointMutSelection::new(&mut values, &[2, 1], 2).expect("valid");
            for value in selection.iter_mut() {
                *value += 10;
            }
        }
        assert_eq!(values, [1, 12, 13]);
    }
}
