//! Validated synonym expander with bounded-hop BFS and basis-point weight decay.
//!
//! ```rust
//! use app_components::synonym_expander::SynonymExpander;
//!
//! let mut synonyms = SynonymExpander::default();
//! synonyms.add_symmetric("car", "auto").map_err(|_| "rule")?;
//! synonyms.add_directed("auto", "vehicle").map_err(|_| "rule")?;
//!
//! let expanded = synonyms.expand("Car", 2, 8_000).map_err(|_| "expand")?;
//! assert_eq!(
//!     expanded,
//!     vec![
//!         ("car".to_owned(), 10_000),
//!         ("auto".to_owned(), 8_000),
//!         ("vehicle".to_owned(), 6_400),
//!     ]
//! );
//! Ok::<(), &str>(())
//! ```

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    error::Error,
    fmt,
};

/// Validation failure returned by [`SynonymExpander`] methods.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SynonymError {
    /// A supplied rule term was empty or whitespace-only.
    EmptyTerm,
    /// A rule mapped a normalized term to itself.
    SelfRule {
        /// Normalized term.
        term: String,
    },
    /// Decay factor exceeded `10_000` basis points (`1.0`).
    InvalidDecayBps {
        /// Supplied invalid value.
        decay_bps: u16,
    },
}

impl fmt::Display for SynonymError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTerm => write!(f, "synonym term must not be empty"),
            Self::SelfRule { term } => write!(f, "synonym rule cannot map '{term}' to itself"),
            Self::InvalidDecayBps { decay_bps } => {
                write!(f, "decay_bps must be at most 10000, received {decay_bps}")
            }
        }
    }
}

impl Error for SynonymError {}

/// Directed and symmetric synonym graph supporting cycle-safe, bounded-hop
/// breadth-first query expansion with integer basis-point decay.
#[derive(Clone, Debug, Default)]
pub struct SynonymExpander {
    edges: BTreeMap<String, BTreeSet<String>>,
}

impl SynonymExpander {
    /// Adds a one-way rule from normalized `from` to normalized `to`.
    ///
    /// # Errors
    /// Returns [`SynonymError::EmptyTerm`] if either term is blank, or
    /// [`SynonymError::SelfRule`] if both normalize to the same term.
    pub fn add_directed(&mut self, from: &str, to: &str) -> Result<(), SynonymError> {
        let src = normalize_rule_term(from)?;
        let dst = normalize_rule_term(to)?;
        if src == dst {
            return Err(SynonymError::SelfRule { term: src });
        }
        self.edges.entry(src).or_default().insert(dst);
        Ok(())
    }

    /// Adds bidirectional rules between normalized `left` and `right`.
    ///
    /// # Errors
    /// Returns [`SynonymError::EmptyTerm`] if either term is blank, or
    /// [`SynonymError::SelfRule`] if both normalize to the same term.
    pub fn add_symmetric(&mut self, left: &str, right: &str) -> Result<(), SynonymError> {
        let a = normalize_rule_term(left)?;
        let b = normalize_rule_term(right)?;
        if a == b {
            return Err(SynonymError::SelfRule { term: a });
        }
        self.edges.entry(a.clone()).or_default().insert(b.clone());
        self.edges.entry(b).or_default().insert(a);
        Ok(())
    }

    /// Expands `term` up to `max_hops` edges away with multiplicative
    /// `decay_bps` per hop (`0..=10_000`).
    ///
    /// The normalized seed term is included at `10_000` basis points. Each
    /// reachable term appears once at its shortest hop distance (highest
    /// weight). Results are sorted by weight descending, then lexically ascending.
    ///
    /// # Errors
    /// Returns [`SynonymError::InvalidDecayBps`] if `decay_bps > 10_000`.
    pub fn expand(
        &self,
        term: &str,
        max_hops: usize,
        decay_bps: u16,
    ) -> Result<Vec<(String, u16)>, SynonymError> {
        if decay_bps > 10_000 {
            return Err(SynonymError::InvalidDecayBps { decay_bps });
        }
        let seed = term.trim().to_lowercase();
        if seed.is_empty() {
            return Ok(Vec::new());
        }

        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(seed.clone());
        let mut queue: VecDeque<(String, usize, u16)> = VecDeque::new();
        queue.push_back((seed, 0, 10_000));
        let mut results: Vec<(String, u16)> = Vec::new();

        while let Some((current, depth, weight_bps)) = queue.pop_front() {
            results.push((current.clone(), weight_bps));
            if depth >= max_hops {
                continue;
            }
            let Some(neighbors) = self.edges.get(&current) else {
                continue;
            };
            let next_depth = depth.saturating_add(1);
            let next_weight = decay_weight_bps(weight_bps, decay_bps);
            for next in neighbors {
                if visited.insert(next.clone()) {
                    queue.push_back((next.clone(), next_depth, next_weight));
                }
            }
        }

        results.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Ok(results)
    }
}

fn normalize_rule_term(term: &str) -> Result<String, SynonymError> {
    let normalized = term.trim().to_lowercase();
    if normalized.is_empty() {
        return Err(SynonymError::EmptyTerm);
    }
    Ok(normalized)
}

fn decay_weight_bps(weight_bps: u16, decay_bps: u16) -> u16 {
    let product = u32::from(weight_bps).saturating_mul(u32::from(decay_bps));
    let scaled = product.checked_div(10_000).unwrap_or(0);
    u16::try_from(scaled).unwrap_or(10_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_empty_self_and_decay_bounds() {
        let mut expander = SynonymExpander::default();
        assert_eq!(
            expander.add_directed("   ", "valid"),
            Err(SynonymError::EmptyTerm)
        );
        assert_eq!(
            expander.add_symmetric("valid", ""),
            Err(SynonymError::EmptyTerm)
        );
        assert_eq!(
            expander.add_directed("Rust", " rust "),
            Err(SynonymError::SelfRule {
                term: "rust".to_owned()
            })
        );
        assert_eq!(
            expander.add_symmetric("API", "api"),
            Err(SynonymError::SelfRule {
                term: "api".to_owned()
            })
        );
        assert_eq!(
            expander.expand("rust", 1, 10_001),
            Err(SynonymError::InvalidDecayBps { decay_bps: 10_001 })
        );
        assert_eq!(expander.expand("  ", 3, 8_000), Ok(Vec::new()));
    }

    #[test]
    fn prevents_cycles_and_keeps_shortest_hop_weight() {
        let mut expander = SynonymExpander::default();
        expander.add_symmetric("a", "b").unwrap();
        expander.add_symmetric("b", "c").unwrap();
        expander.add_directed("c", "a").unwrap();
        expander.add_directed("a", "c").unwrap();
        expander.add_directed("c", "d").unwrap();

        let one_hop = expander.expand("a", 1, 5_000).unwrap();
        assert_eq!(
            one_hop,
            vec![
                ("a".to_owned(), 10_000),
                ("b".to_owned(), 5_000),
                ("c".to_owned(), 5_000),
            ]
        );
        let two_hops = expander.expand("a", 2, 5_000).unwrap();
        assert_eq!(
            two_hops,
            vec![
                ("a".to_owned(), 10_000),
                ("b".to_owned(), 5_000),
                ("c".to_owned(), 5_000),
                ("d".to_owned(), 2_500),
            ]
        );
        let zero_hops = expander.expand("A", 0, 5_000).unwrap();
        assert_eq!(zero_hops, vec![("a".to_owned(), 10_000)]);
    }

    #[test]
    fn respects_directionality_unicode_and_zero_decay() {
        let mut expander = SynonymExpander::default();
        expander.add_directed("café", "espresso").unwrap();
        assert_eq!(
            expander.expand("espresso", 3, 8_000).unwrap(),
            vec![("espresso".to_owned(), 10_000)]
        );
        assert_eq!(
            expander.expand("CAFÉ", 1, 0).unwrap(),
            vec![("café".to_owned(), 10_000), ("espresso".to_owned(), 0)]
        );
    }
}
