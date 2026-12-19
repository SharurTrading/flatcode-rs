//! Incremental connectivity of numbered elements.

/// An element outside the initial universe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownElement(pub usize);

/// Disjoint sets over the elements `0..count`.
#[derive(Debug)]
pub struct DisjointSets {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl DisjointSets {
    /// Starts with one singleton per element.
    ///
    /// The caller must provide memory for two arrays of `count` indices.
    #[must_use]
    pub fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
            components: count,
        }
    }

    /// Returns the current representative, which can change after a merge.
    ///
    /// # Errors
    /// Returns the unknown element when it is out of bounds.
    pub fn representative(&mut self, element: usize) -> Result<usize, UnknownElement> {
        if element >= self.parent.len() {
            return Err(UnknownElement(element));
        }
        let mut root = element;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut current = element;
        while current != root {
            let next = self.parent[current];
            self.parent[current] = root;
            current = next;
        }
        Ok(root)
    }

    /// Merges two components, returning whether they were previously separate.
    ///
    /// # Errors
    /// Reports the first unknown element, without merging components.
    pub fn merge(&mut self, left: usize, right: usize) -> Result<bool, UnknownElement> {
        let mut left = self.representative(left)?;
        let mut right = self.representative(right)?;
        if left == right {
            return Ok(false);
        }
        if self.size[left] < self.size[right] {
            std::mem::swap(&mut left, &mut right);
        }
        self.parent[right] = left;
        // Both sizes count disjoint subsets of the original universe.
        self.size[left] = self.size[left].saturating_add(self.size[right]);
        self.components = self.components.saturating_sub(1);
        Ok(true)
    }

    /// Returns the number of remaining components.
    #[must_use]
    pub fn component_count(&self) -> usize {
        self.components
    }

    /// Returns the number of elements in the component of an element.
    ///
    /// # Errors
    /// Reports an unknown element outside the universe.
    pub fn component_size(&mut self, element: usize) -> Result<usize, UnknownElement> {
        let root = self.representative(element)?;
        Ok(self.size[root])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_only_distinct_components_and_preserves_their_sizes() {
        let mut sets = DisjointSets::new(5);
        assert_eq!(sets.component_count(), 5);
        assert_eq!(sets.merge(0, 1), Ok(true));
        assert_eq!(sets.merge(3, 2), Ok(true));
        assert_eq!(sets.merge(2, 1), Ok(true));
        assert_eq!(sets.merge(0, 3), Ok(false));
        assert_eq!(sets.merge(4, 4), Ok(false));
        assert_eq!(sets.representative(0), sets.representative(3));
        assert_ne!(sets.representative(0), sets.representative(4));
        assert_eq!(sets.component_count(), 2);
        assert_eq!(sets.component_size(2), Ok(4));
        assert_eq!(sets.component_size(4), Ok(1));
    }

    #[test]
    fn rejected_merge_does_not_join_components() {
        let mut sets = DisjointSets::new(2);
        assert_eq!(sets.merge(0, 2), Err(UnknownElement(2)));
        assert_ne!(sets.representative(0), sets.representative(1));
        assert_eq!(sets.component_count(), 2);
        assert_eq!(sets.component_size(2), Err(UnknownElement(2)));
    }

    #[test]
    fn empty_universe_has_no_components_or_valid_elements() {
        let mut sets = DisjointSets::new(0);
        assert_eq!(sets.component_count(), 0);
        assert_eq!(sets.representative(0), Err(UnknownElement(0)));
    }

    #[test]
    fn connectivity_matches_relabeling_after_every_merge() {
        let mut sets = DisjointSets::new(6);
        let mut labels = [0, 1, 2, 3, 4, 5];
        for (left, right) in [(2, 4), (3, 0), (5, 4), (1, 3), (0, 2), (3, 5), (4, 4)] {
            let old = labels[right];
            let new = labels[left];
            assert_eq!(sets.merge(left, right), Ok(old != new));
            for label in &mut labels {
                if *label == old {
                    *label = new;
                }
            }
            for (a, &label) in labels.iter().enumerate() {
                for (b, &other) in labels.iter().enumerate() {
                    assert_eq!(
                        sets.representative(a) == sets.representative(b),
                        label == other
                    );
                }
                assert_eq!(
                    sets.component_size(a),
                    Ok(labels.iter().filter(|&&other| other == label).count())
                );
            }
        }
    }
}
