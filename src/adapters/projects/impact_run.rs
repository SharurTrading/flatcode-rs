use std::{collections::BTreeMap, io};

use crate::application::{
    catalog::Item,
    transactions::{Build, ProjectStore, ProjectTools},
    verification::Execution,
};

use super::{
    impact, library, proofs,
    snapshot::{LocalProjects, invalid},
};

// The stage sorts successful names once. Rustdoc adds an item path to
// example names, so match those by their original source file and line.
fn matches(executed: &[String], required: &str) -> usize {
    let Some((file, line)) = required.split_once(" - item doctest (line ") else {
        let first = executed.partition_point(|name| name.as_str() < required);
        return executed[first..]
            .iter()
            .take_while(|name| *name == required)
            .count();
    };
    let first = executed.partition_point(|name| name.as_str() < file);
    executed[first..]
        .iter()
        .take_while(|name| name.starts_with(file))
        .filter(|name| {
            name.split_once(" - ").is_some_and(|(path, description)| {
                path == file
                    && description
                        .rsplit_once(" (line ")
                        .is_some_and(|(item, found)| !item.is_empty() && found == line)
            })
        })
        .count()
}

fn require_tests(required: &[String], executed: &[String]) -> io::Result<()> {
    for case in required {
        let count = matches(executed, case);
        if count != 1 {
            return Err(invalid(format!(
                "expected one successful run of required test {case}, found {count}"
            )));
        }
    }
    Ok(())
}

pub(super) fn run(build: &Build) -> io::Result<Execution> {
    let Build::Library(library) = build else {
        return Err(invalid("expected a catalog library"));
    };
    let mut stage = LocalProjects.stage(build)?;
    stage.validate()?;
    let root = stage.checked_root()?;
    let executed = stage.executed_tests()?;
    let mut tests = BTreeMap::new();
    let mut proof_reports = BTreeMap::new();
    for pin in library.pins() {
        let item = Item::lookup(pin)
            .filter(|item| item.pin == pin)
            .ok_or_else(|| invalid(format!("missing catalog pin {pin}")))?;
        let checks = impact::checks(item)?;
        require_tests(&checks.tests, executed)?;
        tests.insert(pin.to_owned(), checks.tests);
        if library::specification(pin)?.is_some() {
            proof_reports.insert(pin.to_owned(), proofs::prove(pin, Some(root))?);
        }
    }
    stage.checked_root()?;
    Ok(Execution {
        reused: false,
        tests,
        proofs: proof_reports,
        pending_review: stage.pending_review().iter().cloned().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_doctest_matches_rustdoc_by_exact_file_and_line() {
        let required = ["src/cache.rs - item doctest (line 15)".to_owned()];
        let passed = "src/cache.rs - cache::Cache (line 15)".to_owned();
        assert!(require_tests(&required, std::slice::from_ref(&passed)).is_ok());
        for unrelated in [
            "src/cache.rs - cache::Cache (line 150)",
            "src/cache_other.rs - cache::Cache (line 15)",
            "src/cache.rs - cache::Cache (line 14)",
        ] {
            assert!(require_tests(&required, &[unrelated.to_owned()]).is_err());
        }
        assert!(
            require_tests(
                &required,
                &[passed, "src/cache.rs - cache::Other (line 15)".into()]
            )
            .is_err()
        );
    }

    #[test]
    fn missing_or_partial_test_matches_fail() {
        let required = [
            "cache::tests::capacity".to_owned(),
            "src/cache.rs - cache (line 4)".to_owned(),
        ];
        assert!(require_tests(&required, &required).is_ok());
        assert!(require_tests(&required, &required[..1]).is_err());
        let duplicate = [
            required[0].clone(),
            required[0].clone(),
            required[1].clone(),
        ];
        assert!(require_tests(&required, &duplicate).is_err());
        assert!(
            require_tests(
                &required,
                &["cache::tests::capacity_other".into(), required[1].clone(),]
            )
            .is_err()
        );
    }
}
