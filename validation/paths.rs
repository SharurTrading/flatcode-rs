//! Compare folder children with an independent description on small path lists.
use crate::folder_children::folder_children;
use std::collections::{BTreeMap, BTreeSet};

fn build_paths(input: &[[u8; 5]; 8]) -> Vec<String> {
    input
        .iter()
        .map(|row| {
            let depth = match row[0] % 4 {
                0 => 1,
                1 => 2,
                2 => 3,
                _ => 4,
            };
            row[1..]
                .iter()
                .take(depth)
                .map(|&part| match part % 4 {
                    0 => "a",
                    1 => "b",
                    2 => "ab",
                    _ => "c",
                })
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect()
}

fn owned(map: &BTreeMap<&str, BTreeSet<&str>>) -> BTreeMap<String, BTreeSet<String>> {
    map.iter()
        .map(|(folder, names)| {
            (
                (*folder).to_owned(),
                names.iter().map(|name| (*name).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn children_match_independent_description() {
    bolero::check!()
        .with_iterations(2048)
        .with_type::<[[u8; 5]; 8]>()
        .for_each(|&input| {
            let paths = build_paths(&input);
            let result = folder_children(paths.iter().map(String::as_str));

            let mut expected: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for path in &paths {
                let parts: Vec<_> = path.split('/').collect();
                for (i, name) in parts.iter().enumerate() {
                    expected
                        .entry(parts[..i].join("/"))
                        .or_default()
                        .insert((*name).to_owned());
                }
            }
            assert_eq!(owned(&result), expected);
        });
}

#[test]
fn reversing_and_repeating_paths_changes_nothing() {
    bolero::check!()
        .with_iterations(2048)
        .with_type::<[[u8; 5]; 8]>()
        .for_each(|&input| {
            let paths = build_paths(&input);
            let result = folder_children(paths.iter().map(String::as_str));
            let mut repeated = paths.clone();
            repeated.extend(paths.iter().rev().cloned());
            let again = folder_children(repeated.iter().map(String::as_str));
            assert_eq!(owned(&result), owned(&again));
        });
}
