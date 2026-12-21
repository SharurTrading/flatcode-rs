//! Own an append-only hierarchy with stable typed node identities and validated parent changes.

/// Stable node identity within its originating forest.
///
/// Supply identities only to the forest that issued them; identities are not globally unique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(usize);

/// Insertion refusal retaining the original owned payload.
#[derive(Debug, PartialEq, Eq)]
pub enum ForestInsertError<T> {
    /// Parent does not exist.
    UnknownParent(T),
    /// Configured node limit was reached.
    Full(T),
    /// Node or child storage reservation failed.
    Capacity(T),
}

/// Failure changing a node's parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForestMoveError {
    /// Moving node does not exist.
    UnknownNode,
    /// Requested parent does not exist.
    UnknownParent,
    /// Requested parent is the node or one of its descendants.
    Cycle,
    /// Destination child-list reservation failed.
    Capacity,
    /// Existing parent link is inconsistent.
    InvalidLink,
}

/// Node query referenced an unknown identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownNode;

struct Node<T> {
    value: T,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

/// Owned append-only forest with private relation state.
pub struct OwnedForest<T> {
    nodes: Vec<Node<T>>,
    max_nodes: usize,
}

impl<T> OwnedForest<T> {
    /// Create an empty forest without preallocating declared capacity.
    #[must_use]
    pub const fn new(max_nodes: usize) -> Self {
        Self {
            nodes: Vec::new(),
            max_nodes,
        }
    }

    /// Insert a root or child while retaining payload ownership on rejection.
    ///
    /// # Errors
    /// Returns value on unknown parent, node-limit failure or allocation failure.
    pub fn insert(
        &mut self,
        parent: Option<NodeId>,
        value: T,
    ) -> Result<NodeId, ForestInsertError<T>> {
        if parent.is_some_and(|parent| parent.0 >= self.nodes.len()) {
            return Err(ForestInsertError::UnknownParent(value));
        }
        if self.nodes.len() >= self.max_nodes {
            return Err(ForestInsertError::Full(value));
        }
        if self.nodes.try_reserve(1).is_err() {
            return Err(ForestInsertError::Capacity(value));
        }
        if let Some(parent) = parent
            && self.nodes[parent.0].children.try_reserve(1).is_err()
        {
            return Err(ForestInsertError::Capacity(value));
        }
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            value,
            parent,
            children: Vec::new(),
        });
        if let Some(parent) = parent {
            self.nodes[parent.0].children.push(id);
        }
        Ok(id)
    }

    /// Move a subtree under a different parent or make it a root.
    ///
    /// # Errors
    /// Rejects unknown identities, cycles, allocation failures or inconsistent existing links before changing relationships.
    pub fn move_subtree(
        &mut self,
        node: NodeId,
        parent: Option<NodeId>,
    ) -> Result<(), ForestMoveError> {
        let previous = self
            .nodes
            .get(node.0)
            .ok_or(ForestMoveError::UnknownNode)?
            .parent;
        if parent == previous {
            return Ok(());
        }
        let mut ancestor = parent;
        while let Some(id) = ancestor {
            if id == node {
                return Err(ForestMoveError::Cycle);
            }
            ancestor = self
                .nodes
                .get(id.0)
                .ok_or(ForestMoveError::UnknownParent)?
                .parent;
        }
        let prior_position = if let Some(old) = previous {
            Some(
                self.nodes
                    .get(old.0)
                    .ok_or(ForestMoveError::InvalidLink)?
                    .children
                    .iter()
                    .position(|&child| child == node)
                    .ok_or(ForestMoveError::InvalidLink)?,
            )
        } else {
            None
        };
        if let Some(parent) = parent {
            self.nodes[parent.0]
                .children
                .try_reserve(1)
                .map_err(|_| ForestMoveError::Capacity)?;
        }
        if let (Some(old), Some(position)) = (previous, prior_position) {
            self.nodes[old.0].children.remove(position);
        }
        if let Some(parent) = parent {
            self.nodes[parent.0].children.push(node);
        }
        self.nodes[node.0].parent = parent;
        Ok(())
    }

    /// Query parent identity, distinguishing a root from unknown node.
    ///
    /// # Errors
    /// Returns an error for an unknown node identity.
    pub fn parent(&self, node: NodeId) -> Result<Option<NodeId>, UnknownNode> {
        self.nodes
            .get(node.0)
            .map(|node| node.parent)
            .ok_or(UnknownNode)
    }

    /// Borrow child identities in stored sibling order.
    #[must_use]
    pub fn children(&self, node: NodeId) -> Option<&[NodeId]> {
        self.nodes.get(node.0).map(|node| node.children.as_slice())
    }

    /// Iterate root identities in original node insertion order.
    pub fn roots(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.nodes
            .iter()
            .enumerate()
            .filter_map(|(index, node)| node.parent.is_none().then_some(NodeId(index)))
    }

    /// Borrow a node's payload.
    #[must_use]
    pub fn get(&self, node: NodeId) -> Option<&T> {
        self.nodes.get(node.0).map(|node| &node.value)
    }

    /// Mutably borrow a payload without changing relationships.
    pub fn get_mut(&mut self, node: NodeId) -> Option<&mut T> {
        self.nodes.get_mut(node.0).map(|node| &mut node.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_subtree_and_preserves_descendant_links_and_sibling_order() {
        let mut forest = OwnedForest::new(6);
        let root = forest.insert(None, "root").expect("root");
        let left = forest.insert(Some(root), "left").expect("child");
        let right = forest.insert(Some(root), "right").expect("child");
        let leaf = forest.insert(Some(left), "leaf").expect("leaf");
        let prior = forest.insert(Some(right), "prior").expect("child");
        assert_eq!(forest.move_subtree(left, Some(right)), Ok(()));
        assert_eq!(forest.children(root), Some(&[right][..]));
        assert_eq!(forest.children(right), Some(&[prior, left][..]));
        assert_eq!(forest.children(left), Some(&[leaf][..]));
        assert_eq!(forest.parent(leaf), Ok(Some(left)));
    }

    #[test]
    fn rejects_cycle_without_altering_relationships() {
        let mut forest = OwnedForest::new(3);
        let root = forest.insert(None, 1).expect("root");
        let child = forest.insert(Some(root), 2).expect("child");
        assert_eq!(
            forest.move_subtree(root, Some(child)),
            Err(ForestMoveError::Cycle)
        );
        assert_eq!(forest.parent(root), Ok(None));
        assert_eq!(forest.parent(child), Ok(Some(root)));
        assert_eq!(forest.children(root), Some(&[child][..]));
    }

    #[test]
    fn distinguishes_root_unknown_parent_and_capacity_rejection() {
        let mut forest = OwnedForest::new(1);
        let root = forest.insert(None, String::from("root")).expect("root");
        assert_eq!(forest.parent(root), Ok(None));
        assert_eq!(forest.parent(NodeId(8)), Err(UnknownNode));
        assert_eq!(
            forest.insert(Some(NodeId(8)), String::from("missing")),
            Err(ForestInsertError::UnknownParent(String::from("missing")))
        );
        assert_eq!(
            forest.insert(Some(root), String::from("extra")),
            Err(ForestInsertError::Full(String::from("extra")))
        );
        assert_eq!(forest.roots().collect::<Vec<_>>(), [root]);
    }
}
