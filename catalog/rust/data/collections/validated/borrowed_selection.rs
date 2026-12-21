//! Create a validated borrowed subset view with caller-specified row order and distinct positions.

/// Invalid position map or inability to validate it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionError {
    /// Position count exceeds the validation budget.
    Budget,
    /// Temporary validation data could not be allocated.
    Capacity,
    /// A position references a missing source item.
    Outside {
        /// Position in the selection list.
        selection: usize,
        /// Invalid source index.
        source: usize,
    },
    /// A source position occurs more than once.
    Duplicate(usize),
}

/// Validated borrowed view of selected source positions.
pub struct BorrowedSelection<'a, T> {
    source: &'a [T],
    positions: &'a [usize],
}

impl<'a, T> BorrowedSelection<'a, T> {
    /// Validate every position before exposing the borrowed selection.
    ///
    /// # Errors
    /// Reports exceeded budgets, allocation failure, missing source positions or repeated selection.
    pub fn new(
        source: &'a [T],
        positions: &'a [usize],
        max_positions: usize,
    ) -> Result<Self, SelectionError> {
        if positions.len() > max_positions {
            return Err(SelectionError::Budget);
        }
        let mut ordered = Vec::new();
        ordered
            .try_reserve_exact(positions.len())
            .map_err(|_| SelectionError::Capacity)?;
        for (selection, &index) in positions.iter().enumerate() {
            if index >= source.len() {
                return Err(SelectionError::Outside {
                    selection,
                    source: index,
                });
            }
            ordered.push(index);
        }
        ordered.sort_unstable();
        if let Some(pair) = ordered.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(SelectionError::Duplicate(pair[0]));
        }
        Ok(Self { source, positions })
    }

    /// Borrow the source item at a selection-relative position.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&'a T> {
        self.positions
            .get(index)
            .and_then(|&position| self.source.get(position))
    }

    /// Iterate selected references in caller-specified order.
    pub fn iter(&self) -> impl Iterator<Item = &'a T> + '_ {
        self.positions
            .iter()
            .map(|&position| &self.source[position])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_selection_order_and_original_references() {
        let source = [String::from("a"), String::from("b"), String::from("c")];
        let positions = [2, 0];
        let view = BorrowedSelection::new(&source, &positions, 2).expect("valid");
        assert_eq!(
            view.iter().map(String::as_str).collect::<Vec<_>>(),
            ["c", "a"]
        );
        assert!(std::ptr::eq(
            view.get(0).expect("exists"),
            std::ptr::from_ref(&source[2])
        ));
        assert_eq!(view.get(2), None);
    }

    #[test]
    fn distinguishes_duplicate_unknown_and_budget_errors() {
        assert_eq!(
            BorrowedSelection::new(&[0, 1], &[0, 0], 2).err(),
            Some(SelectionError::Duplicate(0))
        );
        assert_eq!(
            BorrowedSelection::new(&[0, 1], &[0, 2], 2).err(),
            Some(SelectionError::Outside {
                selection: 1,
                source: 2
            })
        );
        assert_eq!(
            BorrowedSelection::new(&[0, 1], &[0, 1], 1).err(),
            Some(SelectionError::Budget)
        );
    }
}
