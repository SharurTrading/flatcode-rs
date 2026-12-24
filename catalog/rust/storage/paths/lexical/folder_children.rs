//! Direct children of every folder in a set of relative paths.

use std::collections::{BTreeMap, BTreeSet};

/// Maps every folder to the names directly inside it, using `""` for the root.
#[must_use]
pub fn folder_children<'a>(
    paths: impl IntoIterator<Item = &'a str>,
) -> BTreeMap<&'a str, BTreeSet<&'a str>> {
    let mut folders: BTreeMap<&'a str, BTreeSet<&'a str>> = BTreeMap::new();
    for path in paths {
        let mut rest = path;
        while let Some((folder, name)) = rest.rsplit_once('/') {
            folders.entry(folder).or_default().insert(name);
            rest = folder;
        }
        folders.entry("").or_default().insert(rest);
    }
    folders
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_folders_appear_as_ancestors() {
        assert_eq!(
            folder_children(["a/b/c"]),
            BTreeMap::from([
                ("", BTreeSet::from(["a"])),
                ("a", BTreeSet::from(["b"])),
                ("a/b", BTreeSet::from(["c"])),
            ])
        );
    }

    #[test]
    fn single_part_path_only_adds_root_entry() {
        assert_eq!(
            folder_children(["accounts"]),
            BTreeMap::from([("", BTreeSet::from(["accounts"]))])
        );
    }

    #[test]
    fn name_can_be_both_file_and_folder() {
        assert_eq!(
            folder_children(["a", "a/b"]),
            BTreeMap::from([("", BTreeSet::from(["a"])), ("a", BTreeSet::from(["b"])),])
        );
    }

    #[test]
    fn repeated_paths_change_nothing() {
        assert_eq!(
            folder_children(["a/b", "a/b", "a/c", "a/c"]),
            folder_children(["a/b", "a/c"])
        );
    }

    #[test]
    fn no_paths_gives_empty_map() {
        assert!(folder_children(Vec::<&str>::new()).is_empty());
    }
}
