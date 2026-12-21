//! Index multiple nonempty byte patterns in a trie with failure links and locate all occurrences.

use std::collections::{BTreeMap, VecDeque};

#[derive(Default)]
struct Node {
    edges: BTreeMap<u8, usize>,
    failure: usize,
    outputs: Vec<usize>,
}

/// Exact multi-pattern byte index.
pub struct MultiPatternByteSearch {
    nodes: Vec<Node>,
    lengths: Vec<usize>,
}

impl MultiPatternByteSearch {
    /// Create an index bounded by trie nodes and stored pattern references.
    ///
    /// Empty patterns are invalid; None indicates invalid input or exhausted node budget.
    #[must_use]
    pub fn new(patterns: &[&[u8]], max_nodes: usize, max_output_refs: usize) -> Option<Self> {
        if max_nodes == 0
            || patterns.len() > max_output_refs
            || patterns.iter().any(|pattern| pattern.is_empty())
        {
            return None;
        }
        let mut nodes = vec![Node::default()];
        let mut output_refs = patterns.len();
        let mut lengths = Vec::with_capacity(patterns.len());
        for (index, pattern) in patterns.iter().enumerate() {
            let mut state = 0;
            for &byte in *pattern {
                if let Some(&next) = nodes[state].edges.get(&byte) {
                    state = next;
                } else {
                    if nodes.len() >= max_nodes {
                        return None;
                    }
                    let next = nodes.len();
                    nodes.push(Node::default());
                    nodes[state].edges.insert(byte, next);
                    state = next;
                }
            }
            nodes[state].outputs.push(index);
            lengths.push(pattern.len());
        }
        let mut queue: VecDeque<_> = nodes[0].edges.values().copied().collect();
        while let Some(state) = queue.pop_front() {
            let edges: Vec<_> = nodes[state]
                .edges
                .iter()
                .map(|(&byte, &next)| (byte, next))
                .collect();
            for (byte, next) in edges {
                let mut fallback = nodes[state].failure;
                while fallback != 0 && !nodes[fallback].edges.contains_key(&byte) {
                    fallback = nodes[fallback].failure;
                }
                let failure = nodes[fallback].edges.get(&byte).copied().unwrap_or(0);
                nodes[next].failure = failure;
                output_refs = output_refs.checked_add(nodes[failure].outputs.len())?;
                if output_refs > max_output_refs {
                    return None;
                }
                let inherited = nodes[failure].outputs.clone();
                nodes[next].outputs.extend(inherited);
                nodes[next].outputs.sort_unstable();
                queue.push_back(next);
            }
        }
        Some(Self { nodes, lengths })
    }

    /// Return (pattern index, start offset) for all matches up to the supplied match budget.
    ///
    /// Returns None rather than truncating if more matches occur.
    #[must_use]
    pub fn matches(&self, bytes: &[u8], max_matches: usize) -> Option<Vec<(usize, usize)>> {
        let mut state = 0;
        let mut matches = Vec::new();
        for (index, &byte) in bytes.iter().enumerate() {
            while state != 0 && !self.nodes[state].edges.contains_key(&byte) {
                state = self.nodes[state].failure;
            }
            state = self.nodes[state].edges.get(&byte).copied().unwrap_or(0);
            for &pattern in &self.nodes[state].outputs {
                if matches.len() == max_matches {
                    return None;
                }
                let start = index.checked_add(1)?.checked_sub(self.lengths[pattern])?;
                matches.push((pattern, start));
            }
        }
        Some(matches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_overlapping_patterns_and_inherited_suffix_matches() {
        let index = MultiPatternByteSearch::new(&[b"he", b"she", b"hers", b"his"], 20, 20)
            .expect("bounded");
        assert_eq!(
            index.matches(b"ushers", 8),
            Some(vec![(0, 2), (1, 1), (2, 2)])
        );
    }

    #[test]
    fn retains_repeated_pattern_identity() {
        let index = MultiPatternByteSearch::new(&[b"a", b"a"], 2, 2).expect("bounded");
        assert_eq!(
            index.matches(b"aa", 4),
            Some(vec![(0, 0), (1, 0), (0, 1), (1, 1)])
        );
    }

    #[test]
    fn rejects_node_and_match_budget_excess() {
        assert!(MultiPatternByteSearch::new(&[b"abc"], 3, 2).is_none());
        assert!(MultiPatternByteSearch::new(&[b"a", b"aa"], 3, 2).is_none());
        let index = MultiPatternByteSearch::new(&[b"a"], 2, 1).expect("bounded");
        assert_eq!(index.matches(b"aa", 1), None);
    }
}
