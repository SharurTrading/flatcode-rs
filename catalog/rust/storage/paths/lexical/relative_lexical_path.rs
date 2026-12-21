//! Compute a relative path between two pre-normalized lexical paths sharing the same path anchor.

use std::path::{Component, Path, PathBuf};

/// Invalid lexical relative-path request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelativePathError {
    /// Paths have different root or platform prefix components.
    Anchor,
    /// Base contains a parent traversal component.
    BaseParent,
    /// Target contains a parent traversal component.
    TargetParent,
    /// Output storage could not be represented or reserved.
    Capacity,
}

/// Compute a relative path between paths that are already normalized.
///
/// # Errors
/// Rejects incompatible root/prefix anchors, parent components and allocation failure.
pub fn relative_lexical_path(base: &Path, target: &Path) -> Result<PathBuf, RelativePathError> {
    let mut base_parts = base.components().peekable();
    let mut target_parts = target.components().peekable();
    let base_prefix = base_parts
        .peek()
        .filter(|part| matches!(part, Component::Prefix(_)))
        .copied();
    let target_prefix = target_parts
        .peek()
        .filter(|part| matches!(part, Component::Prefix(_)))
        .copied();
    if base_prefix != target_prefix {
        return Err(RelativePathError::Anchor);
    }
    if base_prefix.is_some() {
        base_parts.next();
        target_parts.next();
    }
    let base_root = matches!(base_parts.peek(), Some(Component::RootDir));
    let target_root = matches!(target_parts.peek(), Some(Component::RootDir));
    if base_root != target_root {
        return Err(RelativePathError::Anchor);
    }
    if base_root {
        base_parts.next();
        target_parts.next();
    }
    if base_parts.clone().any(|part| part == Component::ParentDir) {
        return Err(RelativePathError::BaseParent);
    }
    if target_parts
        .clone()
        .any(|part| part == Component::ParentDir)
    {
        return Err(RelativePathError::TargetParent);
    }
    let mut base_parts = base_parts
        .filter(|part| matches!(part, Component::Normal(_)))
        .peekable();
    let mut target_parts = target_parts
        .filter(|part| matches!(part, Component::Normal(_)))
        .peekable();
    while let (Some(a), Some(b)) = (base_parts.peek(), target_parts.peek()) {
        if a != b {
            break;
        }
        base_parts.next();
        target_parts.next();
    }
    let parents = base_parts.count();
    let capacity = parents
        .checked_mul(3)
        .and_then(|length| length.checked_add(target.as_os_str().len()))
        .and_then(|length| length.checked_add(2))
        .ok_or(RelativePathError::Capacity)?;
    let mut relative = PathBuf::new();
    relative
        .try_reserve(capacity)
        .map_err(|_| RelativePathError::Capacity)?;
    for _ in 0..parents {
        relative.push("..");
    }
    for part in target_parts {
        relative.push(part.as_os_str());
    }
    if relative.as_os_str().is_empty() {
        relative.push(".");
    }
    Ok(relative)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_relative_path_from_common_component_prefix() {
        let expected = ["..", "reports", "summary.txt"]
            .into_iter()
            .collect::<PathBuf>();
        assert_eq!(
            relative_lexical_path(
                Path::new("project/source"),
                Path::new("project/reports/summary.txt")
            ),
            Ok(expected)
        );
    }

    #[test]
    fn identical_paths_produce_current_directory() {
        assert_eq!(
            relative_lexical_path(Path::new("a/b"), Path::new("a/./b")),
            Ok(PathBuf::from("."))
        );
    }

    #[test]
    fn rejects_incompatible_anchor_and_parent_components() {
        assert_eq!(
            relative_lexical_path(Path::new("/a"), Path::new("a")),
            Err(RelativePathError::Anchor)
        );
        assert_eq!(
            relative_lexical_path(Path::new("a/../b"), Path::new("b")),
            Err(RelativePathError::BaseParent)
        );
        assert_eq!(
            relative_lexical_path(Path::new("a"), Path::new("a/../b")),
            Err(RelativePathError::TargetParent)
        );
    }
}
