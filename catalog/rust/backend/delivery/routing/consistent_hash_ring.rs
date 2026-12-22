//! Consistent-hash ring over caller-supplied virtual-node hashes.

use std::collections::HashSet;
use std::fmt;
use std::hash::Hash;

/// Why a node could not be added to the ring.
#[derive(Debug, PartialEq, Eq)]
pub enum RingError<K> {
    /// A node with this key is already on the ring.
    DuplicateNode(K),
    /// This virtual-node hash is already used, by the ring or earlier in the slice.
    ///
    /// The rejected node key is not carried by this variant and is dropped.
    DuplicateHash(u64),
    /// A node needs at least one virtual-node hash.
    EmptyVnodes(K),
}

impl<K: fmt::Debug> std::error::Error for RingError<K> {}

impl<K> fmt::Display for RingError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateNode(_) => formatter.write_str("node is already on the ring"),
            Self::DuplicateHash(hash) => {
                write!(formatter, "virtual-node hash {hash} is already in use")
            }
            Self::EmptyVnodes(_) => {
                formatter.write_str("node needs at least one virtual-node hash")
            }
        }
    }
}

/// Routes key hashes to nodes on a consistent-hash ring.
///
/// Each node owns the arc after each of its virtual-node hashes, up to the
/// next virtual node clockwise. Routing picks the first virtual-node hash
/// greater than or equal to the key hash, wrapping to the smallest hash at
/// the end of the ring, so adding or removing a node only remaps the arcs
/// that node owns. The caller supplies well-distributed hashes for both
/// virtual nodes and keys; the ring stores them in one sorted vector and
/// routes by binary search.
///
/// ```
/// use app_components::consistent_hash_ring::ConsistentHashRing;
/// let mut ring = ConsistentHashRing::new();
/// ring.add_node("east", &[100, 300])?;
/// ring.add_node("west", &[200])?;
/// assert_eq!(ring.route(150), Some(&"west"));
/// assert_eq!(ring.route(400), Some(&"east"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct ConsistentHashRing<K> {
    ring: Vec<(u64, K)>,
    nodes: HashSet<K>,
}

impl<K: Eq + Hash + Clone> Default for ConsistentHashRing<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> ConsistentHashRing<K> {
    /// Creates an empty ring.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ring: Vec::new(),
            nodes: HashSet::new(),
        }
    }

    /// Adds a node owning one arc per virtual-node hash.
    ///
    /// Every hash is validated before anything is stored, so a rejected
    /// node leaves the ring exactly as it was.
    ///
    /// # Errors
    /// Returns [`RingError::DuplicateNode`] if the node is already present,
    /// [`RingError::EmptyVnodes`] if `vnode_hashes` is empty, or
    /// [`RingError::DuplicateHash`] for the first hash already in use,
    /// whether by an existing node or earlier in `vnode_hashes` itself.
    pub fn add_node(&mut self, node: K, vnode_hashes: &[u64]) -> Result<(), RingError<K>> {
        if self.nodes.contains(&node) {
            return Err(RingError::DuplicateNode(node));
        }
        if vnode_hashes.is_empty() {
            return Err(RingError::EmptyVnodes(node));
        }
        for (position, &hash) in vnode_hashes.iter().enumerate() {
            let repeats_earlier = vnode_hashes
                .get(..position)
                .is_some_and(|earlier| earlier.contains(&hash));
            if repeats_earlier || self.hash_in_use(hash) {
                return Err(RingError::DuplicateHash(hash));
            }
        }
        for &hash in vnode_hashes {
            let insertion = self.ring.partition_point(|(stored, _)| *stored < hash);
            self.ring.insert(insertion, (hash, node.clone()));
        }
        self.nodes.insert(node);
        Ok(())
    }

    /// Removes a node and all of its arcs. Returns whether it was present.
    ///
    /// Keys on the removed arcs move to the next virtual node clockwise;
    /// every other key keeps its node.
    pub fn remove_node(&mut self, node: &K) -> bool {
        if !self.nodes.remove(node) {
            return false;
        }
        self.ring.retain(|(_, owner)| owner != node);
        true
    }

    /// Returns the node owning `key_hash`, or `None` on an empty ring.
    ///
    /// The owner is the node of the first virtual-node hash greater than or
    /// equal to `key_hash`, wrapping to the smallest hash when `key_hash`
    /// lies past the end of the ring.
    #[must_use]
    pub fn route(&self, key_hash: u64) -> Option<&K> {
        let position = self.ring.partition_point(|(stored, _)| *stored < key_hash);
        self.ring
            .get(position)
            .or_else(|| self.ring.first())
            .map(|(_, owner)| owner)
    }

    /// Returns the number of nodes on the ring.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the total number of virtual nodes on the ring.
    #[must_use]
    pub fn vnode_count(&self) -> usize {
        self.ring.len()
    }

    /// Returns whether the ring has no nodes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    fn hash_in_use(&self, hash: u64) -> bool {
        let position = self.ring.partition_point(|(stored, _)| *stored < hash);
        self.ring
            .get(position)
            .is_some_and(|(stored, _)| *stored == hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_ring_routes_nowhere() {
        let ring: ConsistentHashRing<&str> = ConsistentHashRing::default();
        assert!(ring.is_empty());
        assert_eq!(ring.route(0), None);
        assert_eq!(ring.route(u64::MAX), None);
        assert_eq!(ring.node_count(), 0);
        assert_eq!(ring.vnode_count(), 0);
    }

    fn ring() -> ConsistentHashRing<&'static str> {
        let mut ring = ConsistentHashRing::new();
        ring.add_node("east", &[100, 300])
            .expect("hashes are unique");
        ring.add_node("west", &[200]).expect("hashes are unique");
        ring
    }

    #[test]
    fn routes_to_the_first_hash_at_or_after_the_key() {
        let ring = ring();
        assert_eq!(ring.route(0), Some(&"east"));
        assert_eq!(ring.route(150), Some(&"west"));
        assert_eq!(ring.route(250), Some(&"east"));
        assert_eq!(ring.node_count(), 2);
        assert_eq!(ring.vnode_count(), 3);
    }

    #[test]
    fn exact_hash_hit_uses_that_virtual_node() {
        let ring = ring();
        assert_eq!(ring.route(100), Some(&"east"));
        assert_eq!(ring.route(200), Some(&"west"));
        assert_eq!(ring.route(300), Some(&"east"));
    }

    #[test]
    fn keys_past_the_last_hash_wrap_to_the_smallest() {
        let ring = ring();
        assert_eq!(ring.route(301), Some(&"east"));
        assert_eq!(ring.route(u64::MAX), Some(&"east"));
    }

    #[test]
    fn removal_remaps_only_the_removed_nodes_ranges() {
        let mut ring = ring();
        assert!(ring.remove_node(&"west"));
        assert!(!ring.remove_node(&"west"));
        // 150 was west's arc and moves clockwise to east at 300...
        assert_eq!(ring.route(150), Some(&"east"));
        // ...while east's own arcs are untouched.
        assert_eq!(ring.route(50), Some(&"east"));
        assert_eq!(ring.route(250), Some(&"east"));
        assert_eq!(ring.node_count(), 1);
        assert_eq!(ring.vnode_count(), 2);
    }

    #[test]
    fn duplicate_node_and_empty_vnodes_return_the_key() {
        let mut ring = ring();
        assert_eq!(
            ring.add_node("east", &[400]),
            Err(RingError::DuplicateNode("east"))
        );
        assert_eq!(
            ring.add_node("north", &[]),
            Err(RingError::EmptyVnodes("north"))
        );
        assert_eq!(ring.node_count(), 2);
    }

    #[test]
    fn duplicate_hash_is_rejected_without_changing_the_ring() {
        let mut ring = ring();
        // 500 is free but 200 is not: nothing from this call may be stored.
        assert_eq!(
            ring.add_node("north", &[500, 200]),
            Err(RingError::DuplicateHash(200))
        );
        assert_eq!(
            ring.add_node("north", &[500, 500]),
            Err(RingError::DuplicateHash(500))
        );
        assert_eq!(ring.node_count(), 2);
        assert_eq!(ring.vnode_count(), 3);
        assert_eq!(ring.route(450), Some(&"east"));
        ring.add_node("north", &[500]).expect("hash is still free");
        assert_eq!(ring.route(450), Some(&"north"));
    }
}
