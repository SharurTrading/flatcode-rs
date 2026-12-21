//! Pair iterator items without silently truncating the longer input.

/// First unmatched value from an iterator pair.
#[derive(Debug, PartialEq, Eq)]
pub enum ZipMismatch<L, R> {
    /// Left iterator contains an unpaired item.
    ExtraLeft(L),
    /// Right iterator contains an unpaired item.
    ExtraRight(R),
}

/// Exact zipper retaining source iterators.
pub struct ZipExact<L, R> {
    left: L,
    right: R,
    done: bool,
}

impl<L: Iterator, R: Iterator> ZipExact<L, R> {
    /// Create an exact zipper from two iterators.
    #[must_use]
    pub const fn new(left: L, right: R) -> Self {
        Self {
            left,
            right,
            done: false,
        }
    }

    /// Recover both source iterators at their current positions.
    #[must_use]
    pub fn into_sources(self) -> (L, R) {
        (self.left, self.right)
    }
}

impl<L: Iterator, R: Iterator> Iterator for ZipExact<L, R> {
    type Item = Result<(L::Item, R::Item), ZipMismatch<L::Item, R::Item>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        match (self.left.next(), self.right.next()) {
            (Some(left), Some(right)) => Some(Ok((left, right))),
            (Some(left), None) => {
                self.done = true;
                Some(Err(ZipMismatch::ExtraLeft(left)))
            }
            (None, Some(right)) => {
                self.done = true;
                Some(Err(ZipMismatch::ExtraRight(right)))
            }
            (None, None) => {
                self.done = true;
                None
            }
        }
    }
}

impl<L: Iterator, R: Iterator> std::iter::FusedIterator for ZipExact<L, R> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_every_item_when_lengths_match() {
        let paired = ZipExact::new([1, 2].into_iter(), ["a", "b"].into_iter()).collect::<Vec<_>>();
        assert_eq!(paired, [Ok((1, "a")), Ok((2, "b"))]);
    }

    #[test]
    fn returns_first_extra_item_and_preserves_remaining_source() {
        let mut zipper = ZipExact::new(
            [String::from("a"), String::from("b"), String::from("c")].into_iter(),
            [7].into_iter(),
        );
        assert_eq!(zipper.next(), Some(Ok((String::from("a"), 7))));
        assert_eq!(
            zipper.next(),
            Some(Err(ZipMismatch::ExtraLeft(String::from("b"))))
        );
        assert_eq!(zipper.next(), None);
        let (left, right) = zipper.into_sources();
        assert_eq!(left.collect::<Vec<_>>(), [String::from("c")]);
        assert_eq!(right.count(), 0);
    }

    #[test]
    fn distinguishes_extra_right_item() {
        let mut zipper = ZipExact::new([1].into_iter(), [2, 3].into_iter());
        assert_eq!(zipper.next(), Some(Ok((1, 2))));
        assert_eq!(zipper.next(), Some(Err(ZipMismatch::ExtraRight(3))));
        assert_eq!(zipper.next(), None);
    }
}
