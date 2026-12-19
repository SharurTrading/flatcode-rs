//! Minimal insertion and deletion script for two ordered sequences.

use crate::lcs_matches::{MatchTableLimit, lcs_matches};

/// One operation over original indices, in left-to-right traversal order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceEdit {
    /// Preserve an element present in both sequences.
    Keep {
        /// Index in the before sequence.
        before: usize,
        /// Corresponding index in the after sequence.
        after: usize,
    },
    /// Consume an element from the before sequence without emitting it.
    Remove(usize),
    /// Emit an element from the after sequence without consuming the before sequence.
    Insert(usize),
}

/// Builds a minimum-length script of insertions and removals, with keeps explicit.
///
/// Indices refer to the original slices. Apply the script in order to
/// consume each before element and emit each after element exactly once.
/// In gaps between matches, removals precede insertions. A replacement
/// consists of one removal and one insertion. Uses the common-subsequence
/// table with the supplied cell budget and memory for the resulting script.
///
/// # Errors
/// Reports when the matching table exceeds its budget or representable size.
pub fn sequence_diff<T: Eq>(
    before: &[T],
    after: &[T],
    max_cells: usize,
) -> Result<Vec<SequenceEdit>, MatchTableLimit> {
    let matches = lcs_matches(before, after, max_cells)?;
    let mut edits = Vec::new();
    let mut left = 0;
    let mut right = 0;
    for (i, j) in matches {
        edits.extend((left..i).map(SequenceEdit::Remove));
        edits.extend((right..j).map(SequenceEdit::Insert));
        edits.push(SequenceEdit::Keep {
            before: i,
            after: j,
        });
        left = i.saturating_add(1);
        right = j.saturating_add(1);
    }
    edits.extend((left..before.len()).map(SequenceEdit::Remove));
    edits.extend((right..after.len()).map(SequenceEdit::Insert));
    Ok(edits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_original_indices_for_keeps_removals_and_insertions() {
        use SequenceEdit::{Insert, Keep, Remove};
        assert_eq!(
            sequence_diff(b"abc", b"axc!", 20),
            Ok(vec![
                Keep {
                    before: 0,
                    after: 0
                },
                Remove(1),
                Insert(1),
                Keep {
                    before: 2,
                    after: 2
                },
                Insert(3)
            ])
        );
    }

    #[test]
    fn empty_source_or_destination_yields_only_insertions_or_removals() {
        assert_eq!(
            sequence_diff(b"", b"ab", 3),
            Ok(vec![SequenceEdit::Insert(0), SequenceEdit::Insert(1)])
        );
        assert_eq!(
            sequence_diff(b"ab", b"", 3),
            Ok(vec![SequenceEdit::Remove(0), SequenceEdit::Remove(1)])
        );
        assert_eq!(sequence_diff(b"", b"", 1), Ok(vec![]));
    }

    #[test]
    fn preserves_matching_table_limit() {
        assert_eq!(sequence_diff(b"abc", b"abc", 15), Err(MatchTableLimit));
    }

    #[test]
    fn each_script_consumes_both_inputs_in_order_and_has_minimal_indel_count() {
        for before in [b"abc", b"aba", b"baa"] {
            for after in [b"bca", b"aaa", b"abc"] {
                let script = sequence_diff(before, after, 16).expect("small table");
                let mut consumed = 0;
                let mut produced = Vec::new();
                let mut changes = 0_usize;
                for operation in script {
                    match operation {
                        SequenceEdit::Keep {
                            before: i,
                            after: j,
                        } => {
                            assert_eq!(i, consumed);
                            assert_eq!(j, produced.len());
                            assert_eq!(before[i], after[j]);
                            consumed = consumed.saturating_add(1);
                            produced.push(before[i]);
                        }
                        SequenceEdit::Remove(i) => {
                            assert_eq!(i, consumed);
                            consumed = consumed.saturating_add(1);
                            changes = changes.saturating_add(1);
                        }
                        SequenceEdit::Insert(j) => {
                            assert_eq!(j, produced.len());
                            produced.push(after[j]);
                            changes = changes.saturating_add(1);
                        }
                    }
                }
                assert_eq!(consumed, before.len());
                assert_eq!(&produced, after);
                let matches = lcs_matches(before, after, 16).expect("small table");
                assert_eq!(
                    changes,
                    before
                        .len()
                        .saturating_add(after.len())
                        .saturating_sub(matches.len().saturating_mul(2))
                );
            }
        }
    }
}
