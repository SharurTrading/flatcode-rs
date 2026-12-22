//! Lexically join a relative path under a root without letting it escape.

use std::error::Error;
use std::fmt;
use std::path::{Component, Path, PathBuf};

/// A relative path that cannot be confined under the root.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfinedPathError {
    /// The relative path is absolute (it has a root or prefix component).
    AbsolutePath,
    /// A parent component would rise above the root at some prefix of the path.
    EscapesRoot,
}

impl fmt::Display for ConfinedPathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::AbsolutePath => "path is absolute, not relative to the root",
            Self::EscapesRoot => "path escapes the root",
        };
        formatter.write_str(message)
    }
}

impl Error for ConfinedPathError {}

/// Joins `relative` onto `root`, rejecting paths that would escape the root.
///
/// This is purely lexical: it performs no filesystem access and resolves no symlinks,
/// so a symlinked component inside the root can still point outside it; callers that
/// open the result must account for that separately. Depth is tracked component by
/// component (`Normal` descends, `CurDir` stays, `ParentDir` ascends), so `a/../b`
/// stays confined while `a/../..` escapes even though both contain a parent component.
/// An empty or current-directory-only `relative` returns `root` itself. Parent
/// components that stay confined are preserved in the result, not normalized away.
///
/// # Errors
///
/// Returns [`ConfinedPathError::AbsolutePath`] when `relative` has a root or prefix
/// component, and [`ConfinedPathError::EscapesRoot`] when the tracked depth would go
/// negative at any prefix.
pub fn confined_join(root: &Path, relative: &Path) -> Result<PathBuf, ConfinedPathError> {
    let mut depth: i64 = 0;
    for component in relative.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => {
                return Err(ConfinedPathError::AbsolutePath);
            }
            Component::CurDir => {}
            Component::Normal(_) => depth = depth.saturating_add(1),
            Component::ParentDir => {
                depth = depth.saturating_sub(1);
                if depth < 0 {
                    return Err(ConfinedPathError::EscapesRoot);
                }
            }
        }
    }
    let mut joined = root.to_path_buf();
    joined.push(relative);
    Ok(joined)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        PathBuf::from("/srv/data")
    }

    #[test]
    fn normal_nested_path_joins_under_the_root() {
        assert_eq!(
            confined_join(&root(), Path::new("a/b/file.txt")),
            Ok(PathBuf::from("/srv/data/a/b/file.txt"))
        );
    }

    #[test]
    fn parent_that_stays_inside_is_accepted() {
        assert_eq!(
            confined_join(&root(), Path::new("a/../b")),
            Ok(PathBuf::from("/srv/data/a/../b"))
        );
        assert_eq!(
            confined_join(&root(), Path::new("a/b/../../c")),
            Ok(PathBuf::from("/srv/data/a/b/../../c"))
        );
    }

    #[test]
    fn leading_parent_escapes_the_root() {
        assert_eq!(
            confined_join(&root(), Path::new("../x")),
            Err(ConfinedPathError::EscapesRoot)
        );
        assert_eq!(
            confined_join(&root(), Path::new("..")),
            Err(ConfinedPathError::EscapesRoot)
        );
    }

    #[test]
    fn deep_escape_in_the_middle_is_rejected() {
        assert_eq!(
            confined_join(&root(), Path::new("a/../../etc/passwd")),
            Err(ConfinedPathError::EscapesRoot)
        );
    }

    #[test]
    fn absolute_path_is_rejected() {
        assert_eq!(
            confined_join(&root(), Path::new("/etc/passwd")),
            Err(ConfinedPathError::AbsolutePath)
        );
        assert_eq!(
            ConfinedPathError::AbsolutePath.to_string(),
            "path is absolute, not relative to the root"
        );
        assert_eq!(
            ConfinedPathError::EscapesRoot.to_string(),
            "path escapes the root"
        );
    }

    #[test]
    fn empty_and_current_dir_return_the_root_itself() {
        assert_eq!(confined_join(&root(), Path::new("")), Ok(root()));
        assert_eq!(
            confined_join(&root(), Path::new(".")),
            Ok(PathBuf::from("/srv/data/."))
        );
        assert_eq!(
            confined_join(&root(), Path::new("./a/./b")),
            Ok(PathBuf::from("/srv/data/./a/./b"))
        );
    }
}
