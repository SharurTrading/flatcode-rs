//! Segment route matcher with literal, parameter, and trailing wildcard precedence.
//!
//! ```rust
//! use app_components::radix_route_table::RadixRouteTable;
//!
//! let mut routes = RadixRouteTable::default();
//! routes.insert("/users/me", "current").map_err(|_| "route")?;
//! routes.insert("/users/:id", "by_id").map_err(|_| "route")?;
//! routes.insert("/files/*rest", "file").map_err(|_| "route")?;
//!
//! let me = routes.match_path("/users/me").ok_or("miss")?;
//! assert_eq!(*me.value, "current");
//! assert_eq!(me.params, []);
//!
//! let user = routes.match_path("/users/42").ok_or("miss")?;
//! assert_eq!(*user.value, "by_id");
//! assert_eq!(user.params, vec![("id", "42")]);
//!
//! let file = routes.match_path("/files/docs/a.txt").ok_or("miss")?;
//! assert_eq!(*file.value, "file");
//! assert_eq!(file.params, vec![("rest", "docs/a.txt")]);
//! Ok::<(), &str>(())
//! ```

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Validation or conflict error returned by [`RadixRouteTable::insert`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteError {
    /// Pattern was empty or did not begin with `'/'`.
    InvalidStart {
        /// Supplied route pattern.
        pattern: String,
    },
    /// Pattern contained an empty segment (such as `"//"` or a trailing slash on a non-root route).
    EmptySegment {
        /// Supplied route pattern.
        pattern: String,
    },
    /// A `:param` segment omitted its capture name.
    InvalidParamName {
        /// Supplied route pattern.
        pattern: String,
    },
    /// A `*wildcard` segment omitted its capture name.
    InvalidWildcardName {
        /// Supplied route pattern.
        pattern: String,
    },
    /// A `*wildcard` segment appeared before the final segment.
    WildcardNotTrailing {
        /// Supplied route pattern.
        pattern: String,
    },
    /// A capture name appeared more than once in the same pattern.
    DuplicateCaptureName {
        /// Supplied route pattern.
        pattern: String,
        /// Repeated capture name.
        name: String,
    },
    /// A route with the same structural specificity already exists.
    Conflict {
        /// Conflicting route pattern.
        pattern: String,
    },
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { pattern } => write!(f, "route must start with '/': {pattern}"),
            Self::EmptySegment { pattern } => write!(f, "route has an empty segment: {pattern}"),
            Self::InvalidParamName { pattern } => {
                write!(f, "route has an empty parameter name: {pattern}")
            }
            Self::InvalidWildcardName { pattern } => {
                write!(f, "route has an empty wildcard name: {pattern}")
            }
            Self::WildcardNotTrailing { pattern } => {
                write!(f, "wildcard must be the final segment: {pattern}")
            }
            Self::DuplicateCaptureName { pattern, name } => {
                write!(f, "duplicate capture '{name}' in route: {pattern}")
            }
            Self::Conflict { pattern } => {
                write!(f, "route conflicts with an existing pattern: {pattern}")
            }
        }
    }
}

impl Error for RouteError {}

/// Successful match borrowing the route value and zero-copy captures from the path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteMatch<'a, 'b, V> {
    /// Stored value for the matched route.
    pub value: &'a V,
    /// Captured `(name, value)` pairs in pattern order.
    pub params: Vec<(&'a str, &'b str)>,
}

enum Segment<'a> {
    Literal(&'a str),
    Param,
    Wildcard,
}

#[derive(Clone, Debug)]
struct Terminal<V> {
    param_names: Vec<String>,
    value: V,
}

#[derive(Clone, Debug)]
struct RouteNode<V> {
    literals: BTreeMap<String, Self>,
    param: Option<Box<Self>>,
    wildcard: Option<Terminal<V>>,
    terminal: Option<Terminal<V>>,
}

impl<V> Default for RouteNode<V> {
    fn default() -> Self {
        Self {
            literals: BTreeMap::new(),
            param: None,
            wildcard: None,
            terminal: None,
        }
    }
}

/// Deterministic segment route table matching literal segments before `:param`
/// captures and trailing `*wildcard` segments with backtracking on partial hits.
#[derive(Clone, Debug)]
pub struct RadixRouteTable<V> {
    root: RouteNode<V>,
    len: usize,
}

impl<V> Default for RadixRouteTable<V> {
    fn default() -> Self {
        Self {
            root: RouteNode::default(),
            len: 0,
        }
    }
}

impl<V> RadixRouteTable<V> {
    /// Number of registered routes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when no routes are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Validates and registers `pattern` mapped to `value`.
    ///
    /// Exact duplicates (including `:a` vs `:b` or `*a` vs `*b` at the same
    /// structural position) are rejected without modifying the table.
    ///
    /// # Errors
    /// Returns [`RouteError`] if `pattern` is malformed or conflicts with an existing route.
    pub fn insert(&mut self, pattern: &str, value: V) -> Result<(), RouteError> {
        let (segments, capture_names) = parse_pattern(pattern)?;
        if has_conflict(&self.root, &segments) {
            return Err(RouteError::Conflict {
                pattern: pattern.to_owned(),
            });
        }
        let terminal = Terminal {
            param_names: capture_names,
            value,
        };
        insert_segments(&mut self.root, &segments, terminal);
        self.len = self.len.saturating_add(1);
        Ok(())
    }

    /// Matches `path` against registered routes using specificity precedence
    /// (literal > `:param` > trailing `*wildcard`).
    ///
    /// Wildcards match one or more trailing segments and borrow directly from `path`.
    #[must_use]
    pub fn match_path<'a, 'b>(&'a self, path: &'b str) -> Option<RouteMatch<'a, 'b, V>> {
        let segments = split_path_segments(path)?;
        let mut captures: Vec<&'b str> = Vec::new();
        let terminal = match_node(&self.root, path, &segments, 0, &mut captures)?;
        let params = terminal
            .param_names
            .iter()
            .map(String::as_str)
            .zip(captures)
            .collect();
        Some(RouteMatch {
            value: &terminal.value,
            params,
        })
    }
}

fn parse_pattern(pattern: &str) -> Result<(Vec<Segment<'_>>, Vec<String>), RouteError> {
    let Some(rest) = pattern.strip_prefix('/') else {
        return Err(RouteError::InvalidStart {
            pattern: pattern.to_owned(),
        });
    };
    if rest.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let raw_parts: Vec<&str> = rest.split('/').collect();
    let last_idx = raw_parts.len().saturating_sub(1);
    let mut segments = Vec::with_capacity(raw_parts.len());
    let mut names = Vec::new();
    let mut seen = BTreeSet::new();

    for (idx, part) in raw_parts.into_iter().enumerate() {
        if part.is_empty() {
            return Err(RouteError::EmptySegment {
                pattern: pattern.to_owned(),
            });
        }
        if let Some(name) = part.strip_prefix(':') {
            if name.is_empty() {
                return Err(RouteError::InvalidParamName {
                    pattern: pattern.to_owned(),
                });
            }
            if !seen.insert(name) {
                return Err(RouteError::DuplicateCaptureName {
                    pattern: pattern.to_owned(),
                    name: name.to_owned(),
                });
            }
            names.push(name.to_owned());
            segments.push(Segment::Param);
        } else if let Some(name) = part.strip_prefix('*') {
            if name.is_empty() {
                return Err(RouteError::InvalidWildcardName {
                    pattern: pattern.to_owned(),
                });
            }
            if idx != last_idx {
                return Err(RouteError::WildcardNotTrailing {
                    pattern: pattern.to_owned(),
                });
            }
            if !seen.insert(name) {
                return Err(RouteError::DuplicateCaptureName {
                    pattern: pattern.to_owned(),
                    name: name.to_owned(),
                });
            }
            names.push(name.to_owned());
            segments.push(Segment::Wildcard);
        } else {
            segments.push(Segment::Literal(part));
        }
    }
    Ok((segments, names))
}

fn has_conflict<V>(root: &RouteNode<V>, segments: &[Segment<'_>]) -> bool {
    let mut node = root;
    for seg in segments {
        match seg {
            Segment::Literal(text) => {
                let Some(next) = node.literals.get(*text) else {
                    return false;
                };
                node = next;
            }
            Segment::Param => {
                let Some(next) = node.param.as_deref() else {
                    return false;
                };
                node = next;
            }
            Segment::Wildcard => return node.wildcard.is_some(),
        }
    }
    node.terminal.is_some()
}

fn insert_segments<V>(root: &mut RouteNode<V>, segments: &[Segment<'_>], terminal: Terminal<V>) {
    let mut node = root;
    for seg in segments {
        match seg {
            Segment::Literal(text) => {
                node = node.literals.entry((*text).to_owned()).or_default();
            }
            Segment::Param => {
                node = node
                    .param
                    .get_or_insert_with(|| Box::new(RouteNode::default()));
            }
            Segment::Wildcard => {
                node.wildcard = Some(terminal);
                return;
            }
        }
    }
    node.terminal = Some(terminal);
}

struct PathSegment<'b> {
    start: usize,
    text: &'b str,
}

fn split_path_segments(path: &str) -> Option<Vec<PathSegment<'_>>> {
    let rest = path.strip_prefix('/')?;
    if rest.is_empty() {
        return Some(Vec::new());
    }
    let mut offset: usize = 1;
    let mut segments = Vec::new();
    for part in rest.split('/') {
        if part.is_empty() {
            return None;
        }
        segments.push(PathSegment {
            start: offset,
            text: part,
        });
        offset = offset.saturating_add(part.len()).saturating_add(1);
    }
    Some(segments)
}

fn match_node<'a, 'b, V>(
    node: &'a RouteNode<V>,
    path: &'b str,
    segments: &[PathSegment<'b>],
    idx: usize,
    captures: &mut Vec<&'b str>,
) -> Option<&'a Terminal<V>> {
    if idx == segments.len() {
        return node.terminal.as_ref();
    }
    let current = &segments[idx];
    let next_idx = idx.saturating_add(1);

    if let Some(child) = node.literals.get(current.text)
        && let Some(found) = match_node(child, path, segments, next_idx, captures)
    {
        return Some(found);
    }
    if let Some(child) = node.param.as_deref() {
        captures.push(current.text);
        if let Some(found) = match_node(child, path, segments, next_idx, captures) {
            return Some(found);
        }
        captures.pop();
    }
    if let Some(wild) = node.wildcard.as_ref() {
        captures.push(&path[current.start..]);
        return Some(wild);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_literal_over_param_over_wildcard_with_backtracking() {
        let mut routes = RadixRouteTable::default();
        routes.insert("/", "root").unwrap();
        routes
            .insert("/users/admin/profile", "admin_profile")
            .unwrap();
        routes
            .insert("/users/:id/settings", "user_settings")
            .unwrap();
        routes.insert("/users/:uid", "user_detail").unwrap();
        routes.insert("/users/*rest", "user_fallback").unwrap();

        assert_eq!(routes.match_path("/").map(|m| *m.value), Some("root"));
        assert_eq!(
            routes.match_path("/users/admin/profile").map(|m| *m.value),
            Some("admin_profile")
        );
        let backtracked = routes.match_path("/users/admin/settings").unwrap();
        assert_eq!(*backtracked.value, "user_settings");
        assert_eq!(backtracked.params, vec![("id", "admin")]);

        let detail = routes.match_path("/users/42").unwrap();
        assert_eq!(*detail.value, "user_detail");
        assert_eq!(detail.params, vec![("uid", "42")]);

        let wild = routes.match_path("/users/a/b/c").unwrap();
        assert_eq!(*wild.value, "user_fallback");
        assert_eq!(wild.params, vec![("rest", "a/b/c")]);
        assert_eq!(routes.match_path("/users"), None);
    }

    #[test]
    fn rejects_malformed_patterns_and_structural_conflicts_without_mutating() {
        let mut routes = RadixRouteTable::default();
        routes.insert("/items/:id", "item").unwrap();
        routes.insert("/files/*path", "files").unwrap();

        assert_eq!(
            routes.insert("relative", "x"),
            Err(RouteError::InvalidStart {
                pattern: "relative".to_owned()
            })
        );
        assert_eq!(
            routes.insert("/items//new", "x"),
            Err(RouteError::EmptySegment {
                pattern: "/items//new".to_owned()
            })
        );
        assert_eq!(
            routes.insert("/items/", "x"),
            Err(RouteError::EmptySegment {
                pattern: "/items/".to_owned()
            })
        );
        assert_eq!(
            routes.insert("/items/:", "x"),
            Err(RouteError::InvalidParamName {
                pattern: "/items/:".to_owned()
            })
        );
        assert_eq!(
            routes.insert("/files/*", "x"),
            Err(RouteError::InvalidWildcardName {
                pattern: "/files/*".to_owned()
            })
        );
        assert_eq!(
            routes.insert("/files/*path/more", "x"),
            Err(RouteError::WildcardNotTrailing {
                pattern: "/files/*path/more".to_owned()
            })
        );
        assert_eq!(
            routes.insert("/a/:id/b/:id", "x"),
            Err(RouteError::DuplicateCaptureName {
                pattern: "/a/:id/b/:id".to_owned(),
                name: "id".to_owned()
            })
        );
        assert_eq!(
            routes.insert("/items/:item_id", "dup"),
            Err(RouteError::Conflict {
                pattern: "/items/:item_id".to_owned()
            })
        );
        assert_eq!(
            routes.insert("/files/*other", "dup"),
            Err(RouteError::Conflict {
                pattern: "/files/*other".to_owned()
            })
        );
        assert_eq!(routes.len(), 2);
        assert_eq!(
            routes.match_path("/items/9").map(|m| *m.value),
            Some("item")
        );
    }

    #[test]
    fn preserves_utf8_captures_and_rejects_invalid_lookup_paths() {
        let mut routes = RadixRouteTable::default();
        routes.insert("/docs/:lang/*slug", "doc").unwrap();
        let matched = routes.match_path("/docs/日本語/入門/索引").unwrap();
        assert_eq!(
            matched.params,
            vec![("lang", "日本語"), ("slug", "入門/索引")]
        );
        assert_eq!(routes.match_path("docs/en/a"), None);
        assert_eq!(routes.match_path("/docs//a"), None);
        assert_eq!(routes.match_path("/docs/en/a/"), None);
    }
}
