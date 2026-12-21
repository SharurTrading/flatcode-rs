//! Accumulate the bounding rectangle enclosing all nonempty invalidated regions.

/// Inverted rectangle bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidRect;

/// Pending aggregate dirty rectangle.
#[derive(Default)]
pub struct DirtyRegion {
    bounds: Option<(i32, i32, i32, i32)>,
}

impl DirtyRegion {
    /// Mark a rectangle as dirty.
    ///
    /// # Errors
    /// Rejects inverted bounds without changing the pending dirty rectangle.
    pub fn mark(
        &mut self,
        (left, top, right, bottom): (i32, i32, i32, i32),
    ) -> Result<(), InvalidRect> {
        if left > right || top > bottom {
            return Err(InvalidRect);
        }
        if left == right || top == bottom {
            return Ok(());
        }
        self.bounds = Some(
            self.bounds
                .map_or((left, top, right, bottom), |(a, b, c, d)| {
                    (a.min(left), b.min(top), c.max(right), d.max(bottom))
                }),
        );
        Ok(())
    }

    /// Take the pending invalidation and start a fresh accumulation.
    pub fn take(&mut self) -> Option<(i32, i32, i32, i32)> {
        self.bounds.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_enclosing_bounds_then_resets() {
        let mut dirty = DirtyRegion::default();
        assert_eq!(dirty.mark((1, 2, 4, 5)), Ok(()));
        assert_eq!(dirty.mark((-2, 4, 3, 9)), Ok(()));
        assert_eq!(dirty.take(), Some((-2, 2, 4, 9)));
        assert_eq!(dirty.take(), None);
    }

    #[test]
    fn ignores_empty_and_rejects_inverted_bounds() {
        let mut dirty = DirtyRegion::default();
        assert_eq!(dirty.mark((0, 0, 1, 1)), Ok(()));
        assert_eq!(dirty.mark((-9, -9, -9, 8)), Ok(()));
        assert_eq!(dirty.mark((2, 0, 1, 1)), Err(InvalidRect));
        assert_eq!(dirty.take(), Some((0, 0, 1, 1)));
    }
}
