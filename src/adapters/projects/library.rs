use super::snapshot::invalid;
use crate::application::transactions::Library;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
    sync::LazyLock,
};

#[derive(Clone, Copy)]
struct Source {
    descriptor: &'static str,
    implementation: &'static str,
    specification: Option<&'static str>,
}

macro_rules! specification {
    (proof: ($file:literal, $claim:literal), $($rest:tt)*) => {
        Some(include_str!($file))
    };
    ($($rest:tt)*) => {
        None
    };
}

macro_rules! modules {
    ($($pin:literal => $file:literal { $($fields:tt)* })*) => {
        &[$(($pin, Source {
            descriptor: stringify!($($fields)*),
            implementation: include_str!($file),
            specification: specification!($($fields)*),
        })),*]
    };
}

macro_rules! folders {
    ($($folder:literal,)*) => {
        &[$(include!(concat!($folder, "/index.rs"))),*]
    };
}

fn embedded(pin: &str) -> io::Result<Source> {
    const SOURCES: &[&[(&str, Source)]] = include!("../../../catalog/rust/index.rs");
    static INDEX: LazyLock<BTreeMap<&str, Option<Source>>> = LazyLock::new(|| {
        let mut index = BTreeMap::new();
        for &(key, source) in SOURCES.iter().flat_map(|group| group.iter()) {
            index
                .entry(key)
                .and_modify(|slot| *slot = None)
                .or_insert(Some(source));
        }
        index
    });
    INDEX
        .get(pin)
        .copied()
        .flatten()
        .ok_or_else(|| invalid(format!("missing or ambiguous local source for {pin}")))
}

impl Source {
    fn fingerprint(self) -> io::Result<String> {
        // A contract can change without changing the generated Rust.
        let bytes =
            serde_json::to_vec(&(self.descriptor, self.implementation, self.specification))?;
        super::snapshot::digest(bytes.as_slice())
    }
}

pub(super) fn fingerprints(library: &Library) -> io::Result<BTreeMap<String, String>> {
    library
        .pins()
        .map(|pin| Ok((pin.to_owned(), fingerprint(pin)?)))
        .collect()
}

pub(super) fn fingerprint(pin: &str) -> io::Result<String> {
    embedded(pin)?.fingerprint()
}

pub(super) fn source(pin: &str) -> io::Result<&'static str> {
    Ok(embedded(pin)?.implementation)
}

pub(super) fn specification(pin: &str) -> io::Result<Option<&'static str>> {
    Ok(embedded(pin)?.specification)
}

pub(super) fn module(pin: &str) -> io::Result<&str> {
    let (id, _) = pin
        .split_once('@')
        .ok_or_else(|| invalid("missing version"))?;
    id.rsplit_once('.')
        .map(|(_, name)| name)
        .ok_or_else(|| invalid("missing module name"))
}

pub(super) fn dependencies(library: &Library) -> BTreeSet<&'static str> {
    let mut dependencies = BTreeSet::new();
    for pin in library.pins() {
        if pin.starts_with("ui.egui.") {
            dependencies.insert(super::files::UI_DEPENDENCY);
        }
        if pin.starts_with("runtime.") {
            dependencies.insert(super::files::TOKIO_DEPENDENCY);
        }
    }
    dependencies
}

pub(super) fn materialize(src: &Path, library: &Library) -> io::Result<String> {
    let mut modules = Vec::new();
    for pin in library.pins() {
        let name = module(pin)?;
        let implementation = source(pin)?;
        if modules.contains(&name) {
            return Err(invalid("duplicate output module"));
        }
        fs::write(src.join(format!("{name}.rs")), implementation)?;
        if let Some(specification) = specification(pin)? {
            let directory = src.with_file_name(".flatcode").join("proofs");
            fs::create_dir_all(&directory)?;
            fs::write(
                directory.join(format!("{name}.verus")),
                super::proofs::unit(implementation, specification)?,
            )?;
        }
        modules.push(name);
    }
    modules.sort_unstable();
    let declarations = modules
        .iter()
        .map(|name| format!("pub mod {name};"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(
        src.join("lib.rs"),
        format!("//! Application components.\n\n{declarations}\n"),
    )?;
    let deps = dependencies(library)
        .into_iter()
        .collect::<Vec<_>>()
        .join("\n");
    Ok(format!(
        r#"[package]
name = "app_components"
version = "0.1.0"
edition = "2024"

[workspace]

[dependencies]
{deps}
"#
    ))
}

pub(super) fn contract_cases(check: &str) -> io::Result<Vec<String>> {
    let pin = check
        .strip_suffix(".contract")
        .ok_or_else(|| invalid("unsupported component check"))?;
    let item = crate::application::catalog::Item::lookup(pin)
        .filter(|item| item.pin == pin && !item.tests().is_empty())
        .ok_or_else(|| invalid(format!("no required tests for {pin}")))?;
    let module = module(pin)?;
    let mut cases: Vec<_> = item
        .tests()
        .iter()
        .map(|test| format!("{module}::tests::{test}"))
        .collect();
    if let Some(line) = item.caller_example_line() {
        cases.push(format!("src/{module}.rs - {module} (line {line})"));
    }
    Ok(cases)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_contract_code_or_proof_invalidates_a_module() {
        let source = embedded("data.page_range@0.1.0").unwrap();
        let expected = source.fingerprint().unwrap();
        for changed in [
            Source {
                descriptor: "different assumptions",
                ..source
            },
            Source {
                implementation: "different code",
                ..source
            },
            Source {
                specification: None,
                ..source
            },
        ] {
            assert_ne!(changed.fingerprint().unwrap(), expected);
        }
    }
}
