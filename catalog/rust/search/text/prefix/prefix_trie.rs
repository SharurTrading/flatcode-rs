//! Mutable UTF-8-safe prefix trie keyed by strings.
//!
//! ```rust
//! use app_components::prefix_trie::PrefixTrie;
//!
//! let mut trie = PrefixTrie::default();
//! trie.insert("billing/invoices", 1);
//! trie.insert("billing/items", 2);
//! trie.insert("admin/users", 3);
//!
//! let matches = trie.complete("billing/", 10);
//! assert_eq!(
//!     matches,
//!     vec![
//!         ("billing/invoices".to_owned(), &1),
//!         ("billing/items".to_owned(), &2),
//!     ]
//! );
//! assert_eq!(
//!     trie.longest_prefix("billing/invoices/42"),
//!     Some(("billing/invoices", &1))
//! );
//! ```

use std::collections::BTreeMap;

#[derive(Clone, Debug)]
struct TrieNode<V> {
    value: Option<V>,
    children: BTreeMap<char, Self>,
}

impl<V> Default for TrieNode<V> {
    fn default() -> Self {
        Self {
            value: None,
            children: BTreeMap::new(),
        }
    }
}

/// Ordered character trie supporting insert, replace, remove, iterative bounded
/// prefix completion and longest-prefix lookup without splitting UTF-8 scalars.
#[derive(Clone, Debug)]
pub struct PrefixTrie<V> {
    root: TrieNode<V>,
    len: usize,
}

impl<V> Default for PrefixTrie<V> {
    fn default() -> Self {
        Self {
            root: TrieNode::default(),
            len: 0,
        }
    }
}

impl<V> PrefixTrie<V> {
    /// Number of stored keys.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the trie contains no keys.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Inserts `key` with `value`, returning the previous value if `key` existed.
    pub fn insert(&mut self, key: &str, value: V) -> Option<V> {
        let mut node = &mut self.root;
        for ch in key.chars() {
            node = node.children.entry(ch).or_default();
        }
        let previous = node.value.replace(value);
        if previous.is_none() {
            self.len = self.len.saturating_add(1);
        }
        previous
    }

    /// Borrows the value stored at exact `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&V> {
        let mut node = &self.root;
        for ch in key.chars() {
            node = node.children.get(&ch)?;
        }
        node.value.as_ref()
    }

    /// Removes `key` iteratively and prunes now-empty branches.
    pub fn remove(&mut self, key: &str) -> Option<V> {
        // Check existence before allocating a breadcrumb path for pruning.
        self.get(key)?;
        let chars: Vec<char> = key.chars().collect();
        let removed = remove_iterative(&mut self.root, &chars);
        if removed.is_some() {
            self.len = self.len.saturating_sub(1);
        }
        removed
    }

    /// Returns the longest stored key that is a prefix of `text`.
    /// Lifetimes are independent so `text` can be dropped while keeping `&V`.
    #[must_use]
    pub fn longest_prefix<'a, 'b>(&'a self, text: &'b str) -> Option<(&'b str, &'a V)> {
        let mut node = &self.root;
        let mut best = node.value.as_ref().map(|v| ("", v));
        for (idx, ch) in text.char_indices() {
            let Some(next) = node.children.get(&ch) else {
                break;
            };
            node = next;
            if let Some(value) = node.value.as_ref() {
                let end = idx.saturating_add(ch.len_utf8());
                best = Some((&text[..end], value));
            }
        }
        best
    }

    /// Returns up to `limit` `(key, &value)` entries whose keys begin with
    /// `prefix` in Unicode scalar order using an explicit stack.
    #[must_use]
    pub fn complete(&self, prefix: &str, limit: usize) -> Vec<(String, &V)> {
        if limit == 0 {
            return Vec::new();
        }
        let mut node = &self.root;
        for ch in prefix.chars() {
            let Some(next) = node.children.get(&ch) else {
                return Vec::new();
            };
            node = next;
        }
        let mut out = Vec::new();
        let mut stack: Vec<(String, &TrieNode<V>)> = vec![(prefix.to_owned(), node)];
        while let Some((key, current)) = stack.pop() {
            if let Some(value) = current.value.as_ref() {
                out.push((key.clone(), value));
                if out.len() >= limit {
                    break;
                }
            }
            for (&ch, child) in current.children.iter().rev() {
                let mut next_key = key.clone();
                next_key.push(ch);
                stack.push((next_key, child));
            }
        }
        out
    }
}

fn remove_iterative<V>(root: &mut TrieNode<V>, chars: &[char]) -> Option<V> {
    if chars.is_empty() {
        return root.value.take();
    }
    let mut node = &mut *root;
    for &ch in chars {
        node = node.children.get_mut(&ch)?;
    }
    let removed = node.value.take()?;
    prune_empty_suffix(root, chars);
    Some(removed)
}

fn prune_empty_suffix<V>(root: &mut TrieNode<V>, chars: &[char]) {
    let mut depth = chars.len();
    while depth > 0 {
        let parent_depth = depth.saturating_sub(1);
        let mut cursor = &mut *root;
        for &ch in &chars[..parent_depth] {
            let Some(next) = cursor.children.get_mut(&ch) else {
                return;
            };
            cursor = next;
        }
        let edge = chars[parent_depth];
        let should_prune = cursor
            .children
            .get(&edge)
            .is_some_and(|child| child.value.is_none() && child.children.is_empty());
        if !should_prune {
            break;
        }
        cursor.children.remove(&edge);
        depth = parent_depth;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_replaces_removes_and_tracks_length_accurately() {
        let mut trie = PrefixTrie::default();
        assert!(trie.is_empty());
        assert_eq!(trie.insert("alpha", 1), None);
        assert_eq!(trie.insert("alphabet", 2), None);
        assert_eq!(trie.insert("alpha", 10), Some(1));
        assert_eq!(trie.len(), 2);
        assert_eq!(trie.get("alpha"), Some(&10));
        assert_eq!(trie.remove("alpha"), Some(10));
        assert_eq!(trie.remove("alpha"), None);
        assert_eq!(trie.len(), 1);
        assert_eq!(trie.get("alphabet"), Some(&2));
        assert_eq!(trie.remove("alphabet"), Some(2));
        assert!(trie.is_empty());
    }

    #[test]
    fn completes_unicode_prefixes_in_order_and_respects_limit() {
        let mut trie = PrefixTrie::default();
        trie.insert("café-latte", 1);
        trie.insert("café", 2);
        trie.insert("cafe", 3);
        trie.insert("café-mocha", 4);
        assert_eq!(
            trie.complete("café", 2),
            vec![("café".to_owned(), &2), ("café-latte".to_owned(), &1)]
        );
        assert_eq!(trie.complete("café", 0), []);
        assert_eq!(trie.complete("tea", 5), []);
    }

    #[test]
    fn finds_longest_matching_prefix_with_independent_text_lifetime() {
        let mut trie = PrefixTrie::default();
        trie.insert("/", 1);
        trie.insert("/api", 2);
        trie.insert("/api/v2", 3);
        let value = {
            let owned = String::from("/api/v2/orders");
            let (matched, v) = trie.longest_prefix(&owned).unwrap();
            assert_eq!(matched, "/api/v2");
            v
        };
        assert_eq!(value, &3);
        assert_eq!(trie.longest_prefix("/api/v1/orders"), Some(("/api", &2)));
        assert_eq!(trie.longest_prefix("/health"), Some(("/", &1)));
        assert_eq!(trie.longest_prefix("relative"), None);
    }

    #[test]
    fn supports_empty_key_and_prunes_removed_branches() {
        let mut trie = PrefixTrie::default();
        trie.insert("", 99);
        trie.insert("ab", 1);
        assert_eq!(trie.longest_prefix("xyz"), Some(("", &99)));
        assert_eq!(trie.remove("ab"), Some(1));
        assert_eq!(trie.complete("", 10), vec![(String::new(), &99)]);
        assert_eq!(trie.remove(""), Some(99));
        assert!(trie.is_empty());
        assert_eq!(trie.longest_prefix("xyz"), None);
    }
}
